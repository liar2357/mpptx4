#!/usr/bin/env bash
set -euo pipefail
cargo build --release --locked
mkdir -p dist
tmp=$(mktemp -d)
trap 'chmod -R u+w "$tmp"; rm -rf "$tmp"' EXIT
app=$tmp/AppDir
mkdir -p "$app"/{lib,nix/store}
cp packaging/AppRun target/release/mpptx4 "$app/"
cp LICENSE THIRD_PARTY_NOTICES.txt README.md "$app/"
cp "$MPPTX4_FONT" "$app/credits.ttc"
cp "$MPPTX4_FONT_SRC/LICENSE" "$app/NotoSansCJK-LICENSE"
cp "$(command -v bwrap)" "$app/bwrap"
cp "$(patchelf --print-interpreter "$app/bwrap")" "$app/lib/ld.so"
ldd "$app/bwrap" | awk '/=> \/nix/{print $3}' | xargs cp -Lt "$app/lib"
printf 'tools=%s\nlibs=%s\ncert=%s\n' "$MPPTX4_PATH" "$MPPTX4_LIB" "$MPPTX4_CERT" > "$app/environment"
{
  cat "$app/environment"
  ldd "$app/mpptx4"
} | grep -oE '/nix/store/[a-z0-9]{32}-[^/]+' | sort -u > "$tmp/roots"
nix-store -qR $(cat "$tmp/roots") > "$tmp/closure"
cp "$tmp/closure" "$app/nix-store-paths.txt"
while read -r dep; do cp -a "$dep" "$app/nix/store/"; done < "$tmp/closure"
curl -fsSL https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 -o "$tmp/runtime"
echo "617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  $tmp/runtime" | sha256sum -c -
mksquashfs "$app" "$tmp/image" -comp zstd -Xcompression-level 5 -noappend -all-root -no-progress
cat "$tmp/runtime" "$tmp/image" > "$tmp/mpptx4"
chmod +x "$tmp/mpptx4"
mv "$tmp/mpptx4" dist/mpptx4-x86_64.AppImage
