# Prepara el entorno: clona openpatterson al lado de este repo (o lo actualiza) y revisa los requisitos.
# Uso, desde la raiz del repo:   powershell -ExecutionPolicy Bypass -File .\preparar.ps1

$ErrorActionPreference = "Stop"
$url = "https://github.com/Tutuma-jar/openpatterson_rust"
$raiz = $PSScriptRoot
$destino = Join-Path (Split-Path $raiz -Parent) "openpatterson_rust"

Write-Host "== openpatterson =="
if (Test-Path (Join-Path $destino ".git")) {
    $remoto = (git -C $destino remote get-url origin).Trim()
    if ($remoto -notlike "*Tutuma-jar/openpatterson_rust*") {
        Write-Host "  $destino existe pero no es openpatterson ($remoto). No lo toco."
        exit 1
    }
    Write-Host "  Ya existe en $destino. Actualizando..."
    git -C $destino pull --ff-only
} elseif (Test-Path $destino) {
    Write-Host "  $destino existe pero no es un repositorio git. Muevelo o borralo y vuelve a ejecutar."
    exit 1
} else {
    Write-Host "  Clonando en $destino (si te pide iniciar sesion en GitHub, acepta)..."
    git clone $url $destino
}
Write-Host "  Listo. Es solo para LEER: no lo modifiques."

Write-Host ""
Write-Host "== Rust =="
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    Write-Host "  $(rustc --version)  (hace falta 1.85 o superior)"
} else {
    Write-Host "  No esta instalado. Instalalo desde https://rustup.rs"
}

Write-Host ""
Write-Host "== Disco del juego =="
$cue = Get-ChildItem (Join-Path $raiz "juego") -Filter *.cue -ErrorAction SilentlyContinue | Select-Object -First 1
if ($cue) {
    Write-Host "  Encontrado: $($cue.Name)"
    Write-Host "  Para esta sesion de PowerShell:"
    Write-Host "    `$env:OPENPATTERSON_DISC = `"$($cue.FullName)`""
} else {
    Write-Host "  No hay ningun .cue en juego/. Pon ahí tu copia (mira juego/LEEME.md)."
}
