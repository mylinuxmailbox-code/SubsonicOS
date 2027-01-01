#!/usr/bin/env bash
# Boot SubsonicOS AArch64 image in QEMU virt (Tier 1 MVP target).
# Works on macOS Apple Silicon (HVF if available, else TCG) and Linux ARM64 (KVM).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
KERNEL_TRACK="${KERNEL_TRACK:-7.3-lts}"
KERNEL_IMG="${KERNEL_IMG:-$REPO_ROOT/build/kernel/Image-${KERNEL_TRACK}}"
INITRD_IMG="${INITRD_IMG:-$REPO_ROOT/build/rootfs/boot/initramfs-${KERNEL_TRACK}}"
DISK_IMG="${DISK_IMG:-$REPO_ROOT/build/subsonic-aarch64-${KERNEL_TRACK}.img}"
RAM_MB="${RAM_MB:-2048}"
CPUS="${CPUS:-2}"

if ! command -v qemu-system-aarch64 >/dev/null 2>&1; then
  echo "ERROR: qemu-system-aarch64 not found." >&2
  exit 1
fi
if [[ ! -f "$KERNEL_IMG" || ! -f "$DISK_IMG" ]]; then
  echo "ERROR: Missing artifacts:" >&2
  echo "  KERNEL_IMG=$KERNEL_IMG" >&2
  echo "  DISK_IMG=$DISK_IMG" >&2
  echo "Build them on Linux/CI first via build-kernel.sh, build-rootfs.sh, build-image.sh." >&2
  exit 1
fi

ACCEL="tcg"
if [[ "$(uname -s)" == "Darwin" && "$(uname -m)" == "arm64" ]]; then
  ACCEL="hvf"
elif [[ "$(uname -s)" == "Linux" && -r /dev/kvm ]]; then
  ACCEL="kvm"
fi

INITRD_ARGS=()
if [[ -f "$INITRD_IMG" ]]; then
  INITRD_ARGS=(-initrd "$INITRD_IMG")
fi

echo "==> Booting SubsonicOS (${KERNEL_TRACK}) on qemu-system-aarch64 (accel=${ACCEL}, ram=${RAM_MB}MB)"
exec qemu-system-aarch64 \
  -machine "virt,accel=${ACCEL}" \
  -cpu max \
  -smp "$CPUS" \
  -m "$RAM_MB" \
  -kernel "$KERNEL_IMG" \
  "${INITRD_ARGS[@]}" \
  -append "root=/dev/vda rw console=ttyAMA0 quiet" \
  -drive "file=${DISK_IMG},format=raw,if=virtio" \
  -device virtio-gpu-pci \
  -device virtio-keyboard-pci \
  -device virtio-mouse-pci \
  -nic user,model=virtio-net-pci \
  -serial mon:stdio
