#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="${ROOT_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"
VERSION="${VERSION:-$(sed -nE 's/^version[[:space:]]*=[[:space:]]*"([^"]+)"/\1/p' "${ROOT_DIR}/Cargo.toml" | head -n 1)}"
APPIMAGE_ARCH="${APPIMAGE_ARCH:-x86_64}"
TARGET="${TARGET:-${APPIMAGE_ARCH}-unknown-linux-gnu}"
BIN_PATH="${BIN_PATH:-${ROOT_DIR}/target/${TARGET}/release/pathfinder}"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/dist}"

if [[ ! -f "${BIN_PATH}" ]]; then
  echo "Error: compiled binary not found at ${BIN_PATH}" >&2
  exit 1
fi

mkdir -p "${OUT_DIR}"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "${WORK_DIR}"' EXIT

APPDIR="${WORK_DIR}/Pathfinder.AppDir"
mkdir -p \
  "${APPDIR}/usr/bin" \
  "${APPDIR}/usr/share/pathfinder/locales" \
  "${APPDIR}/usr/share/applications" \
  "${APPDIR}/usr/share/icons/hicolor/256x256/apps" \
  "${APPDIR}/usr/share/icons/hicolor/scalable/apps"

install -m 755 "${BIN_PATH}" "${APPDIR}/usr/bin/pathfinder"
install -m 644 "${ROOT_DIR}/locales/"*.json "${APPDIR}/usr/share/pathfinder/locales/"
install -m 644 "${ROOT_DIR}/packaging/linux/pathfinder.desktop" "${APPDIR}/pathfinder.desktop"
install -m 644 "${ROOT_DIR}/packaging/linux/pathfinder.desktop" "${APPDIR}/usr/share/applications/pathfinder.desktop"
install -m 644 "${ROOT_DIR}/build/icon.png" "${APPDIR}/pathfinder.png"
install -m 644 "${ROOT_DIR}/build/icon.png" "${APPDIR}/.DirIcon"
install -m 644 "${ROOT_DIR}/build/icon.png" "${APPDIR}/usr/share/icons/hicolor/256x256/apps/pathfinder.png"
install -m 644 "${ROOT_DIR}/build/icon.svg" "${APPDIR}/usr/share/icons/hicolor/scalable/apps/pathfinder.svg"

cat > "${APPDIR}/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export PATHFINDER_LOCALES_DIR="${HERE}/usr/share/pathfinder/locales"
exec "${HERE}/usr/bin/pathfinder" "$@"
EOF
chmod 755 "${APPDIR}/AppRun"

APPIMAGETOOL="${APPIMAGETOOL:-}"
if [[ -z "${APPIMAGETOOL}" ]]; then
  if command -v appimagetool >/dev/null 2>&1; then
    APPIMAGETOOL="$(command -v appimagetool)"
  else
    TOOL_URL="https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-${APPIMAGE_ARCH}.AppImage"
    APPIMAGETOOL="${WORK_DIR}/appimagetool"
    curl -fsSL "${TOOL_URL}" -o "${APPIMAGETOOL}"
    chmod 755 "${APPIMAGETOOL}"
  fi
fi

OUT_FILE="${OUT_DIR}/pathfinder-${VERSION}-linux-${APPIMAGE_ARCH}.AppImage"
ARCH="${APPIMAGE_ARCH}" APPIMAGE_EXTRACT_AND_RUN=1 "${APPIMAGETOOL}" --no-appstream "${APPDIR}" "${OUT_FILE}"
chmod 755 "${OUT_FILE}"
echo "Built AppImage: ${OUT_FILE}"
