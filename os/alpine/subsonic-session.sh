#!/bin/sh
# SubsonicOS session entrypoint launched by OpenRC or greetd.
# Starts KWin (Wayland) without Plasma shell, then launches subsonic-shell when present.
set -eu

export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/1000}"
export XDG_SESSION_TYPE="wayland"
export XDG_CURRENT_DESKTOP="SubsonicOS"
export GDK_BACKEND="wayland"
export QT_QPA_PLATFORM="wayland"
export KWIN_CONFIG_DIR="/etc/xdg"

mkdir -p "$XDG_RUNTIME_DIR"
chmod 0700 "$XDG_RUNTIME_DIR"

# Fallback to kwin_wayland with a simple Wayland exit-with-session command.
if [ -x /usr/local/bin/subsonic-shell ]; then
    exec kwin_wayland --no-lockscreen --exit-with-session /usr/local/bin/subsonic-shell
else
    # Phase 3 foundation boot: compositor starts cleanly even before Phase 4 shell is installed.
    exec kwin_wayland --no-lockscreen
fi
