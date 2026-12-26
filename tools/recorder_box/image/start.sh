#!/bin/sh
# Virtual 1920x1080 screen, a window manager, a password-protected browser view of it
# (noVNC on 6080; password in home/.vncpass on the box), then Steam, restarted whenever it exits
# (Steam re-launches itself after updating).
R=$(stat -c %g /dev/dri/renderD128 2>/dev/null) && [ -n "$R" ] && groupmod -o -g "$R" render2
V=$(stat -c %g /dev/dri/card0 2>/dev/null) && [ -n "$V" ] && groupmod -o -g "$V" video
chown steam:steam /home/steam /games
# Locks left by the previous run (the container keeps /tmp across restarts).
rm -f /tmp/.X1-lock /tmp/.X11-unix/X1
rm -f /home/steam/.steam/debian-installation/config/htmlcache/Singleton*
[ -s /home/steam/.vncpass ] || su steam -c 'head -c 9 /dev/urandom | base64 | tr -d "/+=" | cut -c1-8 > ~/.vncpass'
su steam -c 'x11vnc -storepasswd "$(cat ~/.vncpass)" ~/.vncpasswd >/dev/null 2>&1'
su steam -c 'Xvfb :1 -screen 0 1920x1080x24 -nolisten tcp &'
sleep 2
su steam -c 'openbox &'
su steam -c 'x11vnc -display :1 -forever -shared -rfbauth ~/.vncpasswd -quiet -localhost &'
websockify --web /usr/share/novnc 6080 localhost:5900 &
# Steam's browser asks for the system bus (and hangs on some setups without it).
mkdir -p /run/dbus && rm -f /run/dbus/pid && dbus-daemon --system --fork
exec su steam -c 'cd ~ && eval "$(dbus-launch --sh-syntax)" && export DBUS_SESSION_BUS_ADDRESS &&
  while true; do LIBGL_ALWAYS_SOFTWARE=1 /usr/games/steam -no-cef-sandbox >> ~/steam.log 2>&1; sleep 3; done'
