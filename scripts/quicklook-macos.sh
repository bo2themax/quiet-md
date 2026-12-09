#!/bin/bash
# Put Finder's Quick Look for the files Quiet opens (Markdown, DocxXML .xml, .excalidraw, .sqlite)
# into a macOS bundle: builds crates/quicklook (the
# page) and packaging/macos/quicklook (the extension that hands it to the system) into
# <App.app>/Contents/PlugIns and signs it. One extension a kind of file
# (QuietQuickLook{Markdown,Document,Board,Table}.appex, the same program in each), so System
# Settings › Login Items & Extensions › Quick Look lists them under Quiet with a switch each.
# The app is signed after them, by the caller. An extension takes the app's identifier
# (+ .quicklook.<kind>) and version, so the app's Info.plist is written first; it also declares
# the two types the system has no name for (com.excalidraw.excalidraw, org.sqlite.sqlite3),
# which the extensions name here. Usage:
#   scripts/quicklook-macos.sh <App.app> [cargo profile: release (default) or dist]
# MACOS_TARGET cross-compiles as in release.sh; SIGNING_IDENTITY as there (default -, ad hoc).
set -euo pipefail
cd "$(dirname "$0")/.."
app=${1:?usage: quicklook-macos.sh <App.app> [cargo profile]}
profile=${2:-release}
identity=${SIGNING_IDENTITY:--}
export MACOSX_DEPLOYMENT_TARGET=13.0
target=${MACOS_TARGET:-$(rustc -vV | sed -n 's/^host: //p')}
case "$target" in
  aarch64-apple-darwin) arch=arm64 ;;
  x86_64-apple-darwin) arch=x86_64 ;;
  *) echo "Unsupported macOS target: $target" >&2; exit 1 ;;
esac
if [ -n "${MACOS_TARGET:-}" ]; then
  cargo build --profile "$profile" --locked --target "$target" -p quiet_quicklook
  lib="${CARGO_TARGET_DIR:-target}/$target/$profile/libquiet_quicklook.a"
else
  cargo build --profile "$profile" --locked -p quiet_quicklook
  lib="${CARGO_TARGET_DIR:-target}/$profile/libquiet_quicklook.a"
fi
plist="$app/Contents/Info.plist"
id=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$plist")
version=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$plist")
plugins="$app/Contents/PlugIns"
# (also the one extension for every kind that earlier builds made)
rm -rf "$plugins"/QuietQuickLook*.appex
mkdir -p "$plugins"
built=$(mktemp -d)
trap 'rm -rf "$built"' EXIT
# The libraries are rustc's `--print native-static-libs` for the crate, and CoreText, which
# measures a diagram's text; -dead_strip leaves out what the page never calls (most of
# fdl_core: the library, sync, SQLite).
xcrun swiftc -O -swift-version 5 -module-name QuietQuickLook -parse-as-library -application-extension \
  -target "$arch-apple-macos$MACOSX_DEPLOYMENT_TARGET" packaging/macos/quicklook/PreviewProvider.swift "$lib" \
  -framework Security -framework CoreFoundation -framework CoreText -liconv \
  -Xlinker -e -Xlinker _NSExtensionMain -Xlinker -dead_strip \
  -o "$built/QuietQuickLook"
strip -x "$built/QuietQuickLook"
lipo "$built/QuietQuickLook" -verify_arch "$arch"
entitlements=packaging/macos/quicklook/QuickLook.entitlements
# bundle suffix, identifier suffix, the name System Settings shows (with the file's extension:
# "Document" or "Board" alone says too little there), the content type
while IFS='|' read -r suffix kind name type; do
  appex="$plugins/QuietQuickLook$suffix.appex"
  mkdir -p "$appex/Contents/MacOS"
  cp "$built/QuietQuickLook" "$appex/Contents/MacOS/QuietQuickLook"
  cat > "$appex/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>QuietQuickLook$suffix</string>
<key>CFBundleDisplayName</key><string>$name</string>
<key>CFBundleIdentifier</key><string>$id.quicklook.$kind</string>
<key>CFBundleExecutable</key><string>QuietQuickLook</string>
<key>CFBundlePackageType</key><string>XPC!</string>
<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
<key>NSExtension</key><dict>
  <key>NSExtensionPointIdentifier</key><string>com.apple.quicklook.preview</string>
  <key>NSExtensionPrincipalClass</key><string>QuietQuickLook.PreviewProvider</string>
  <key>NSExtensionAttributes</key><dict>
    <key>QLIsDataBasedPreview</key><true/>
    <key>QLSupportedContentTypes</key><array><string>$type</string></array>
    <key>QLSupportsSearchableItems</key><false/>
  </dict>
</dict>
</dict></plist>
PLIST
  plutil -lint "$appex/Contents/Info.plist" >/dev/null
  if [ "$identity" = - ]; then
    codesign --force --sign - --entitlements "$entitlements" "$appex"
  else
    codesign --force --options runtime --timestamp --entitlements "$entitlements" --sign "$identity" "$appex"
  fi
done <<KINDS
Markdown|markdown|Markdown (.md)|net.daringfireball.markdown
Document|document|Document (.xml)|public.xml
Board|board|Board (.excalidraw)|com.excalidraw.excalidraw
Table|table|Data Table (.sqlite)|org.sqlite.sqlite3
KINDS
