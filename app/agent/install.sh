#!/bin/sh
# Qubic@home – Installation des Dienstes auf einem Linux-Server (Ubuntu, Debian; systemd).
# Wird von der App per SSH als root aufgerufen, nachdem sie das Programm `qubic-at-home-agent` in denselben Ordner
# hochgeladen hat. Kann auch von Hand laufen:
#   sudo sh install.sh <port> <schlüssel-der-app> <name-des-pcs> <none|all|ip:ADRESSE>
# Ausgaben für die App beginnen mit AH_ (AH_STEP, AH_ERROR, AH_FIREWALL, AH_FINGERPRINT).
set -eu

PORT="$1"
OWNER_KEY="$2"
OWNER_NAME="$3"
FIREWALL="$4"

SRC="$(cd "$(dirname "$0")" && pwd)"
BIN_DIR=/opt/qubic-at-home
DATA=/var/lib/qubic-at-home
SVC_USER=qubic-at-home

fail() { echo "AH_ERROR=$1"; exit 1; }

[ "$(id -u)" = 0 ] || fail root
command -v systemctl >/dev/null 2>&1 || fail no_systemd
[ -f "$SRC/qubic-at-home-agent" ] || fail no_binary
case "$PORT" in ''|*[!0-9]*) fail bad_port ;; esac

echo "AH_STEP=user"
if ! id "$SVC_USER" >/dev/null 2>&1; then
  useradd --system --home-dir "$DATA" --no-create-home --shell /usr/sbin/nologin "$SVC_USER"
fi
install -d -m 0755 "$BIN_DIR"
install -d -m 0700 -o "$SVC_USER" -g "$SVC_USER" "$DATA"

echo "AH_STEP=files"
systemctl stop qubic-at-home >/dev/null 2>&1 || true
install -m 0755 "$SRC/qubic-at-home-agent" "$BIN_DIR/qubic-at-home-agent"

# Konsole: `qubic-at-home status`, `qubic-at-home stop` usw. – läuft immer als Benutzer des Dienstes
cat > /usr/local/bin/qubic-at-home <<'EOF'
#!/bin/sh
if [ "$(id -u)" = 0 ]; then
  exec runuser -u qubic-at-home -- env AH_DATA_DIR=/var/lib/qubic-at-home /opt/qubic-at-home/qubic-at-home-agent "$@"
fi
exec sudo -u qubic-at-home env AH_DATA_DIR=/var/lib/qubic-at-home /opt/qubic-at-home/qubic-at-home-agent "$@"
EOF
chmod 0755 /usr/local/bin/qubic-at-home

cat > /etc/systemd/system/qubic-at-home.service <<EOF
[Unit]
Description=Qubic@home (rechnet fuer Aigarth im Qubic-Netzwerk)
After=network-online.target
Wants=network-online.target

[Service]
User=$SVC_USER
Group=$SVC_USER
Environment=AH_DATA_DIR=$DATA
WorkingDirectory=$DATA
ExecStart=$BIN_DIR/qubic-at-home-agent run
Restart=always
RestartSec=10
# Abschottung. Bewusst ohne MemoryDenyWriteExecute und SystemCallFilter: der qli-Client ist ein .NET-Programm mit JIT.
NoNewPrivileges=true
ProtectSystem=strict
ReadWritePaths=$DATA
ProtectHome=true
PrivateTmp=true
PrivateDevices=true
ProtectKernelTunables=true
ProtectKernelModules=true
ProtectKernelLogs=true
ProtectControlGroups=true
RestrictSUIDSGID=true
LockPersonality=true
RestrictRealtime=true

[Install]
WantedBy=multi-user.target
EOF

echo "AH_STEP=pair"
AGENT="runuser -u $SVC_USER -- env AH_DATA_DIR=$DATA $BIN_DIR/qubic-at-home-agent"
$AGENT remote enable --port "$PORT" >/dev/null
$AGENT pair-owner "$OWNER_KEY" "$OWNER_NAME" >/dev/null
FP="$($AGENT fingerprint)"

echo "AH_STEP=firewall"
if command -v ufw >/dev/null 2>&1 && ufw status 2>/dev/null | grep -q "Status: active"; then
  case "$FIREWALL" in
    all) ufw allow "$PORT/tcp" comment qubic-at-home >/dev/null && echo "AH_FIREWALL=opened" ;;
    ip:*) ufw allow from "${FIREWALL#ip:}" to any port "$PORT" proto tcp comment qubic-at-home >/dev/null && echo "AH_FIREWALL=opened_ip" ;;
    *) echo "AH_FIREWALL=closed" ;;
  esac
else
  echo "AH_FIREWALL=none"
fi

echo "AH_STEP=start"
systemctl daemon-reload
systemctl enable qubic-at-home >/dev/null 2>&1
systemctl restart qubic-at-home
sleep 3
if ! systemctl is-active --quiet qubic-at-home; then
  journalctl -u qubic-at-home -n 20 --no-pager 2>/dev/null || true
  fail service_failed
fi

echo "AH_FINGERPRINT=$FP"
