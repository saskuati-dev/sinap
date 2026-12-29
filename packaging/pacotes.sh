#!/bin/bash
# Gera .rpm, .deb, .AppImage e .tar.gz em dist/ a partir do binário já compilado.
# Uso: pacotes.sh [BINÁRIO [SINAP.EXE]]
# Precisa de mksquashfs e de: cargo install cargo-deb cargo-generate-rpm
set -euo pipefail
cd "$(dirname "$0")/.."
bin=${1:-target/release/sinap}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rm -rf dist && mkdir -p dist
[ "$bin" -ef target/release/sinap ] || install -Dm755 "$bin" target/release/sinap
cargo deb --no-build --no-strip -o dist/
cargo generate-rpm -o dist/
root="sinap-$version-linux-x86_64"
mkdir "dist/$root"
cp target/release/sinap README.md LICENSE packaging/sinap.{desktop,svg} packaging/sinap-qobuz.service "dist/$root/"
cp crates/lyricsmpris/LICENSE "dist/$root/LICENSE.lyricsmpris"
cp assets/fonts/*.txt "dist/$root/"
tar -C dist --owner=0 --group=0 -czf "dist/$root.tar.gz" "$root" && rm -r "dist/$root"
packaging/appimage.sh target/release/sinap "dist/sinap-$version-x86_64.AppImage"
[ -z "${2:-}" ] || cp "$2" "dist/sinap-$version-windows-x86_64.exe"
(cd dist && sha256sum -- * > SHA256SUMS && cat SHA256SUMS)
