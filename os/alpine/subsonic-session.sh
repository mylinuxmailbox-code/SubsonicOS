#!/bin/sh
# SubsonicOS session entrypoint launched by OpenRC or greetd.
# Runs KWin (Wayland) without Plasma shell, runs first-boot onboarding once, then subsonic-shell.
set -eu

export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/1000}"
export XDG_SESSION_TYPE="wayland"
export XDG_CURRENT_DESKTOP="SubsonicOS"
export GDK_BACKEND="wayland"
export QT_QPA_PLATFORM="wayland"
export KWIN_CONFIG_DIR="/etc/xdg"

mkdir -p "$XDG_RUNTIME_DIR"
chmod 0700 "$XDG_RUNTIME_DIR"

if [ ! -f /etc/subsonic/firstboot.done ] && [ -x /usr/local/bin/subsonic-onboarding ]; then
    exec kwin_wayland --no-lockscreen --exit-with-session /bin/sh -c "/usr/local/bin/subsonic-onboarding && exec /usr/local/bin/subsonic-shell"
elif [ -x /usr/local/bin/subsonic-shell ]; then
    exec kwin_wayland --no-lockscreen --exit-with-session /usr/local/bin/subsonic-shell
else
    exec kwin_wayland --no-lockscreen
fi
