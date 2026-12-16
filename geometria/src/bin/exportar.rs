//! Exporta los triángulos de suelo de un nivel a `salida/nivel_<id>.json`.
//!
//! Uso (desde `geometria/`): `cargo run --release --bin exportar -- 1_1`

use serde_json::json;
use std::path::Path;

fn main() {
    let id = std::env::args().nth(1).unwrap_or_else(|| "1_1".to_string());

    let ruta = std::env::var("OPENPATTERSON_DISC").expect("define OPENPATTERSON_DISC");
    let mut disco = disc::open_path(Path::new(&ruta)).expect("disco");

    let nivel = game::nivel::cargar(&mut disco, &id).expect("nivel");
    let esc = game::escenario::escenario(&nivel);

    let mut zonas_json = Vec::new();
    println!("Nivel {id}: {} zonas", esc.zonas.len());

    for (i, zona) in esc.zonas.iter().enumerate() {
        // Un triángulo es suelo si su normal mira hacia arriba (y < 0, porque Y apunta hacia abajo).
        let suelo: Vec<_> = zona
            .tris
            .iter()
            .filter(|t| {
                zona.normales
                    .get(t.normal as usize)
                    .is_some_and(|n| n[1] < 0)
            })
            .map(|t| {
                json!({
                    "v": t.v,
                    "normal": zona.normales[t.normal as usize],
                    "d": t.d,
                })
            })
            .collect();

        println!(
            "  zona {i}: {} vértices, {} triángulos en total, {} de suelo",
            zona.vertices.len(),
            zona.tris.len(),
            suelo.len()
        );

        zonas_json.push(json!({
            "x0": zona.x0, "z0": zona.z0, "x1": zona.x1, "z1": zona.z1,
            "vertices": zona.vertices,
            "suelo": suelo,
        }));
    }

    std::fs::create_dir_all("salida").expect("crear salida/");
    let destino = format!("salida/nivel_{id}.json");
    let texto = serde_json::to_string(&json!({ "nivel": id, "zonas": zonas_json })).unwrap();
    std::fs::write(&destino, texto).expect("escribir el JSON");
    println!("Escrito {destino}");
}
