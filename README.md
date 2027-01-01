# SubsonicOS

Ultra-lightweight, **ARM64 / AArch64-only** Linux operating system built on **Alpine Linux** (`musl`, `OpenRC`, `APK`) with **KWin (Wayland)** and a **Rust-native desktop shell** (`gtk4-rs`).

No x86_64 targets. No AI features. No full KDE Plasma shell. No bloat.

## Core Stack
- **Base OS:** Alpine Linux AArch64 (`musl` libc, `OpenRC`, `apk-tools`)
- **Kernel:** Linux `7.3` LTS (default) · Linux `7.4` (optional experimental)
- **Compositor:** `kwin_wayland` (C++/Qt6) — window management only
- **Desktop Shell (Rust):** Top bar, floating Liquid Glass dock, Start Menu, Spotlight (`Super+Space`), Theme customization
- **Default Apps:**
  1. **Subsonic Finder** (Rust + GTK4)
  2. **Subsonic Terminal** (Rust + GTK4 + PTY)
  3. **Subsonic Task Manager** (Rust + GTK4)
  4. **Subsonic Settings** (Rust + GTK4, real system config + theme controls)
  5. **Lunar Browser** (Rust + GTK4 + WebKitGTK 6.0, integrated via pinned upstream APK)

## Documentation
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Phase 2 system architecture, boot sequence, KWin integration, hardware matrix, resource budgets, and MVP plan.
- [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) — Upstream vs Rust language audit and Alpine AArch64 package inventory.

## Status
**Phase 2 Complete (Architecture & Dependency Audit).** Implementation begins in Phase 3 (Foundation & bootable QEMU `virt` AArch64 MVP).
