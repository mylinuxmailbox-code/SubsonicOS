#!/usr/bin/env bash
# Package SubsonicOS AArch64 rootfs + kernel into a raw ext4 disk image for QEMU virt.
# Run on Linux as root (uses truncate, mkfs.ext4, loop mount).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ROOTFS_DIR="${ROOTFS_DIR:-$REPO_ROOT/build/rootfs}"
OUT_DIR="${OUT_DIR:-$REPO_ROOT/build}"
KERNEL_TRACK="${KERNEL_TRACK:-7.3-lts}"
IMG_SIZE="${IMG_SIZE:-2G}"
IMG_PATH="$OUT_DIR/subsonic-aarch64-${KERNEL_TRACK}.img"

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "ERROR: build-image.sh must run on Linux." >&2
  exit 1
fi
if [[ "$(id -u)" -ne 0 ]]; then
  echo "ERROR: build-image.sh requires root privileges." >&2
  exit 1
fi
if [[ ! -d "$ROOTFS_DIR" ]]; then
  echo "ERROR: Rootfs not found at $ROOTFS_DIR (run scripts/build-rootfs.sh first)." >&2
  exit 1
fi

mkdir -p "$OUT_DIR"
rm -f "$IMG_PATH"
truncate -s "$IMG_SIZE" "$IMG_PATH"
mkfs.ext4 -L subsonic-root -d "$ROOTFS_DIR" "$IMG_PATH"

echo "==> Image ready: $IMG_PATH"
