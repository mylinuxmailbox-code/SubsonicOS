# SubsonicOS — Phase 2 System Architecture

**Status:** Approved Phase 2 Specification  
**Target Architecture:** `aarch64` (ARM64) exclusively. Zero `x86_64` targets.  
**AI Features:** None (permanently excluded).  
**Primary Objective:** Minimal total system resource consumption (RAM, CPU, wakeups, disk, boot time) with a Rust-native SubsonicOS desktop experience.

---

## 1. System Architecture Diagram

```mermaid
flowchart TB
    subgraph HW["ARM64 Hardware / QEMU virt"]
        CPU["ARMv8/v9 AArch64 CPU"]
        GPU["virtio-gpu / V3D / DRM+KMS"]
        DEV["NVMe/virtio-blk · NIC · Audio · BT · Input"]
    end

    subgraph KERNEL["Kernel & Firmware Layer (C / Upstream Rust Drivers)"]
        K["Linux 7.3 LTS (default) / Linux 7.4 (experimental)"]
        FW["linux-firmware (device-matched only)"]
    end

    subgraph BASE["Alpine Linux AArch64 Base (musl + OpenRC)"]
        INIT["mkinitfs → OpenRC"]
        APK["apk-tools (signed repos)"]
        NET["NetworkManager / wpa_supplicant"]
        AUD["PipeWire + WirePlumber"]
        DEV_M["eudev / dbus / seatd / elogind"]
    end

    subgraph COMP["Compositor Layer (C++ / Qt6 — Window Mgmt Only)"]
        KWIN["kwin_wayland (No Plasma Shell)"]
    end

    subgraph SHELL["SubsonicOS Desktop Shell (Rust + gtk4-rs)"]
        TOP["Top Bar (status, clock, net, audio, power)"]
        DOCK["Floating Liquid Glass Dock"]
        START["Start Menu (SubsonicOS Logo)"]
        SPOT["Spotlight (Super+Space, indexed)"]
        THEME["Theme Customization Service"]
        NOTIF["Notification Daemon (org.freedesktop.Notifications)"]
    end

    subgraph APPS["Preinstalled User Apps"]
        FINDER["Subsonic Finder (Rust + GTK4)"]
        TERM["Subsonic Terminal (Rust + GTK4 + PTY)"]
        TASK["Subsonic Task Manager (Rust + GTK4)"]
        SET["Subsonic Settings (Rust + GTK4)"]
        LUNAR["Lunar Browser (Rust + GTK4 + WebKitGTK 6.0)"]
    end

    subgraph SYS["SubsonicOS System Tools (Rust)"]
        HW_DET["subsonic-hwdetect (PCI/USB/DTB)"]
        ONB["subsonic-onboarding (First-Boot + Driver Orchestrator)"]
        UPD["subsonic-update (Signed APK Wrapper)"]
        IPC["subsonic-ipc (DBus / Unix Socket)"]
    end

    HW --> KERNEL --> BASE --> COMP
    COMP -->|Wayland / layer-shell / DBus| SHELL
    COMP -->|Wayland xdg-shell| APPS
    SHELL <--> IPC
    APPS <--> IPC
    SYS <--> APK
    SYS <--> BASE
```

**Design rules:**
- One compositor (`kwin_wayland`). Zero competing shells (`plasmashell` is NOT installed).
- One default GUI toolkit (`gtk4-rs`) for all SubsonicOS Rust apps.
- No duplicate notification, power, or settings daemons.
- Event-driven IPC (DBus / Unix domain sockets / `epoll`). No polling loops.

---

## 2. Repository Structure

```text
/Users/vihaang/SubsonicOS/
├── Cargo.toml                  # Workspace root (opt-level="z", lto=true, panic="abort", strip=true)
├── Cargo.lock
├── .gitignore
├── README.md
├── docs/
│   ├── ARCHITECTURE.md         # This specification
│   └── DEPENDENCIES.md         # Language audit & Alpine package inventory
├── assets/
│   └── branding/               # Original minimalist SubsonicOS SVG logo & icons
├── crates/
│   ├── subsonic-core/          # Zero/minimal-dep shared models, config, theme tokens, IPC types
│   ├── subsonic-ipc/           # Shared Unix socket / DBus client-server contracts
│   ├── subsonic-shell/         # Top bar, Floating Dock, Start Menu, Notifications, Theme live-apply
│   ├── subsonic-spotlight/     # Global search (Super+Space), incremental index, calculator, actions
│   ├── subsonic-finder/        # File manager (Subsonic Finder)
│   ├── subsonic-terminal/      # PTY terminal emulator (Subsonic Terminal)
│   ├── subsonic-taskman/       # Process, memory, service & hardware monitor (Task Manager)
│   ├── subsonic-settings/      # System Settings & Theme customization UI
│   ├── subsonic-hwdetect/      # PCI/USB/DTB/DRM/audio/net hardware scanner
│   ├── subsonic-onboarding/    # First-boot wizard & confirmed APK driver installer
│   └── subsonic-update/        # Signed APK update & kernel switch orchestrator
├── os/
│   ├── alpine/                 # Alpine AArch64 rootfs overlays, APKBUILD recipes, repos
│   ├── openrc/                 # Minimal OpenRC service definitions & runlevels
│   ├── kwin/                   # Minimal KWin config (compositor effects, layer rules, shortcuts)
│   ├── kernel/                 # Kernel config fragments (7.3-lts.config, 7.4-exp.config)
│   └── lunar/                  # Pinned Lunar Browser APKBUILD & integration manifest (read-only ref)
├── scripts/
│   ├── build-kernel.sh         # Configurable AArch64 kernel build (KERNEL_TRACK=7.3-lts|7.4-exp)
│   ├── build-rootfs.sh         # Reproducible Alpine AArch64 rootfs builder
│   ├── build-image.sh          # Produces bootable UEFI ARM64 disk image (QEMU virt / Pi 5)
│   └── run-qemu.sh             # Local qemu-system-aarch64 runner + benchmark harness
└── tests/
    └── benchmarks/             # Reproducible boot time, idle RAM, CPU & wakeup scripts
```

Note: `/Users/vihaang/Lunar` stays completely separate and unmodified. Integration in `os/lunar/` references a pinned commit/release tag.

---

## 3. Boot Sequence

```mermaid
sequenceDiagram
    participant FW as UEFI / Bootloader
    participant K as Linux 7.3 LTS (or 7.4)
    participant I as mkinitfs (initramfs)
    participant O as OpenRC (sysinit/boot/default)
    participant S as greetd / session launcher
    participant KW as kwin_wayland
    participant SH as subsonic-shell (Rust)

    FW->>K: Load Image + initramfs + DTB (if board requires)
    I["mkinitfs image (built at image-build time)"] --> O["switch_root → /sbin/init (OpenRC)"]
    O->>O: Start udev, dbus, seatd, networking, pipewire (lazy)
    O->>S: Launch minimal display/session manager
    S->>KW: Start kwin_wayland --exit-with-session
    KW->>SH: Spawn subsonic-shell (layer-shell surfaces)
    SH->>SH: Check /etc/subsonic/firstboot → run subsonic-onboarding if unset
    SH-->>KW: Ready (Top bar + Dock mounted, Start Menu + Spotlight lazy)
```

**Boot targets (to be measured in Phase 3/9, not assumed):**
- No splash video, no Plymouth bloat.
- OpenRC services kept strictly minimal (no CUPS, no Avahi, no Snapper, no Tracker/Baloo indexer, no Plasma workspace daemons).

---

## 4. Compositor & Shell Integration Design

**Compositor:** `kwin_wayland` (C++/Qt6) — responsible strictly for:
- DRM/KMS mode setting and GPU compositing.
- Window placement, tiling, resizing, focus, workspaces/virtual desktops.
- Input routing (libinput) and global shortcut dispatch.
- Client buffer presentation and optional restrained blur/opacity effects.

**SubsonicOS Rust Shell (`subsonic-shell`)** — responsible for everything user-facing:
- **Top Bar:** Wayland `zwlr_layer_shell_v1` top surface (anchored top, exclusive zone set so windows never overlap).
- **Floating Dock:** Wayland `zwlr_layer_shell_v1` bottom surface (margin offset for floating Liquid Glass look, optional auto-hide, exclusive zone configurable).
- **Start Menu:** Lazy-created popup/overlay surface triggered by SubsonicOS logo icon or `Super` tap. Reads `.desktop` files on startup + watches directory via `inotify` (zero polling).
- **Spotlight:** Lazy-created centered overlay (`Super+Space`, `Ctrl+Space` fallback). Searches `.desktop` apps, settings index, recent files, calculator, and system actions. Uses bounded in-memory index; zero continuous full-disk scan.
- **Notifications:** Implements `org.freedesktop.Notifications` over DBus inside `subsonic-shell` (no separate notification daemon).
- **Theme Customization Shell:** Writes GTK4 CSS tokens + KWin color/decoration config + wallpaper atomically; signals live reload over `subsonic-ipc`.

**Window-list integration caveat (critical verification item for Phase 4):**
- Use `zwlr_layer_shell_v1` for top bar and dock surfaces, **subject to runtime Wayland protocol verification** on the packaged KWin version.
- Treat `org_kde_plasma_window_management` as **optional, version-dependent KDE integration**, not a mandatory public API. If absent or incompatible on the shipped KWin build, fall back cleanly to launcher-only dock behavior without crashing or spawning `plasmashell`.

---

## 5. Rust Application Architecture

All SubsonicOS apps share `subsonic-core` and `subsonic-ipc`, built with `gtk4-rs` against Alpine's system `gtk4` + `cairo` + `pango` + `glib` libraries.

| App | Crate | Key Technical Design |
| --- | --- | --- |
| **Subsonic Finder** | `subsonic-finder` | Native `std::fs` + `gio`, `inotify` directory watch, lazy thumbnail cache (bounded LRU on disk), archive support via system `libarchive`/CLI tools, permissions dialog, storage meter (`statvfs`). |
| **Subsonic Terminal** | `subsonic-terminal` | Real PTY (`openpty` / `portable-pty`) + ANSI/VT parser (`vte` crate) + GTK4 drawing/text view (or `vte4` evaluation if memory/latency wins — benchmark first). Shell integration defaults to `/bin/sh` (`ash`) or user shell. Tabs with zero idle timers. |
| **Subsonic Task Manager** | `subsonic-taskman` | Reads `/proc` and `/sys` directly on adaptive interval (paused when window hidden/unfocused). Process kill with privilege check. OpenRC service list. Real DRM/thermal sensors only — never fabricates GPU metrics. |
| **Subsonic Settings** | `subsonic-settings` | Apple System Settings-inspired two-pane GTK4 layout. Every toggle writes real config: Appearance/Theme (`subsonic-core` tokens + KWin), Display (`kscreen-doctor`/DRM), Network (`nmcli`/DBus), Bluetooth (`bluetoothctl`/BlueZ DBus), Sound (`wpctl`/PipeWire), Keyboard/Mouse (`kwinrc`), Power, Storage, Users, Security, Apps, Updates (`subsonic-update`), Hardware (`subsonic-hwdetect`), Accessibility, System Info. |
| **Lunar Browser** | `os/lunar/` (external pinned ref) | Existing `Lunar/Linux` Rust + GTK4 + WebKitGTK 6.0 browser packaged as native Alpine `.apk` (`aarch64`). Includes all fixed bugs from Lunar commit `51b2bb1` (ad blocker `UserContentFilterStore`, interactive tab bar, history/star sync, Stealth ephemeral `NetworkSession`, URL/security fixes). |

**Release build profile (`Cargo.toml`):**
```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

---

## 6. Dependency & Package Inventory

Full table lives in [DEPENDENCIES.md](DEPENDENCIES.md). Summary rules:
- **Zero Electron, zero Chromium, zero Python/Node/JS runtimes in base OS.**
- **Zero Plasma workspace apps** (`plasma-desktop`, `dolphin`, `konsole`, `kate`, `discover`, `baloo`, `kmail`, `okular` are all excluded).
- **Zero AI frameworks or local model daemons.**
- **Only system-critical C/C++ retained:** Linux kernel, `musl`, `busybox`, `OpenRC`, `apk-tools`, `eudev`, `dbus`, `seatd`, `mesa`, `pipewire`, `wireplumber`, `bluez`, `NetworkManager`, `kwin_wayland` (+ minimal Qt6/KDE Frameworks runtime deps), `gtk4`, `webkit2gtk-6.0`.

---

## 7. ARM64 Hardware Support Matrix

| Tier | Target | Bootloader / Kernel | GPU | Network / Audio / Power | Status |
| --- | --- | --- | --- | --- | --- |
| **Tier 1 (MVP / CI)** | **QEMU `virt` ARM64 (UEFI)** | EDK2 AAVMF + Linux `7.3` LTS (`7.4` opt) | `virtio-gpu` (virgl/software) | `virtio-net`, `virtio-sound`, `virtio-input` | Phase 3 target |
| **Tier 2 (First real HW)** | **Raspberry Pi 5** | Pi UEFI / Firmware + DTB + Linux `7.3` LTS / `7.4` | V3D / VC4 (Mesa) | Broadcom Wi-Fi/BT firmware, HDMI/ALSA | Post-MVP |
| **Tier 3 (Research)** | **ARM64 UEFI Laptops (Snapdragon X etc.)** | SoC-specific DTB + firmware | Adreno (`msm`) | Heavy firmware/suspend complexity | Not promised |
| **Tier 4 (Out of scope)** | **Apple Silicon (M1–M4)** | Requires `m1n1` + U-Boot + Asahi kernel | Asahi AGX | Separate distro track | Out of scope |

Single generic ARM64 UEFI image targets **Tier 1** first. Board-specific images require separate DTB/firmware/bootloader profiles.

---

## 8. Kernel Configuration Strategy

- **Default production track:** **Linux `7.3` LTS** (`os/kernel/7.3-lts.config`) — receives long-term security and stability fixes.
- **Optional experimental track:** **Linux `7.4`** (`os/kernel/7.4-exp.config`) — released Dec 20, 2026 as mainline; opt-in only via `KERNEL_TRACK=7.4-exp`.
- **Configurable build:** `scripts/build-kernel.sh` accepts `KERNEL_TRACK` and outputs kernel `Image`, modules tarball, and versioned APK metadata.
- **Config principles:**
  - `CONFIG_ARM64` only.
  - Enable `virtio_*`, `DRM`, `DRM_VIRTIO_GPU`, `SND_*`, `BT`, `CFG80211`/`MAC80211`, `EXT4_FS`, `BTRFS_FS`, `OVERLAY_FS`, `ZRAM` (compressed swap for low-RAM devices), `CGROUPS`, `SECCOMP`, `BPF_SYSCALL` (minimal).
  - Disable debug/tracing bloat, legacy x86 drivers, unused filesystems, and unnecessary enterprise networking stacks.
  - Keep kernel module tree trimmed to target hardware profile.

---

## 9. Initial Memory & CPU Budgets (Targets — To Be Measured)

All numbers below are **engineering budgets**, not benchmark results. Actual measured numbers will replace them in Phase 3 and Phase 9 on QEMU `virt` ARM64 (`2 vCPU`, `2 GB RAM`, `1280×800`).

| Component | Idle RAM Budget (RSS/PSS) | Idle CPU Budget | Notes |
| --- | --- | --- | --- |
| Kernel + OpenRC + base daemons (`dbus`, `udevd`, `seatd`, `NetworkManager`, `pipewire`) | `<= 140 MB` | `< 0.5%` | Excludes page cache |
| `kwin_wayland` (C++/Qt6) | `<= 160 MB` | `< 0.5%` | Single output, minimal effects |
| `subsonic-shell` (top bar + dock + lazy Start/Spotlight + notifications) | `<= 45 MB` | `< 0.2%` | Zero polling; Start/Spotlight destroyed or hidden when closed |
| **Total Idle Desktop (no apps open)** | **`<= 345 MB`** | **`<= 1.2%`** | Re-evaluate KWin vs Smithay if KWin exceeds budget significantly |
| `subsonic-finder` (when open) | `<= 40 MB` | `< 0.1%` | Lazy thumbnails |
| `subsonic-terminal` (when open) | `<= 25 MB` | `< 0.1%` | Single PTY |
| `subsonic-taskman` (when open) | `<= 30 MB` | `< 1.0%` | Pauses sampling when unfocused |
| `subsonic-settings` (when open) | `<= 40 MB` | `< 0.1%` | On-demand writes |
| Boot time to desktop (QEMU `virt`) | Target `<= 8 s` | — | UEFI + kernel + OpenRC + KWin + shell |

---

## 10. MVP Implementation Sequence

1. **Phase 3 — Foundation:**
   - Initialize Cargo workspace (`subsonic-core`, `subsonic-ipc`).
   - Add Alpine AArch64 rootfs & UEFI QEMU `virt` image scripts (`KERNEL_TRACK=7.3-lts` default, `7.4-exp` flag).
   - Set up GitHub Actions `ubuntu-24.04-arm` build workflow (verify runner availability based on repo visibility: free on public repos, billed/org-plan gated on private repos).
   - Boot to Wayland session in `qemu-system-aarch64`, record real boot time & idle RAM.
2. **Phase 4 — Desktop Shell (`subsonic-shell` + `subsonic-spotlight`):**
   - Original minimalist SubsonicOS SVG logo.
   - `zwlr_layer_shell_v1` top bar & floating Liquid Glass dock.
   - Verify KWin window list protocol (`org_kde_plasma_window_management`).
   - Start Menu, Spotlight (`Super+Space`), Notification daemon, Theme customization live-reload.
3. **Phase 5 — Core Rust Apps:**
   - `subsonic-terminal` → `subsonic-finder` → `subsonic-taskman` → `subsonic-settings`.
   - Unit tests + real system integration checks on QEMU.
4. **Phase 6 — Hardware Detection & Onboarding:**
   - `subsonic-hwdetect` (PCI/USB/DTB/DRM) + `subsonic-onboarding` (signed APK lookup, user confirmation, verification, recovery docs).
5. **Phase 7 — Lunar Browser Integration:**
   - Audit `WebKitGTK 6.0` on Alpine AArch64 `musl`.
   - Package pinned `Lunar/Linux` commit (`51b2bb1` or newer) as native `lunar-browser.apk` via `os/lunar/APKBUILD`.
6. **Phase 8 — Optimization & Benchmarks:**
   - Profile real RSS/PSS, idle CPU, wakeups, disk footprint, boot time.
   - Trim unneeded Qt6/KDE/Alpine deps. Decide whether to evaluate `smithay` for v2.
7. **Phase 9 — Release Readiness:**
   - Fresh install, reboot, shutdown, update, recovery, scaling, keyboard shortcuts, and Tier 2 (Raspberry Pi 5) validation.
