#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
key=${1:?Pass an absolute path to the private P-256 update key}
pkg=билды/macOS/ssh-tunnel-macos-arm64.pkg
stage=$(mktemp -d /private/tmp/ssh-tunnel-sign.XXXXXXXX)
trap 'rm -rf "$stage"' EXIT
pkgutil --expand-full "$pkg" "$stage/check"
app="$stage/check/client.pkg/Payload/SSH Tunnel.app"
codesign --verify --strict --deep "$app"
version=$(plutil -extract CFBundleShortVersionString raw -o - "$app/Contents/Info.plist")
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
hash=$(shasum -a 256 "$pkg" | cut -d' ' -f1)
printf 'v%s %s sha256:%s\n' "$version" "${pkg##*/}" "$hash" > "$stage/manifest"
/usr/bin/openssl dgst -sha256 -sign "$key" -out "$stage/signature" "$stage/manifest"
/usr/bin/openssl dgst -sha256 -verify macos/update-public.pem -signature "$stage/signature" "$stage/manifest" >&2
printf '<!-- ssh-tunnel-macos-signature:%s -->\n' "$(/usr/bin/openssl base64 -A -in "$stage/signature")"
