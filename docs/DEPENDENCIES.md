# SubsonicOS — Dependency & Language Audit

Every non-Rust component requires a documented technical reason.

## 1. SubsonicOS-Owned Components (100% Rust)

| Component | Crate | Language | Toolkit / Runtime |
| --- | --- | --- | --- |
| Shared core types, theme tokens, config | `subsonic-core` | Rust | `std` (minimal deps) |
| IPC contracts | `subsonic-ipc` | Rust | Unix socket / DBus (`zbus` if needed) |
| Desktop shell (dock, top bar, Start, notifications, theme apply) | `subsonic-shell` | Rust | `gtk4-rs` + `gtk4-layer-shell` + `wayland-client` |
| Spotlight search | `subsonic-spotlight` | Rust | `gtk4-rs` + incremental index |
| Subsonic Finder | `subsonic-finder` | Rust | `gtk4-rs` + `gio` |
| Subsonic Terminal | `subsonic-terminal` | Rust | `gtk4-rs` + PTY (`nix`/`portable-pty`) |
| Subsonic Task Manager | `subsonic-taskman` | Rust | `gtk4-rs` + `/proc` + `/sys` |
| Subsonic Settings | `subsonic-settings` | Rust | `gtk4-rs` |
| Hardware detector | `subsonic-hwdetect` | Rust | `std` + `/sys` + `libudev`/sysfs |
| First-boot & driver onboarding | `subsonic-onboarding` | Rust | `gtk4-rs` + `apk` CLI wrapper |
| Update manager | `subsonic-update` | Rust | `std` + signed `apk` CLI wrapper |
| Lunar Browser UI/core | `lunar-linux` (external pinned ref) | Rust | `gtk4-rs` + `webkit6` (bindings to WebKitGTK 6.0) |

## 2. Upstream Non-Rust Exceptions (Required & Documented)

| Package / Layer | Upstream Language | Technical Reason |
| --- | --- | --- |
| Linux kernel (`7.3` LTS / `7.4` exp) | C (+ upstream Rust drivers) | Hardware drivers, scheduler, DRM/KMS, filesystems. Rewriting impossible/wasteful. |
| `musl`, `busybox`, `openrc`, `apk-tools` | C | Core Alpine Linux ABI, init, and signed package ecosystem. |
| `eudev` / `dbus` / `seatd` | C | Device events, system bus, Wayland seat access without systemd. |
| `mesa` (DRM/Vulkan/GLES drivers) | C/C++ | Hardware GPU drivers (`virtio-gpu`, `V3D`, etc.). |
| `pipewire`, `wireplumber` | C | Audio/video routing graph for Wayland desktop. |
| `NetworkManager`, `wpa_supplicant`, `bluez` | C | Mature Wi-Fi, Ethernet, VPN, and Bluetooth stacks. |
| `kwin` (`kwin_wayland`) + required `qt6-*` / `kf6-*` runtime libs | C++ / Qt6 | Approved Phase 2 Wayland compositor. No Plasma shell installed. |
| `gtk4`, `glib`, `cairo`, `pango` | C | System UI toolkit shared by all SubsonicOS Rust apps + Lunar Browser. |
| `webkitgtk-6.0` | C++ / C | Browser rendering engine required by Lunar Browser. |
| `linux-firmware` (trimmed) | Binary blobs | Vendor GPU/Wi-Fi/BT firmware required by physical hardware. |

## 3. Explicitly Excluded Bloat
- **No AI features / LLMs / background inference daemons.**
- **No KDE Plasma shell** (`plasma-desktop`, `plasma-workspace`, `krunner`, `discover`, `baloo`, `dolphin`, `konsole`, `kate`, `kscreenlocker` bloat where minimal alternative suffices).
- **No Electron, Chromium, Node.js, or Python in the base OS image.**
- **No `systemd` or `snapd`/`flatpak` in the base OS image.**
- **No `x86_64` packages or build targets.**

## 4. Base Alpine AArch64 Package Groups (Draft for Phase 3)
1. **Boot & Core:** `alpine-base`, `openrc`, `apk-tools`, `mkinitfs`, `eudev`, `dbus`, `seatd`, `tzdata`, `ca-certificates`, `sudo` (or `doas`).
2. **Networking & Audio:** `networkmanager`, `wpa_supplicant`, `pipewire`, `wireplumber`, `pipewire-pulse` (only if required), `bluez` (optional/on-demand).
3. **Graphics & Compositor:** `mesa-dri-gallium`, `mesa-egl`, `kwin` (minimal runtime deps, verify exact Alpine subpackage split in Phase 3), `greetd` (or minimal auto-login session launcher), `font-inter` / `font-noto` (minimal set).
4. **Toolkit & Browser Runtime:** `gtk4.0`, `gtk4-layer-shell`, `webkitgtk-6.0` (audit availability in Alpine AArch64 `edge`/`community` in Phase 3/7).
5. **SubsonicOS Packages:** `subsonic-shell`, `subsonic-spotlight`, `subsonic-finder`, `subsonic-terminal`, `subsonic-taskman`, `subsonic-settings`, `subsonic-onboarding`, `subsonic-update`, `lunar-browser`.
