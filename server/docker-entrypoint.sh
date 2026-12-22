#!/bin/sh
# Startet als root nur so lange, bis /data dem Nutzer "node" gehört, dann läuft der Server ohne root.
# Nötig, weil Hosts den Datenordner oft als root-eigenes Verzeichnis einbinden (z. B. /root/qubic-at-home/data:/data).
set -e
if [ "$(id -u)" = "0" ]; then
  mkdir -p /data
  if [ "$(stat -c %u /data)" != "1000" ]; then chown -R node:node /data; fi
  exec setpriv --reuid=node --regid=node --init-groups "$@"
fi
exec "$@"
