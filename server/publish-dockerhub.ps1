# Baut das Server-Image für Docker Hub (andyqus/qubic-at-home) und lädt es auf Wunsch hoch.
# Nur der Server kommt auf Docker Hub; er läuft unter https://qubic-at-home.qubic.tools.
#
# Aufruf im Ordner server:
#   .\publish-dockerhub.ps1           nur bauen und lokal prüfen (startet einen Testcontainer, fragt /health ab)
#   .\publish-dockerhub.ps1 -Push     zusätzlich hochladen (vorher einmal: docker login)
#
# Vorher, wenn sich Projekte oder die Miner-Version geändert haben:   npm run setup -- --ohne-docker
# Die signierte Projektliste aus config/ steckt im Image, nach jeder Änderung daran also neu veröffentlichen.
param(
  [string]$Image = 'andyqus/qubic-at-home',
  [switch]$Push
)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

foreach ($f in 'config/projects.json', 'config/miner.json', 'config/signing-pubkey.txt') {
  if (-not (Test-Path $f)) { throw "$f fehlt. Zuerst ""npm run setup -- --ohne-docker"" ausführen." }
}
$version = (Get-Content package.json -Raw | ConvertFrom-Json).version

# Docker schreibt Statusmeldungen nach stderr; ab hier zählt nur der Rückgabewert.
$ErrorActionPreference = 'Continue'

Write-Host "Baue ${Image}:$version (linux/amd64) ..."
docker build --platform linux/amd64 -t "${Image}:$version" -t "${Image}:latest" .
if ($LASTEXITCODE -ne 0) { throw 'Build fehlgeschlagen.' }

# Prüfung wie auf dem Zielserver: keine Umgebungsvariablen, Datenordner gehört root.
$name = 'qubic-at-home-publish-check'
docker rm -f $name 2>$null | Out-Null
docker run -d --name $name -p 127.0.0.1:18080:8080 -e POLLERS=off "${Image}:latest" | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Testcontainer startet nicht.' }
try {
  $ok = $false
  for ($i = 0; $i -lt 15; $i++) {
    Start-Sleep -Seconds 2
    try {
      $h = Invoke-RestMethod -Uri 'http://127.0.0.1:18080/health' -TimeoutSec 5
      $p = Invoke-RestMethod -Uri 'http://127.0.0.1:18080/v1/projects' -TimeoutSec 5
      if ($h.ok) { $ok = $true; break }
    } catch { }
  }
  if (-not $ok) { docker logs --tail 30 $name; throw 'Das Image antwortet nicht auf /health.' }
  if ($p.unavailable) { throw "Projektliste nicht geladen: $($p.unavailable)" }
  Write-Host "Prüfung bestanden (/health ok, $(@($p.projects).Count) Projekte geladen)."
} finally {
  docker rm -f $name 2>$null | Out-Null
}

if (-not $Push) {
  Write-Host 'Nicht hochgeladen. Hochladen mit: .\publish-dockerhub.ps1 -Push'
  exit 0
}
docker push "${Image}:$version"
if ($LASTEXITCODE -ne 0) { throw 'Hochladen fehlgeschlagen (docker login?).' }
docker push "${Image}:latest"
if ($LASTEXITCODE -ne 0) { throw 'Hochladen fehlgeschlagen.' }
Write-Host "Veröffentlicht: ${Image}:$version und ${Image}:latest"
