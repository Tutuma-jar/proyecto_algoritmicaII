# juego/

Pon aquí tu copia del disco de *Medal of Honor (USA)* para PlayStation:

```
juego/
├── Medal of Honor (USA).cue
└── Medal of Honor (USA).bin
```

**Nada de esta carpeta se sube al repositorio**, salvo este archivo. Ya está en el `.gitignore`.

## Cómo le dicen sus programas dónde está el disco

Usen la variable de entorno `OPENPATTERSON_DISC` con la **ruta absoluta** al `.cue`.

PowerShell:

```powershell
$env:OPENPATTERSON_DISC = "C:\ruta\a\proyecto_algoritmicaII\juego\Medal of Honor (USA).cue"
```

bash:

```bash
export OPENPATTERSON_DISC="/ruta/a/proyecto_algoritmicaII/juego/Medal of Honor (USA).cue"
```

En Rust:

```rust
let ruta = std::env::var("OPENPATTERSON_DISC").expect("define OPENPATTERSON_DISC");
let mut disco = disc::open_path(std::path::Path::new(&ruta)).expect("no se pudo abrir el disco");
```

`disc::open_path` acepta `.cue`, `.bin` o `.iso`.
