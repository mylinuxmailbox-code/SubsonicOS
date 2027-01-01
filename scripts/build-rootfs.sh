#!/usr/bin/env bash
# Assemble SubsonicOS Alpine Linux AArch64 rootfs with BUILD-TIME mkinitfs.
# Strictly AArch64 only. Run on a Linux AArch64 host/container/CI runner as root.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ROOTFS_DIR="${ROOTFS_DIR:-$REPO_ROOT/build/rootfs}"
KERNEL_TRACK="${KERNEL_TRACK:-7.3-lts}"
KERNEL_MODULES_DIR="${KERNEL_MODULES_DIR:-$REPO_ROOT/build/kernel/modules/lib/modules}"
APK_ARCH="aarch64"
APK_REPO_MAIN="https://dl-cdn.alpinelinux.org/alpine/edge/main/aarch64"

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

APK_BIN=""
if command -v apk >/dev/null 2>&1; then
  APK_BIN="$(command -v apk)"
else
  TOOLS_DIR="$REPO_ROOT/build/apk-tools"
  mkdir -p "$TOOLS_DIR"
  echo "==> Host lacks apk; fetching official Alpine aarch64 apk-tools-static"
  APK_PKG="$(curl -fsSL "${APK_REPO_MAIN}/" | grep -oE 'apk-tools-static-[0-9][^"]+\.apk' | head -n1)"
  if [[ -z "$APK_PKG" ]]; then
    echo "ERROR: Could not locate apk-tools-static in ${APK_REPO_MAIN}" >&2
    exit 1
  fi
  curl -fsSL "${APK_REPO_MAIN}/${APK_PKG}" -o "$TOOLS_DIR/apk-tools-static.apk"
  tar -xzf "$TOOLS_DIR/apk-tools-static.apk" -C "$TOOLS_DIR" sbin/apk.static
  APK_BIN="$TOOLS_DIR/sbin/apk.static"
  chmod +x "$APK_BIN"
fi

rm -rf "$ROOTFS_DIR"
mkdir -p \
  "$ROOTFS_DIR/etc/apk" \
  "$ROOTFS_DIR/etc/subsonic" \
  "$ROOTFS_DIR/etc/xdg" \
  "$ROOTFS_DIR/etc/local.d" \
  "$ROOTFS_DIR/etc/runlevels/sysinit" \
  "$ROOTFS_DIR/etc/runlevels/boot" \
  "$ROOTFS_DIR/etc/runlevels/default" \
  "$ROOTFS_DIR/usr/local/bin"

cp "$REPO_ROOT/os/alpine/repositories" "$ROOTFS_DIR/etc/apk/repositories"

# Bootstrap alpine-keys first, then verify signatures for all remaining packages.
echo "==> Bootstrapping Alpine ${APK_ARCH} database & keys"
"$APK_BIN" --root "$ROOTFS_DIR" --initdb --arch "$APK_ARCH" --allow-untrusted add alpine-keys

mapfile -t PACKAGES < <(grep -vE '^\s*(#|$)' "$REPO_ROOT/os/alpine/packages.aarch64")
echo "==> Installing ${#PACKAGES[@]} Alpine ${APK_ARCH} packages into $ROOTFS_DIR"
"$APK_BIN" --root "$ROOTFS_DIR" --arch "$APK_ARCH" add "${PACKAGES[@]}"

# Install SubsonicOS configs & session scripts
install -m 0644 "$REPO_ROOT/os/kwin/kwinrc" "$ROOTFS_DIR/etc/xdg/kwinrc"
install -m 0755 "$REPO_ROOT/os/alpine/subsonic-session.sh" "$ROOTFS_DIR/usr/local/bin/subsonic-session.sh"
install -m 0755 "$REPO_ROOT/os/openrc/subsonic-session" "$ROOTFS_DIR/etc/init.d/subsonic-session"
echo "subsonic" > "$ROOTFS_DIR/etc/hostname"
echo "kernel_track=${KERNEL_TRACK}" > "$ROOTFS_DIR/etc/subsonic/release"

# Install branding logo
mkdir -p "$ROOTFS_DIR/usr/share/subsonic/branding" "$ROOTFS_DIR/usr/share/applications"
install -m 0644 "$REPO_ROOT/assets/branding/subsonic-logo.svg" "$ROOTFS_DIR/usr/share/subsonic/branding/subsonic-logo.svg"

# Install compiled Alpine AArch64 GTK4 Rust binaries if provided
SUBSONIC_BIN_DIR="${SUBSONIC_BIN_DIR:-$REPO_ROOT/build/subsonic-bins}"
if [[ -d "$SUBSONIC_BIN_DIR" ]]; then
  echo "==> Installing SubsonicOS AArch64 binaries from $SUBSONIC_BIN_DIR"
  for bin in subsonic-shell subsonic-terminal subsonic-finder subsonic-taskman subsonic-settings subsonic-onboarding subsonic-update lunar-linux; do
    if [[ -f "$SUBSONIC_BIN_DIR/$bin" ]]; then
      install -m 0755 "$SUBSONIC_BIN_DIR/$bin" "$ROOTFS_DIR/usr/local/bin/$bin"
    fi
  done
fi

# Install desktop entries for Spotlight & Start Menu discovery
cat > "$ROOTFS_DIR/usr/share/applications/lunar-browser.desktop" <<'EOF'
[Desktop Entry]
Name=Lunar Browser
Comment=Lightweight Native Browser
Exec=lunar-linux
Type=Application
Categories=Network;WebBrowser;
EOF
cat > "$ROOTFS_DIR/usr/share/applications/subsonic-finder.desktop" <<'EOF'
[Desktop Entry]
Name=Subsonic Finder
Comment=File Manager
Exec=subsonic-finder
Type=Application
Categories=System;FileManager;
EOF
cat > "$ROOTFS_DIR/usr/share/applications/subsonic-terminal.desktop" <<'EOF'
[Desktop Entry]
Name=Subsonic Terminal
Comment=Interactive PTY Terminal
Exec=subsonic-terminal
Type=Application
Categories=System;TerminalEmulator;
EOF
cat > "$ROOTFS_DIR/usr/share/applications/subsonic-taskman.desktop" <<'EOF'
[Desktop Entry]
Name=Subsonic Task Manager
Comment=Processes & Memory
Exec=subsonic-taskman
Type=Application
Categories=System;Monitor;
EOF
cat > "$ROOTFS_DIR/usr/share/applications/subsonic-settings.desktop" <<'EOF'
[Desktop Entry]
Name=Subsonic Settings
Comment=System & Appearance
Exec=subsonic-settings
Type=Application
Categories=Settings;
EOF

# Basic fstab for QEMU virt ext4 root
cat > "$ROOTFS_DIR/etc/fstab" <<'EOF'
/dev/vda / ext4 rw,relatime 0 1
devpts /dev/pts devpts defaults 0 0
tmpfs /run tmpfs nodev,nosuid,size=20% 0 0
tmpfs /tmp tmpfs nodev,nosuid 0 0
EOF

# Configure serial console on ttyAMA0 for QEMU ARM64 virt
if ! grep -q "ttyAMA0" "$ROOTFS_DIR/etc/inittab" 2>/dev/null; then
  echo 'ttyAMA0::respawn:/sbin/getty -L 115200 ttyAMA0 vt100' >> "$ROOTFS_DIR/etc/inittab"
fi

# Configure minimal OpenRC runlevels (eudev handles device nodes; omit mdev to avoid hotplug warning)
for svc in devfs dmesg hwdrivers; do
  if [[ -e "$ROOTFS_DIR/etc/init.d/$svc" ]]; then
    ln -sf "/etc/init.d/$svc" "$ROOTFS_DIR/etc/runlevels/sysinit/$svc"
  fi
done
for svc in hwclock modules sysctl hostname bootmisc urandom; do
  if [[ -e "$ROOTFS_DIR/etc/init.d/$svc" ]]; then
    ln -sf "/etc/init.d/$svc" "$ROOTFS_DIR/etc/runlevels/boot/$svc"
  fi
done
for svc in dbus udev udev-trigger seatd networkmanager local; do
  if [[ -e "$ROOTFS_DIR/etc/init.d/$svc" ]]; then
    ln -sf "/etc/init.d/$svc" "$ROOTFS_DIR/etc/runlevels/default/$svc"
  fi
done

# First-boot telemetry & verification script (runs once via OpenRC local service)
cat > "$ROOTFS_DIR/etc/local.d/subsonic-verify.start" <<'EOF'
#!/bin/sh
echo "=== SUBSONIC_BOOT_READY ===" > /dev/ttyAMA0
echo "UNAME=$(uname -a)" > /dev/ttyAMA0
echo "UPTIME=$(cat /proc/uptime)" > /dev/ttyAMA0
echo "--- MEMINFO ---" > /dev/ttyAMA0
grep -E '^(MemTotal|MemFree|MemAvailable|Buffers|Cached):' /proc/meminfo > /dev/ttyAMA0
echo "--- DISK ---" > /dev/ttyAMA0
df -h / > /dev/ttyAMA0
echo "--- PROCESSES ---" > /dev/ttyAMA0
ps -o pid,rss,comm > /dev/ttyAMA0
echo "--- WAYLAND_CHECK ---" > /dev/ttyAMA0
command -v kwin_wayland >/dev/null 2>&1 && echo "KWIN_PRESENT=yes" > /dev/ttyAMA0 || echo "KWIN_PRESENT=no" > /dev/ttyAMA0
command -v plasmashell >/dev/null 2>&1 && echo "PLASMA_SHELL_PRESENT=yes" > /dev/ttyAMA0 || echo "PLASMA_SHELL_PRESENT=no" > /dev/ttyAMA0
for b in subsonic-shell subsonic-terminal subsonic-finder subsonic-taskman subsonic-settings subsonic-onboarding subsonic-update lunar-linux; do
  if [ -x "/usr/local/bin/$b" ]; then
    echo "APP_${b}=installed" > /dev/ttyAMA0
  else
    echo "APP_${b}=missing" > /dev/ttyAMA0
  fi
done
echo "=== SUBSONIC_VERIFY_DONE ===" > /dev/ttyAMA0
if grep -q "subsonic.autopoweroff=1" /proc/cmdline; then
  poweroff -f
fi
EOF
chmod 0755 "$ROOTFS_DIR/etc/local.d/subsonic-verify.start"

# Build initramfs at IMAGE CONSTRUCTION TIME (not runtime boot)
if [[ -d "$KERNEL_MODULES_DIR" ]]; then
  mkdir -p "$ROOTFS_DIR/lib/modules" "$ROOTFS_DIR/boot"
  cp -a "$KERNEL_MODULES_DIR/." "$ROOTFS_DIR/lib/modules/"
  KVER="$(ls "$ROOTFS_DIR/lib/modules" | head -n1)"
  echo "==> Generating build-time initramfs with mkinitfs for kernel ${KVER}"
  chroot "$ROOTFS_DIR" /sbin/mkinitfs -F "base virtio ext4" "$KVER"
  INITRAMFS_FILE="$(ls "$ROOTFS_DIR"/boot/initramfs-* 2>/dev/null | head -n1 || true)"
  if [[ -n "$INITRAMFS_FILE" ]]; then
    cp "$INITRAMFS_FILE" "$ROOTFS_DIR/boot/initramfs-${KERNEL_TRACK}"
    echo "==> Build-time initramfs ready: $ROOTFS_DIR/boot/initramfs-${KERNEL_TRACK}"
  else
    echo "WARNING: mkinitfs did not emit /boot/initramfs-*" >&2
  fi
fi

echo "==> Rootfs ready: $ROOTFS_DIR"
