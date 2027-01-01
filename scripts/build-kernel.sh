#!/usr/bin/env bash
# Build SubsonicOS AArch64 Linux kernel (default: 7.3 LTS, optional: 7.4 experimental).
# Strictly ARM64 only. Run on a Linux host/CI runner with kernel build deps installed.
set -euo pipefail

KERNEL_TRACK="${KERNEL_TRACK:-7.3-lts}"
OUT_DIR="${OUT_DIR:-build/kernel}"
JOBS="${JOBS:-$(nproc 2>/dev/null || echo 4)}"
REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"

case "$KERNEL_TRACK" in
  7.3-lts)
    KERNEL_VERSION="${KERNEL_VERSION:-7.3.11}"
    FRAGMENTS=("$REPO_ROOT/os/kernel/7.3-lts.config")
    ;;
  7.4-exp)
    KERNEL_VERSION="${KERNEL_VERSION:-7.4}"
    FRAGMENTS=("$REPO_ROOT/os/kernel/7.3-lts.config" "$REPO_ROOT/os/kernel/7.4-exp.config")
    ;;
  *)
    echo "ERROR: Unsupported KERNEL_TRACK='$KERNEL_TRACK' (use 7.3-lts or 7.4-exp)" >&2
    exit 1
    ;;
esac

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "ERROR: build-kernel.sh must run on Linux (AArch64 native or cross-compile host)." >&2
  exit 1
fi

ARCH="arm64"
CROSS_COMPILE="${CROSS_COMPILE:-}"
if [[ "$(uname -m)" != "aarch64" && -z "$CROSS_COMPILE" ]]; then
  echo "ERROR: Non-aarch64 host requires CROSS_COMPILE=aarch64-linux-gnu- (no x86_64 builds allowed)." >&2
  exit 1
fi

case "$OUT_DIR" in
  /*) ;;
  *) OUT_DIR="$REPO_ROOT/$OUT_DIR" ;;
esac

mkdir -p "$OUT_DIR"
SRC_TARBALL="$OUT_DIR/linux-${KERNEL_VERSION}.tar.xz"
SRC_DIR="$OUT_DIR/linux-${KERNEL_VERSION}"

if [[ ! -d "$SRC_DIR" ]]; then
  MAJOR="${KERNEL_VERSION%%.*}"
  URL="https://cdn.kernel.org/pub/linux/kernel/v${MAJOR}.x/linux-${KERNEL_VERSION}.tar.xz"
  echo "==> Downloading Linux ${KERNEL_VERSION} from ${URL}"
  curl -fsSL "$URL" -o "$SRC_TARBALL"
  tar -xf "$SRC_TARBALL" -C "$OUT_DIR"
fi

echo "==> Configuring ARM64 kernel (${KERNEL_TRACK})"
make -C "$SRC_DIR" ARCH="$ARCH" CROSS_COMPILE="$CROSS_COMPILE" defconfig
"$SRC_DIR/scripts/kconfig/merge_config.sh" -m -O "$SRC_DIR" "$SRC_DIR/.config" "${FRAGMENTS[@]}"
make -C "$SRC_DIR" ARCH="$ARCH" CROSS_COMPILE="$CROSS_COMPILE" olddefconfig

echo "==> Building Image and modules (${JOBS} jobs)"
make -C "$SRC_DIR" ARCH="$ARCH" CROSS_COMPILE="$CROSS_COMPILE" -j"$JOBS" Image modules
make -C "$SRC_DIR" ARCH="$ARCH" CROSS_COMPILE="$CROSS_COMPILE" INSTALL_MOD_PATH="$OUT_DIR/modules" modules_install

cp "$SRC_DIR/arch/arm64/boot/Image" "$OUT_DIR/Image-${KERNEL_TRACK}"
cp "$SRC_DIR/.config" "$OUT_DIR/config-${KERNEL_TRACK}"
echo "==> Kernel ready: $OUT_DIR/Image-${KERNEL_TRACK}"
