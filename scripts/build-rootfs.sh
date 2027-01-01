#!/usr/bin/env bash
# Assemble SubsonicOS Alpine Linux AArch64 rootfs with BUILD-TIME mkinitfs.
# Strictly AArch64 only. Run on an Alpine AArch64 host/container/CI runner as root.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ROOTFS_DIR="${ROOTFS_DIR:-$REPO_ROOT/build/rootfs}"
KERNEL_TRACK="${KERNEL_TRACK:-7.3-lts}"
KERNEL_MODULES_DIR="${KERNEL_MODULES_DIR:-$REPO_ROOT/build/kernel/modules/lib/modules}"
APK_ARCH="aarch64"

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "ERROR: build-rootfs.sh must run on Linux (Alpine AArch64 builder)." >&2
  exit 1
fi
if [[ "$(uname -m)" != "aarch64" ]]; then
  echo "ERROR: SubsonicOS rootfs builder is AArch64-only (detected $(uname -m))." >&2
  exit 1
fi
if [[ "$(id -u)" -ne 0 ]]; then
  echo "ERROR: build-rootfs.sh requires root privileges for apk --root and ownership." >&2
  exit 1
fi

rm -rf "$ROOTFS_DIR"
mkdir -p "$ROOTFS_DIR/etc/apk" "$ROOTFS_DIR/etc/subsonic" "$ROOTFS_DIR/etc/xdg" "$ROOTFS_DIR/usr/local/bin"

cp "$REPO_ROOT/os/alpine/repositories" "$ROOTFS_DIR/etc/apk/repositories"

mapfile -t PACKAGES < <(grep -vE '^\s*(#|$)' "$REPO_ROOT/os/alpine/packages.aarch64")
echo "==> Installing ${#PACKAGES[@]} Alpine ${APK_ARCH} packages into $ROOTFS_DIR"
apk --root "$ROOTFS_DIR" --initdb --arch "$APK_ARCH" --allow-untrusted add "${PACKAGES[@]}"

# Install SubsonicOS configs & session scripts
install -m 0644 "$REPO_ROOT/os/kwin/kwinrc" "$ROOTFS_DIR/etc/xdg/kwinrc"
install -m 0755 "$REPO_ROOT/os/alpine/subsonic-session.sh" "$ROOTFS_DIR/usr/local/bin/subsonic-session.sh"
install -m 0755 "$REPO_ROOT/os/openrc/subsonic-session" "$ROOTFS_DIR/etc/init.d/subsonic-session"
echo "subsonic" > "$ROOTFS_DIR/etc/hostname"
echo "kernel_track=${KERNEL_TRACK}" > "$ROOTFS_DIR/etc/subsonic/release"

# Configure minimal OpenRC runlevels
for svc in devfs dmesg mdev hwdrivers; do
  ln -sf "/etc/init.d/$svc" "$ROOTFS_DIR/etc/runlevels/sysinit/$svc" 2>/dev/null || true
done
for svc in hwclock modules sysctl hostname bootmisc urandom; do
  ln -sf "/etc/init.d/$svc" "$ROOTFS_DIR/etc/runlevels/boot/$svc" 2>/dev/null || true
done
for svc in dbus udev udev-trigger seatd networkmanager subsonic-session; do
  mkdir -p "$ROOTFS_DIR/etc/runlevels/default"
  ln -sf "/etc/init.d/$svc" "$ROOTFS_DIR/etc/runlevels/default/$svc" 2>/dev/null || true
done

# Build initramfs at IMAGE CONSTRUCTION TIME (not runtime boot)
if [[ -d "$KERNEL_MODULES_DIR" ]]; then
  mkdir -p "$ROOTFS_DIR/lib/modules"
  cp -a "$KERNEL_MODULES_DIR/." "$ROOTFS_DIR/lib/modules/"
  KVER="$(ls "$ROOTFS_DIR/lib/modules" | head -n1)"
  echo "==> Generating build-time initramfs with mkinitfs for kernel ${KVER}"
  chroot "$ROOTFS_DIR" /sbin/mkinitfs -F "base virtio ext4 keymap" "$KVER"
fi

echo "==> Rootfs ready: $ROOTFS_DIR"
