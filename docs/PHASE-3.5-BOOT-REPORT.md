# SubsonicOS — Phase 3.5 Verified First ARM64 Boot Report

**Date:** 2027-01-01  
**Branch:** `phase-3.5-boot-verify`  
**Build commit:** `4765974` (CI run [53120381421](https://github.com/mylinuxmailbox-code/SubsonicOS/actions/runs/53120381421))  
**Local boot host:** macOS ARM64 (`Darwin 27.3.0`, Apple Silicon HVF via `/opt/homebrew/bin/qemu-system-aarch64`)

## Verified Artifacts
- Kernel: `build/kernel/Image-7.3-lts` — `48 MB` — `Linux kernel ARM64 boot executable Image, little-endian, 4K pages`
- Rootfs disk image: `build/subsonic-aarch64-7.3-lts.img` — `2.0 GB` raw ext4 (`subsonic-root`)
- CI artifact: `subsonic-arm64-boot-verify` (ID `18393714362`, `363,600,708` bytes compressed)

## QEMU Boot Command
```bash
qemu-system-aarch64 \
  -machine virt,accel=hvf \
  -cpu host \
  -smp 2 \
  -m 2048 \
  -display none \
  -kernel /Users/vihaang/SubsonicOS/build/kernel/Image-7.3-lts \
  -append "root=/dev/vda rw console=ttyAMA0 subsonic.autopoweroff=1" \
  -drive file=/Users/vihaang/SubsonicOS/build/subsonic-aarch64-7.3-lts.img,format=raw,if=virtio \
  -device virtio-net-pci \
  -serial stdio
```

## Real Measured Results (Console Boot — NOT Graphical Yet)
| Metric | Measured Value |
| --- | --- |
| Kernel version | `Linux subsonic 7.3.11-subsonic-lts #1 SMP PREEMPT aarch64` |
| Init system | `OpenRC 0.64.3` |
| Kernel boot → OpenRC `local` ready | **`1.33 s`** (`UPTIME=1.33 2.29`) |
| Clean power down | **`1.351465 s`** |
| `MemTotal` | `2,016,832 kB` (~`1,970 MB`) |
| `MemFree` | `1,927,100 kB` (~`1,882 MB`) |
| `MemAvailable` | `1,918,592 kB` (~`1,874 MB`) |
| **Total used RAM (kernel + OpenRC + udev + dbus + seatd + NetworkManager)** | **`~96 MB`** (`98,240 kB`) |
| Disk used (ext4 `/`) | `993.0 MB / 1.9 GB (54%)` |
| `kwin_wayland` installed | `KWIN_PRESENT=yes` |
| `plasmashell` installed | `PLASMA_SHELL_PRESENT=no` |
| Kernel panic | **None** |

## Real Process Snapshot (Userspace)
- `init` (`844 KB`), `openrc` (`760 KB`), `udevd` (workers `1.3–3.3 MB`), `dbus-daemon` (`1.2 MB`), `seatd` (`560 KB`), `NetworkManager` (`9.1 MB`), `supervise-daemon` (`552 KB`).

## Known Issues / Limitations
1. **`mdev` warning:** `mdev` is in `sysinit` alongside `eudev` in `default`, logging `can't create /proc/sys/kernel/hotplug`. Remove `mdev` in next cleanup.
2. **`sysctl` notice:** `net.ipv4.tcp_syncookies` unknown key (enable `CONFIG_SYN_COOKIES=y` or remove from sysctl config).
3. **Graphical session (KWin Wayland):** **NOT YET TESTED.** Console boot verified; `kwin_wayland` presence confirmed and `plasmashell` confirmed absent. The `<= 345 MB` desktop RAM budget is **not yet achieved/claimed** until KWin + `subsonic-shell` run and are measured.
4. **CI run `53120381421` flag bug:** Fixed in `8191f93` (`-nographic` collided with `-serial stdio`).
