//! Saca del disco los triángulos de suelo de un nivel y los guarda en `salida/<nivel>.json`.
//!
//! Uso (desde `union-find/`):
//!
//! ```text
//! cargo run --release --bin exportar -- 1_1      # un nivel (por defecto, 1_1)
//! cargo run --release --bin exportar -- --todos  # los 24 niveles de la campaña
//! ```
//!
//! Formato del JSON:
//!
//! ```json
//! { "nivel": "1_1",
//!   "zonas": [ { "rect": [x0, z0, x1, z1],
//!                "vertices": [[x, y, z], ...],
//!                "tris": [[a, b, c], ...] } ] }
//! ```
//!
//! - `vertices` son **todos** los vértices de la zona, tal cual vienen del juego, para que los
//!   índices de `tris` sean los originales.
//! - `tris` solo tiene los triángulos de **suelo** (la `y` de su normal es negativa: en este juego
//!   el eje Y apunta hacia abajo).
//! - Vista desde arriba: usa `x` y `z`; la `y` es la altura.

use std::io::{Read, Seek};
use std::path::Path;

use serde::Serialize;

#[derive(Serialize)]
struct NivelJson {
    nivel: String,
    zonas: Vec<ZonaJson>,
}

#[derive(Serialize)]
struct ZonaJson {
    rect: [i16; 4],
    vertices: Vec<[i16; 3]>,
    tris: Vec<[u16; 3]>,
}

/// Un triángulo es suelo si su normal mira hacia arriba: `y < 0`.
fn es_suelo(zona: &sim::escenario::Zona, tri: &sim::escenario::Tri) -> bool {
    zona.normales
        .get(tri.normal as usize)
        .is_some_and(|n| n[1] < 0)
}

fn extraer<R: Read + Seek>(disco: &mut disc::Disc<R>, id: &str) -> Result<NivelJson, String> {
    let nivel = game::nivel::cargar(disco, id)?;
    let esc = game::escenario::escenario(&nivel);

    let zonas = esc
        .zonas
        .iter()
        .map(|zona| ZonaJson {
            rect: [zona.x0, zona.z0, zona.x1, zona.z1],
            vertices: zona.vertices.clone(),
            tris: zona
                .tris
                .iter()
                .filter(|t| es_suelo(zona, t))
                .map(|t| t.v)
                .collect(),
        })
        .collect();

    Ok(NivelJson {
        nivel: id.to_string(),
        zonas,
    })
}

fn exportar<R: Read + Seek>(disco: &mut disc::Disc<R>, id: &str) -> Result<(), String> {
    let datos = extraer(disco, id)?;

    println!("Nivel {id}: {} zonas", datos.zonas.len());
    let mut total = 0;
    for (i, z) in datos.zonas.iter().enumerate() {
        println!("  zona {i:2}: {:5} triángulos de suelo", z.tris.len());
        total += z.tris.len();
    }
    println!("  total : {total:5} triángulos de suelo");

    std::fs::create_dir_all("salida").map_err(|e| format!("crear salida/: {e}"))?;
    let ruta = Path::new("salida").join(format!("{id}.json"));
    let json = serde_json::to_string(&datos).map_err(|e| format!("JSON: {e}"))?;
    std::fs::write(&ruta, json).map_err(|e| format!("escribir {}: {e}", ruta.display()))?;
    println!("  -> {}", ruta.display());
    Ok(())
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_else(|| "1_1".to_string());

    let Ok(ruta) = std::env::var("OPENPATTERSON_DISC") else {
        eprintln!("Define OPENPATTERSON_DISC con la ruta del .cue (mira juego/LEEME.md).");
        std::process::exit(1);
    };
    let mut disco = match disc::open_path(Path::new(&ruta)) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("No se pudo abrir el disco {ruta}: {e}");
            std::process::exit(1);
        }
    };

    let niveles = if arg == "--todos" {
        game::campana::niveles()
    } else {
        vec![arg]
    };

    let mut fallos = 0;
    for id in &niveles {
        if let Err(e) = exportar(&mut disco, id) {
            eprintln!("Nivel {id}: error: {e}");
            fallos += 1;
        }
    }
    if fallos > 0 {
        eprintln!("{fallos} de {} niveles fallaron", niveles.len());
        std::process::exit(1);
    }
}
