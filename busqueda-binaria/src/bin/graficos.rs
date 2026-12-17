//! Exporta lo necesario para la demo de bugs gráficos: la geometría del nivel y la cámara del jugador
//! en cada fotograma de una partida grabada.
//!
//! Uso (desde `busqueda-binaria/`):
//!
//! ```text
//! cargo run --release --bin graficos -- salida/piloto_1_1.opgrab [--desde 0] [--cuantos N] [--salida salida/graficos.json]
//! ```
//!
//! La demo (`demo/graficos.html`) dibuja cada fotograma dos veces, con un dibujante correcto y con uno
//! con un bug, y compara las dos imágenes. Aquí solo se reproducen la partida y el nivel: el dibujo
//! es de la demo, una vista simplificada hecha con los triángulos de colisión del nivel.

use std::path::{Path, PathBuf};

use serde::Serialize;
use sim::grabacion::Grabacion;

struct Args {
    grabacion: PathBuf,
    desde: usize,
    cuantos: usize,
    salida: PathBuf,
}

fn leer_args() -> Result<Args, String> {
    let mut grabacion = None;
    let (mut desde, mut cuantos) = (0, usize::MAX);
    let mut salida = PathBuf::from("salida/graficos.json");
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut valor = |nombre: &str| it.next().ok_or(format!("falta el valor de {nombre}"));
        let numero = |s: String, nombre: &str| s.parse::<usize>().map_err(|_| format!("{nombre} no es un número"));
        match a.as_str() {
            "--desde" => desde = numero(valor("--desde")?, "--desde")?,
            "--cuantos" => cuantos = numero(valor("--cuantos")?, "--cuantos")?,
            "--salida" => salida = PathBuf::from(valor("--salida")?),
            _ if a.starts_with("--") => return Err(format!("opción desconocida: {a}")),
            _ => grabacion = Some(PathBuf::from(a)),
        }
    }
    Ok(Args { grabacion: grabacion.ok_or("falta la ruta de la grabación")?, desde, cuantos, salida })
}

#[derive(Serialize)]
struct Salida {
    grabacion: String,
    nivel: String,
    /// El fotograma de la traza del que sale `camaras[0]`.
    desde: usize,
    /// Por fotograma: x, y, z del ojo (unidades del mundo, +Y abajo), guiñada y cabeceo (4096 por vuelta).
    camaras: Vec<[i32; 5]>,
    /// Todos los triángulos de las zonas: x0 y0 z0 x1 y1 z1 x2 y2 z2 y la normal en 1.15 (nx ny nz).
    tris: Vec<[i16; 12]>,
    /// Dónde empieza cada zona en `tris`.
    zonas: Vec<usize>,
}

/// La altura del ojo de pie sobre los pies (`Camera_ResetOffsets`: eyeHeight −0xF0).
const OJO: i32 = -0xF0;

/// Cámara de una línea de la traza: `paso HUELLA | x y z guiñada cabeceo ...` (16.16 en hexadecimal).
fn camara(linea: &str) -> Result<[i32; 5], String> {
    let (_, der) = linea.split_once('|').ok_or(format!("línea sin '|': {linea}"))?;
    let c: Vec<&str> = der.split_whitespace().collect();
    let campo = |i: usize| -> Result<i32, String> {
        let s = c.get(i).ok_or(format!("línea corta: {linea}"))?;
        Ok((u32::from_str_radix(s, 16).map_err(|e| format!("{s}: {e}"))? as i32) >> 16)
    };
    Ok([campo(0)?, campo(1)? + OJO, campo(2)?, campo(3)? & 0xFFF, campo(4)?])
}

fn main() {
    if let Err(e) = ejecutar() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn ejecutar() -> Result<(), String> {
    let args = leer_args()?;
    let ruta = std::env::var("OPENPATTERSON_DISC")
        .map_err(|_| "define OPENPATTERSON_DISC con la ruta del .cue (mira juego/LEEME.md)")?;
    let mut disco = disc::open_path(Path::new(&ruta)).map_err(|e| format!("disco: {e:?}"))?;

    let bytes = std::fs::read(&args.grabacion).map_err(|e| format!("{}: {e}", args.grabacion.display()))?;
    let g = Grabacion::from_bytes(&bytes)?;
    println!("Reproduciendo {} (nivel {})...", args.grabacion.display(), g.arranque.nivel);
    let traza = game::partida::reproducir(&mut disco, &g)?;
    let lineas = traza.lineas.iter().skip(args.desde).take(args.cuantos);
    let camaras = lineas.map(|l| camara(l)).collect::<Result<Vec<_>, _>>()?;
    if camaras.is_empty() {
        return Err(format!("--desde {} se pasa de los {} fotogramas", args.desde, traza.lineas.len()));
    }

    let nivel = game::nivel::cargar(&mut disco, &g.arranque.nivel)?;
    let esc = game::escenario::escenario(&nivel);
    let (mut tris, mut zonas) = (Vec::new(), Vec::new());
    for z in &esc.zonas {
        zonas.push(tris.len());
        for t in &z.tris {
            let v = t.v.map(|i| z.vertices[i as usize]);
            let n = z.normales.get(t.normal as usize).copied().unwrap_or([0, -0x7FFF, 0]);
            tris.push([
                v[0][0], v[0][1], v[0][2], v[1][0], v[1][1], v[1][2], v[2][0], v[2][1], v[2][2], n[0], n[1], n[2],
            ]);
        }
    }

    let salida = Salida {
        grabacion: args.grabacion.display().to_string(),
        nivel: g.arranque.nivel.clone(),
        desde: args.desde,
        camaras,
        tris,
        zonas,
    };
    if let Some(dir) = args.salida.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let json = serde_json::to_string(&salida).map_err(|e| e.to_string())?;
    std::fs::write(&args.salida, json).map_err(|e| format!("{}: {e}", args.salida.display()))?;
    println!(
        "Escrito {} ({} fotogramas, {} triángulos)",
        args.salida.display(),
        salida.camaras.len(),
        salida.tris.len()
    );
    Ok(())
}
