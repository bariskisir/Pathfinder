#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
UNINSTALL=0
if [[ "$(id -u)" -eq 0 ]]; then
  PREFIX="/usr/local"
else
  PREFIX="${HOME}/.local"
fi

while [[ $# -gt 0 ]]; do
  case "$1" in
    --prefix)
      PREFIX="$2"
      shift 2
      ;;
    --uninstall)
      UNINSTALL=1
      shift
      ;;
    -h|--help)
      echo "Usage: ./install.sh [--prefix <dir>] [--uninstall]"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
done

BIN_DIR="${PREFIX}/bin"
SHARE_DIR="${PREFIX}/share/pathfinder"
APP_DIR="${PREFIX}/share/applications"
ICON_PNG_DIR="${PREFIX}/share/icons/hicolor/256x256/apps"
ICON_SVG_DIR="${PREFIX}/share/icons/hicolor/scalable/apps"

if [[ "${UNINSTALL}" -eq 1 ]]; then
  rm -f "${BIN_DIR}/pathfinder" "${BIN_DIR}/pathfinder.old"
  rm -rf "${SHARE_DIR}"
  rm -f "${APP_DIR}/pathfinder.desktop"
  rm -f "${ICON_PNG_DIR}/pathfinder.png" "${ICON_SVG_DIR}/pathfinder.svg"
  echo "Uninstalled Pathfinder from ${PREFIX}"
  exit 0
fi

mkdir -p "${BIN_DIR}" "${SHARE_DIR}/locales" "${APP_DIR}" "${ICON_PNG_DIR}" "${ICON_SVG_DIR}"
install -m 755 "${SCRIPT_DIR}/pathfinder" "${BIN_DIR}/pathfinder"
install -m 644 "${SCRIPT_DIR}/locales/"*.json "${SHARE_DIR}/locales/"
install -m 644 "${SCRIPT_DIR}/icon.png" "${ICON_PNG_DIR}/pathfinder.png"
install -m 644 "${SCRIPT_DIR}/icon.svg" "${ICON_SVG_DIR}/pathfinder.svg"
sed "s|^Exec=pathfinder|Exec=${BIN_DIR}/pathfinder|" "${SCRIPT_DIR}/pathfinder.desktop" > "${APP_DIR}/pathfinder.desktop"
chmod 644 "${APP_DIR}/pathfinder.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q "${APP_DIR}" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f "${PREFIX}/share/icons/hicolor" || true
fi

echo "Installed Pathfinder to ${BIN_DIR}/pathfinder"
if [[ ":${PATH}:" != *":${BIN_DIR}:"* ]]; then
  echo "Note: add ${BIN_DIR} to your PATH to launch 'pathfinder' from the terminal."
fi
