//! Extra: guarda lo que dice el motor (openpatterson) sobre una rejilla de puntos del nivel.
//!
//! Uso (desde `geometria/`): `cargo run --release --bin referencia -- 1_1 [paso]`
//!
//! Para cada zona recorre su rectángulo cada `paso` unidades (64 por defecto) y pregunta al motor
//! por el suelo bajo `(x, z)`, con un punto muy arriba (`y = -20000`) para que encuentre el más alto.
//! Escribe `salida/referencia_<id>.json` con `[x, z, altura]` y `null` cuando no hay suelo.
//! Las zonas se solapan: cada `(x, z)` se guarda una sola vez.

use serde_json::json;
use sim::fijo::{Fx, Vec3Fx};
use std::collections::BTreeSet;
use std::path::Path;

fn main() {
    let id = std::env::args().nth(1).unwrap_or_else(|| "1_1".to_string());
    let paso: i32 = std::env::args()
        .nth(2)
        .map(|s| s.parse().expect("el paso es un entero"))
        .unwrap_or(64);

    let ruta = std::env::var("OPENPATTERSON_DISC").expect("define OPENPATTERSON_DISC");
    let mut disco = disc::open_path(Path::new(&ruta)).expect("disco");
    let nivel = game::nivel::cargar(&mut disco, &id).expect("nivel");
    let esc = game::escenario::escenario(&nivel);

    // Puntos únicos (x, z) de las rejillas de todas las zonas.
    let mut puntos = BTreeSet::new();
    for z in &esc.zonas {
        let (x0, x1) = (i32::from(z.x0), i32::from(z.x1));
        let (z0, z1) = (i32::from(z.z0), i32::from(z.z1));
        let mut x = x0;
        while x <= x1 {
            let mut zz = z0;
            while zz <= z1 {
                puntos.insert((x, zz));
                zz += paso;
            }
            x += paso;
        }
    }

    let mut filas = Vec::with_capacity(puntos.len());
    let mut con_suelo = 0usize;
    for &(x, z) in &puntos {
        let pos = Vec3Fx::new(Fx::ent(x), Fx::ent(-20000), Fx::ent(z));
        match sim::suelo::suelo(&esc, pos) {
            Some(s) => {
                con_suelo += 1;
                filas.push(json!([x, z, s.altura]));
            }
            None => filas.push(json!([x, z, null])),
        }
    }

    println!(
        "Nivel {id}: {} zonas, {} puntos (paso {paso}), {con_suelo} con suelo",
        esc.zonas.len(),
        puntos.len()
    );
    std::fs::create_dir_all("salida").expect("crear salida/");
    let destino = format!("salida/referencia_{id}.json");
    let texto = serde_json::to_string(&json!({ "nivel": id, "paso": paso, "puntos": filas })).unwrap();
    std::fs::write(&destino, texto).expect("escribir el JSON");
    println!("Escrito {destino}");
}
