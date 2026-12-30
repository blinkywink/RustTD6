#!/bin/sh
# Installs or updates the bot as a service that starts by itself after a reboot.
# Run it on the mini PC from the bot's folder:  sudo sh install/linux.sh
# It only touches: /opt/rusttd6-bot, /var/lib/rusttd6-bot, the user rusttd6bot, the service rusttd6-bot,
# and /usr/local/bin/rusttd6-bot.
set -eu

APP=/opt/rusttd6-bot
DATA=/var/lib/rusttd6-bot
USER_NAME=rusttd6bot
UNIT=/etc/systemd/system/rusttd6-bot.service
CMD=/usr/local/bin/rusttd6-bot

[ "$(id -u)" = 0 ] || { echo "Run this with sudo." >&2; exit 1; }
command -v systemctl >/dev/null || { echo "This needs systemd. See CLAUDE.md for other systems." >&2; exit 1; }
SRC=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
[ -f "$SRC/bot.py" ] || { echo "I can't find bot.py next to the install folder." >&2; exit 1; }

PY=
for try in python3 python3.13 python3.12 python3.11 python3.10; do
    if command -v "$try" >/dev/null && "$try" -c 'import sys, venv, ensurepip; sys.exit(sys.version_info < (3, 10))' 2>/dev/null; then
        PY=$try
        break
    fi
done
[ -n "$PY" ] || { echo "This needs Python 3.10 or newer with venv (on Debian or Ubuntu: apt install python3-venv)." >&2; exit 1; }

id "$USER_NAME" >/dev/null 2>&1 || useradd --system --home-dir "$DATA" --shell /usr/sbin/nologin "$USER_NAME"
install -d -m 700 -o "$USER_NAME" -g "$USER_NAME" "$DATA"

if [ "$SRC" != "$APP" ]; then
    mkdir -p "$APP"
    # Updating: config.json always stays. layout.json only stays if somebody edited it, which shows because it's no
    # longer the one that the last install put there (or, for the very first version, no longer the one it came with).
    FIRST_LAYOUT=ea7e59e04de54bb88a47b4ecc8ea7063b8a23ff1fcaedafdf6cf032c3a5d04cf
    [ -f "$APP/config.json" ] || cp "$SRC/config.json" "$APP/config.json"
    if [ ! -f "$APP/layout.json" ] || cmp -s "$SRC/layout.json" "$APP/layout.json"; then
        cp "$SRC/layout.json" "$APP/layout.json"
    elif cmp -s "$APP/layout.json" "$APP/.layout-as-installed.json" ||
        [ "$(sha256sum < "$APP/layout.json" | cut -d' ' -f1)" = "$FIRST_LAYOUT" ]; then
        cp "$APP/layout.json" "$APP/layout.json.old"
        cp "$SRC/layout.json" "$APP/layout.json"
        echo "Put in the new layout.json. The one from before is $APP/layout.json.old"
    else
        cp "$SRC/layout.json" "$APP/layout.json.new"
        echo "NOT IN USE YET: somebody edited layout.json, so I kept it. The new one is $APP/layout.json.new"
    fi
    cp "$SRC/layout.json" "$APP/.layout-as-installed.json"
    cp -R "$SRC/features" "$SRC/install" "$SRC/tests" "$APP/"
    cp "$SRC"/*.py "$SRC"/*.txt "$SRC"/*.md "$APP/"
fi
# The person who installs it can edit the code. The bot itself can only read it.
[ -z "${SUDO_USER:-}" ] || chown -R "$SUDO_USER" "$APP"

[ -x "$APP/venv/bin/python" ] || "$PY" -m venv "$APP/venv"
"$APP/venv/bin/python" -m pip install --quiet --disable-pip-version-check -r "$APP/requirements.txt"
chmod -R a+rX "$APP"

cat > "$UNIT" <<UNITEND
[Unit]
Description=RustTD6 Discord bot
Wants=network-online.target
After=network-online.target
StartLimitIntervalSec=0

[Service]
User=$USER_NAME
Environment=BOT_DATA=$DATA PYTHONUNBUFFERED=1 PYTHONDONTWRITEBYTECODE=1
WorkingDirectory=$APP
ExecStart=$APP/venv/bin/python $APP/bot.py
Restart=always
RestartSec=15
RestartPreventExitStatus=78
# Stay out of the way of whatever else runs here.
Nice=10
CPUWeight=20
MemoryMax=400M
# The bot can write to its own data folder and nowhere else.
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
ReadWritePaths=$DATA
UMask=0077

[Install]
WantedBy=multi-user.target
UNITEND

cat > "$CMD" <<CMDEND
#!/bin/sh
# rusttd6-bot set-token [-] | set-ai-key | invite | restart | status | logs
case "\${1:-}" in
    set-token|set-ai-key|invite)
        [ "\$(id -u)" = 0 ] || exec sudo "\$0" "\$@"
        cd $APP
        runuser -u $USER_NAME -- env BOT_DATA=$DATA PYTHONDONTWRITEBYTECODE=1 $APP/venv/bin/python $APP/bot.py "\$@" || exit
        [ "\$1" = invite ] || systemctl restart rusttd6-bot ;;
    restart) [ "\$(id -u)" = 0 ] || exec sudo "\$0" "\$@"; systemctl restart rusttd6-bot ;;
    status) systemctl status --no-pager rusttd6-bot ;;
    logs) journalctl -u rusttd6-bot -n 50 --no-pager ;;
    *) echo "Use: rusttd6-bot set-token | set-ai-key | invite | restart | status | logs"; exit 1 ;;
esac
CMDEND
chmod 755 "$CMD"

systemctl daemon-reload
systemctl enable --quiet rusttd6-bot
if [ -s "$DATA/token" ]; then
    systemctl restart rusttd6-bot
    echo "Installed and running."
else
    echo "Installed. Now put the token in, in your own terminal:  rusttd6-bot set-token"
fi
