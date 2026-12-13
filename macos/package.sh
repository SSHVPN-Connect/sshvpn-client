#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
app=${1:?Specify the signed SSH Tunnel.app path}
version=$(/usr/bin/plutil -extract CFBundleShortVersionString raw -o - "$app/Contents/Info.plist")
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
stage=$(mktemp -d /private/tmp/ssh-tunnel-pkg.XXXXXXXX)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/root" "$stage/resources" билды/macOS
ditto --noextattr --norsrc "$app" "$stage/root/SSH Tunnel.app"
codesign --verify --deep --strict "$stage/root/SSH Tunnel.app"
for page in welcome finish; do
  sed "s/@VERSION@/$version/g" "macos/installer/resources/$page.html" > "$stage/resources/$page.html"
done
sed "s/@VERSION@/$version/g" macos/installer/distribution.xml > "$stage/distribution.xml"
# Ship privileged executables in a separate root-owned payload. Never run
# anything from the user-replaceable Applications directory as root.
hash=$(codesign -dv --verbose=4 "$app" 2>&1 | sed -n 's/^CDHash=//p')
[[ "$hash" =~ ^[0-9a-f]{40}$ ]]
label=com.sshvpn-connect.network
priv="$stage/library/PrivilegedHelperTools/$label"
mkdir -p "$priv" "$stage/library/LaunchDaemons"
install -m 644 macos/network.plist "$stage/library/LaunchDaemons/$label.plist"
plutil -lint "$stage/library/LaunchDaemons/$label.plist"
clang -arch arm64 -mmacosx-version-min=13.0 -O2 -Wall -Werror -DCLIENT_HASH=\"$hash\" \
  macos/service.c -framework Security -framework CoreFoundation -o "$priv/service"
codesign --force --options runtime --sign - "$priv/service"
for tool in ssh-tunnel-net sing-box; do
  install -m 755 "$app/Contents/MacOS/$tool" "$priv/$tool"
done
chmod 755 "$stage/library" "$stage/library/LaunchDaemons" "$stage/library/PrivilegedHelperTools" "$priv"
pkgbuild --root "$stage/library" --install-location /Library --identifier "$label.pkg" \
  --version "$version" --ownership recommended "$stage/network.pkg"
pkgbuild --scripts macos/installer/scripts --root "$stage/root" --component-plist macos/installer/components.plist \
  --install-location /Applications --identifier com.sshvpn-connect.ssh-tunnel.pkg \
  --version "$version" --ownership recommended "$stage/client.pkg"
pkgbuild --nopayload --scripts macos/installer/launch-scripts \
  --identifier com.sshvpn-connect.ssh-tunnel.launch --version "$version" "$stage/launch.pkg"
productbuild --distribution "$stage/distribution.xml" --resources "$stage/resources" \
  --package-path "$stage" "$stage/update.pkg"
pkgutil --expand-full "$stage/update.pkg" "$stage/check"
extracted="$stage/check/client.pkg/Payload/SSH Tunnel.app"
codesign --verify --deep --strict "$extracted"
diff -qr "$app" "$extracted"
diff -qr "$stage/library" "$stage/check/network.pkg/Payload"
for tool in "$stage/check/network.pkg/Payload/PrivilegedHelperTools/$label/"*; do
  codesign --verify --strict "$tool"
done
mv "$stage/update.pkg" билды/macOS/ssh-tunnel-macos-arm64.pkg
