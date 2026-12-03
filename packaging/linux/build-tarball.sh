#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="${ROOT_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"
VERSION="${VERSION:-$(sed -nE 's/^version[[:space:]]*=[[:space:]]*"([^"]+)"/\1/p' "${ROOT_DIR}/Cargo.toml" | head -n 1)}"
ARCH_LABEL="${ARCH_LABEL:-x86_64}"
TARGET="${TARGET:-${ARCH_LABEL}-unknown-linux-gnu}"
BIN_PATH="${BIN_PATH:-${ROOT_DIR}/target/${TARGET}/release/pathfinder}"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/dist}"

if [[ ! -f "${BIN_PATH}" ]]; then
  echo "Error: compiled binary not found at ${BIN_PATH}" >&2
  exit 1
fi

mkdir -p "${OUT_DIR}"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "${WORK_DIR}"' EXIT

STAGE="${WORK_DIR}/pathfinder-${VERSION}-linux-${ARCH_LABEL}"
mkdir -p "${STAGE}/locales"
install -m 755 "${BIN_PATH}" "${STAGE}/pathfinder"
install -m 755 "${ROOT_DIR}/packaging/linux/install.sh" "${STAGE}/install.sh"
install -m 644 "${ROOT_DIR}/locales/"*.json "${STAGE}/locales/"
install -m 644 "${ROOT_DIR}/packaging/linux/pathfinder.desktop" "${STAGE}/pathfinder.desktop"
install -m 644 "${ROOT_DIR}/build/icon.png" "${STAGE}/icon.png"
install -m 644 "${ROOT_DIR}/build/icon.svg" "${STAGE}/icon.svg"
install -m 644 "${ROOT_DIR}/LICENSE" "${STAGE}/LICENSE"
install -m 644 "${ROOT_DIR}/README.md" "${STAGE}/README.md"

TAR_OUT="${OUT_DIR}/pathfinder-${VERSION}-linux-${ARCH_LABEL}.tar.gz"
tar -czf "${TAR_OUT}" -C "${WORK_DIR}" "pathfinder-${VERSION}-linux-${ARCH_LABEL}"
echo "Built Linux tarball: ${TAR_OUT}"
