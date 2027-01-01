# SubsonicOS — Phase 5.5 Native Alpine AArch64 GTK4 Integration Report

**Date:** 2027-01-01  
**Branch:** `phase-3.5-boot-verify`  
**Verified CI Run:** [53135033416](https://github.com/mylinuxmailbox-code/SubsonicOS/actions/runs/53135033416) (commit `b5d02a1`)  
**Job:** `alpine-gtk4-arm64` (`164539868233`, **`PASS` in `1m43s`**)

## Environment Verified
- Container: `alpine:edge` on native `ubuntu-24.04-arm` (`aarch64`, `musl`)
- Packages installed: `rust`, `cargo`, `pkgconfig`, `build-base`, `gtk4.0-dev`, `gtk4-layer-shell-dev`

## Test Results (`cargo test --workspace` on Alpine `musl` AArch64)
- **20 / 20 unit & integration tests PASSED** (including `pty::tests::real_pty_executes_interactive_shell_and_resizes` exercising real POSIX `openpty`, `fork`/`execvp`, `setsid`, `TIOCSCTTY`, `TIOCSWINSZ`).

## Stripped LTO Binary Sizes & Runtime Libraries (`--features gtk-ui`, Alpine AArch64 `musl`)
| Binary | Size | Direct Runtime Shared Libraries (`ldd`) |
| --- | --- | --- |
| `subsonic-shell` | **`388.6 KB`** | `libgtk4-layer-shell.so.0`, `libgtk-4.so.1`, `libgio-2.0.so.0`, `libglib-2.0.so.0`, `libc.musl-aarch64.so.1` |
| `subsonic-terminal` | **`324.6 KB`** | `libgtk-4.so.1`, `libgio-2.0.so.0`, `libglib-2.0.so.0`, `libc.musl-aarch64.so.1` |
| `subsonic-finder` | **`324.6 KB`** | `libgtk-4.so.1`, `libgio-2.0.so.0`, `libglib-2.0.so.0`, `libc.musl-aarch64.so.1` |
| `subsonic-taskman` | **`324.6 KB`** | `libgtk-4.so.1`, `libgio-2.0.so.0`, `libglib-2.0.so.0`, `libc.musl-aarch64.so.1` |
| `subsonic-settings` | **`324.6 KB`** | `libgtk-4.so.1`, `libgio-2.0.so.0`, `libglib-2.0.so.0`, `libc.musl-aarch64.so.1` |
| **Total (5 apps)** | **`1.68 MB`** | Shared system GTK4 + musl runtime |

## UI & Architecture Fixes Applied
- Removed nested glass-on-glass on `dock_win` in `crates/subsonic-shell/src/main.rs` (single Liquid Glass layer on `dock_box` only).
- Removed boxed fill/border on `.subsonic-pill` inside glass surfaces in `crates/subsonic-shell/src/lib.rs` (quiet hover tint only).
- Replaced subprocess-only terminal handler with genuine POSIX interactive `PtySession` (`openpty` + `TIOCSWINSZ`).

## Known Honest Limitations (Not Yet Verified)
1. **Live KWin Wayland GUI screenshots & protocol test:** `zwlr_layer_shell_v1` runtime behavior under `kwin_wayland` and live `RELOAD_THEME` IPC reload have **not** been visually captured yet.
2. **Per-app runtime RSS under KWin:** Not yet measured (only console idle RAM `~96 MB` on HVF `1.33s` boot is measured).
3. **`build-and-boot-arm64` CI permission fix:** Run `53135033416` failed at QEMU drive open (`Permission denied` because `sudo` owned the raw disk image); fixed via `sudo timeout 180 qemu-system-aarch64` + explicit `actions/cache/save@v4`.
