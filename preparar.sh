#!/usr/bin/env bash
# Prepara el entorno: clona openpatterson al lado de este repo (o lo actualiza) y revisa los requisitos.
# Uso, desde la raíz del repo:   bash preparar.sh
set -euo pipefail

url="https://github.com/Tutuma-jar/openpatterson_rust"
raiz="$(cd "$(dirname "$0")" && pwd)"
destino="$(dirname "$raiz")/openpatterson_rust"

echo "== openpatterson =="
if [ -d "$destino/.git" ]; then
    remoto="$(git -C "$destino" remote get-url origin)"
    case "$remoto" in
        *Tutuma-jar/openpatterson_rust*) ;;
        *) echo "  $destino existe pero no es openpatterson ($remoto). No lo toco."; exit 1 ;;
    esac
    echo "  Ya existe en $destino. Actualizando..."
    git -C "$destino" pull --ff-only
elif [ -e "$destino" ]; then
    echo "  $destino existe pero no es un repositorio git. Muévelo o bórralo y vuelve a ejecutar."
    exit 1
else
    echo "  Clonando en $destino (si te pide iniciar sesión en GitHub, acepta)..."
    git clone "$url" "$destino"
fi
echo "  Listo. Es solo para LEER: no lo modifiques."

echo
echo "== Rust =="
if command -v cargo >/dev/null 2>&1; then
    echo "  $(rustc --version)  (hace falta 1.85 o superior)"
else
    echo "  No está instalado. Instálalo desde https://rustup.rs"
fi

echo
echo "== Disco del juego =="
cue="$(find "$raiz/juego" -maxdepth 1 -name '*.cue' 2>/dev/null | head -n 1)"
if [ -n "$cue" ]; then
    echo "  Encontrado: $(basename "$cue")"
    echo "  Para esta terminal:"
    echo "    export OPENPATTERSON_DISC=\"$cue\""
else
    echo "  No hay ningún .cue en juego/. Pon ahí tu copia (mira juego/LEEME.md)."
fi
