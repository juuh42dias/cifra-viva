#!/usr/bin/env bash
# Monta dist/Cifra Viva.app a partir do binário release, com ícone, Info.plist
# (incluindo NSMicrophoneUsageDescription) e assinatura ad-hoc.
#
# Requer macOS, Rust >= 1.90 (veja rust-toolchain.toml), sips e iconutil.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

CARGO="${CARGO:-cargo}"
APP_NAME="Cifra Viva"
BIN_NAME="cifra-viva"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
APP_DIR="dist/${APP_NAME}.app"
CONTENTS="${APP_DIR}/Contents"

if [ -x /usr/bin/plutil ]; then
  PLIST_TOOL=/usr/bin/plutil
else
  PLIST_TOOL=plutil
fi

echo "==> Compilando release (${VERSION}) com ${CARGO}"
if [ -n "${RUSTC:-}" ]; then
  RUSTC="${RUSTC}" "${CARGO}" build --release --locked
else
  "${CARGO}" build --release --locked
fi

echo "==> Montando ${APP_DIR}"
rm -rf "${APP_DIR}"
mkdir -p "${CONTENTS}/MacOS" "${CONTENTS}/Resources"
cp "target/release/${BIN_NAME}" "${CONTENTS}/MacOS/${BIN_NAME}"
chmod +x "${CONTENTS}/MacOS/${BIN_NAME}"

# Ícone .icns a partir do PNG 1024 px.
ICONSET_DIR="$(mktemp -d)/AppIcon.iconset"
mkdir -p "${ICONSET_DIR}"
for size in 16 32 128 256 512; do
  sips -z "${size}" "${size}" assets/icon.png --out "${ICONSET_DIR}/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "${double}" "${double}" assets/icon.png --out "${ICONSET_DIR}/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "${ICONSET_DIR}" -o "${CONTENTS}/Resources/AppIcon.icns"
rm -rf "$(dirname "${ICONSET_DIR}")"
cp assets/icon.png "${CONTENTS}/Resources/icon.png"

# Info.plist com permissão de microfone e versão.
sed "s/__VERSION__/${VERSION}/g" packaging/Info.plist > "${CONTENTS}/Info.plist"
"${PLIST_TOOL}" -lint "${CONTENTS}/Info.plist" >/dev/null
printf 'APPL????' > "${CONTENTS}/PkgInfo"

# Licenças e créditos.
cp LICENSE "${CONTENTS}/Resources/LICENSE"
if [ -f THIRD_PARTY_NOTICES.md ]; then
  cp THIRD_PARTY_NOTICES.md "${CONTENTS}/Resources/THIRD_PARTY_NOTICES.md"
fi

# Assinatura ad-hoc: suficiente para uso local e para o macOS lembrar da permissão
# de microfone. Para distribuir fora do GitHub, assine com Developer ID e notarize.
if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "${APP_DIR}" >/dev/null
  echo "==> Assinado em modo ad-hoc"
fi

echo "==> Pronto: ${APP_DIR}"
echo "    Abra com: open \"${APP_DIR}\""
