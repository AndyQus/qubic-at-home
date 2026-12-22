FROM node:22-slim
ENV NODE_ENV=production
WORKDIR /app
COPY package.json ./
COPY src ./src
COPY public ./public
COPY scripts ./scripts
# Signierte Projektliste, Miner-Verzeichnis und der öffentliche Schlüssel dazu.
# Das veröffentlichte Image braucht damit keine Umgebungsvariablen. Lokal überdeckt der Ordner ./config sie.
COPY config /config
COPY docker-entrypoint.sh /usr/local/bin/docker-entrypoint.sh
# Ein Windows-Checkout kann CRLF-Zeilenenden liefern, an denen /bin/sh scheitert.
RUN sed -i 's/\r$//' /usr/local/bin/docker-entrypoint.sh && chmod +x /usr/local/bin/docker-entrypoint.sh \
    && mkdir -p /data && chown node:node /data
VOLUME ["/data"]
# Startet als root, übernimmt /data und läuft dann als Nutzer "node" (siehe docker-entrypoint.sh).
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s CMD node -e "fetch('http://localhost:8080/health').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"
ENTRYPOINT ["docker-entrypoint.sh"]
CMD ["node", "--no-warnings", "src/index.js"]
