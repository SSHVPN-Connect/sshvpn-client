#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/go/bin:$PATH"
if [[ $(uname -s) != Darwin || $(uname -m) != arm64 ]]; then
  echo 'Run on an Apple Silicon Mac in a native Terminal.' >&2; exit 1
fi
export MACOSX_DEPLOYMENT_TARGET=13.0
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
test -d "$SDKROOT"
for cmd in cargo rustc python3 codesign iconutil hdiutil; do
  command -v "$cmd" >/dev/null || { echo "Missing $cmd. See macos/README.md."; exit 1; }
done
python3 -c 'import sys; assert sys.version_info >= (3,10), "Install Python 3.10+"'
mkdir -p target/mac-build билды/macOS
work="$(mktemp -d /private/tmp/ssh-tunnel-build.XXXXXXXX)"
trap 'rm -rf "$work"' EXIT
app="$work/image/SSH Tunnel.app"
bin="$app/Contents/MacOS"
res="$app/Contents/Resources"
mkdir -p "$bin" "$res/diagnostics" "$work/Icon.iconset"
echo '1/5 · SSH Tunnel ARM64'
cargo build --release --locked --target aarch64-apple-darwin
cp target/aarch64-apple-darwin/release/ssh-tunnel "$bin/"
echo '2/5 · Network helper'
if [[ -f macos/prebuilt/ssh-tunnel-net ]]; then
  (cd macos/prebuilt && shasum -a 256 -c SHA256SUMS)
  cp macos/prebuilt/ssh-tunnel-net "$bin/"
else
  (cd macos/net && go test -mod=readonly ./... && CGO_ENABLED=0 go build -mod=readonly -trimpath -o "$bin/ssh-tunnel-net" .)
fi
cp macos/AWG-LICENSE "$res/"
echo '3/5 · sing-box'
asset=sing-box-1.14.9-darwin-arm64
archive="$PWD/target/mac-build/$asset.tar.gz"
if [[ ! -f "$archive" ]]; then
  curl -q --proto '=https' --proto-redir '=https' --retry 3 -fLsS "https://github.com/SagerNet/sing-box/releases/download/v1.14.9/$asset.tar.gz" -o "$work/sb.tar.gz"
  echo "eabde74438348b7e4566515eb76a7b575578fd38578189ecbd98586e50c462b5  $work/sb.tar.gz" | shasum -a 256 -c -
  mv "$work/sb.tar.gz" "$archive"
fi
echo "eabde74438348b7e4566515eb76a7b575578fd38578189ecbd98586e50c462b5  $archive" | shasum -a 256 -c -
tar -xzf "$archive" -C "$work"
cp "$work/$asset/sing-box" "$bin/"
cp "$work/$asset/LICENSE" "$res/SING-BOX-LICENSE"
xr="$PWD/target/mac-build/Xray-macos-arm64-v8a-26.11.9.zip"
if [[ ! -f "$xr" ]]; then
  curl -q --proto '=https' --proto-redir '=https' -fLsS --retry 3 https://github.com/XTLS/Xray-core/releases/download/v26.11.9/Xray-macos-arm64-v8a.zip -o "$work/xray.zip"
  mv "$work/xray.zip" "$xr"
fi
echo "233f0c66681cd0726f81a6b2b6ed6a5710869e312047b522e46ed53035bebd26  $xr" | shasum -a 256 -c -
unzip -p "$xr" xray > "$bin/xray"
unzip -p "$xr" LICENSE > "$res/XRAY-LICENSE"
echo '4/5 · Network diagnostics'
python3 -m venv "$work/venv"
py="$work/venv/bin/python"
"$py" -m pip install --disable-pip-version-check rkn-block-checker==0.6.0 pyinstaller==6.22.3
"$py" macos/diagnostics.py "$res/diagnostics"
"$py" -m PyInstaller --clean --noconfirm --onefile --console --noupx --target-arch arm64 --name rkn-check --specpath "$work" --workpath "$work/build" --distpath "$bin" installer/rkn-progress.py
echo '5/5 · App and disk image'
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
sed "s/@VERSION@/$version/g" macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
plutil -lint macos/InfoPlist.strings
for language in en ru; do
  mkdir -p "$res/$language.lproj"
  cp macos/InfoPlist.strings "$res/$language.lproj/"
done
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" assets/ssh-tunnel-logo.png --out "$work/Icon.iconset/icon_${size}x${size}.png" >/dev/null
  sips -z "$((size*2))" "$((size*2))" assets/ssh-tunnel-logo.png --out "$work/Icon.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$work/Icon.iconset" -o "$res/Icon.icns"
for executable in "$bin/"*; do
  chmod 755 "$executable"
  lipo "$executable" -verify_arch arm64
  codesign --force --sign - "$executable"
done
codesign --force --options runtime --sign - "$app"
codesign --verify --deep --strict "$app"
bash macos/package.sh "$app"
"$bin/sing-box" version
"$bin/rkn-check" --help >/dev/null
mkdir "$work/disk"
cp билды/macOS/ssh-tunnel-macos-arm64.pkg "$work/disk/"
out="$PWD/билды/macOS/ssh-tunnel-macos-arm64.dmg"
hdiutil create -fs HFS+ -volname "SSH Tunnel" -srcfolder "$work/disk" -format UDZO "$work/test.dmg"
hdiutil verify "$work/test.dmg"
mv "$work/test.dmg" "$out"
shasum -a 256 "$out"
if [[ -z "${CI:-}" ]]; then open -R "$out"; fi
