//! Extra: nuestra altura contra la del motor sobre una rejilla de puntos (paso 64) del nivel `1_1`.
//! Se salta si no hay disco (`OPENPATTERSON_DISC`).

use geometria::{Triangulo, suelo_en};
use sim::fijo::{Fx, Vec3Fx};
use std::collections::BTreeSet;

#[test]
fn contra_el_motor_en_1_1() {
    let Ok(ruta) = std::env::var("OPENPATTERSON_DISC") else {
        eprintln!("sin OPENPATTERSON_DISC: se salta");
        return;
    };
    let mut disco = disc::open_path(std::path::Path::new(&ruta)).unwrap();
    let nivel = game::nivel::cargar(&mut disco, "1_1").unwrap();
    let esc = game::escenario::escenario(&nivel);

    // Todos los triángulos de suelo de todas las zonas, con nuestros tipos.
    let mut suelo: Vec<Triangulo> = Vec::new();
    for zona in &esc.zonas {
        for t in &zona.tris {
            let n = zona.normales[t.normal as usize];
            if n[1] < 0 {
                let v = |k: usize| zona.vertices[t.v[k] as usize].map(i64::from);
                suelo.push(Triangulo { v: [v(0), v(1), v(2)], normal: n.map(i64::from), d: i64::from(t.d) });
            }
        }
    }

    // La misma rejilla que escribe `referencia`: cada 64 unidades dentro del rectángulo de cada zona.
    let mut puntos = BTreeSet::new();
    for z in &esc.zonas {
        let mut x = i32::from(z.x0);
        while x <= i32::from(z.x1) {
            let mut zz = i32::from(z.z0);
            while zz <= i32::from(z.z1) {
                puntos.insert((x, zz));
                zz += 64;
            }
            x += 64;
        }
    }

    let (mut ambos_sin, mut coinciden, mut solo_nuestro, mut solo_motor, mut distinta) =
        (0usize, 0usize, Vec::new(), Vec::new(), Vec::new());
    for &(x, z) in &puntos {
        let motor = sim::suelo::suelo(&esc, Vec3Fx::new(Fx::ent(x), Fx::ent(-20000), Fx::ent(z)))
            .map(|s| s.altura);
        let nuestro = suelo_en([i64::from(x), i64::from(z)], &suelo).map(|(_, y)| y);
        match (nuestro, motor) {
            (None, None) => ambos_sin += 1,
            (Some(a), Some(b)) if (a - b).abs() <= 1 => coinciden += 1,
            (Some(a), Some(b)) => distinta.push((x, z, a, b)),
            (Some(a), None) => solo_nuestro.push((x, z, a)),
            (None, Some(b)) => solo_motor.push((x, z, b)),
        }
    }

    let total = puntos.len();
    let acuerdo = ambos_sin + coinciden;
    let pct = 100.0 * acuerdo as f64 / total as f64;
    eprintln!(
        "{total} puntos: {acuerdo} coinciden ({pct:.2} %) = {ambos_sin} sin suelo en ambos + {coinciden} con la misma altura (±1)"
    );
    eprintln!("  altura distinta: {} {:?}", distinta.len(), &distinta[..distinta.len().min(8)]);
    eprintln!("  solo nuestro da suelo: {} {:?}", solo_nuestro.len(), &solo_nuestro[..solo_nuestro.len().min(8)]);
    eprintln!("  solo el motor da suelo: {} {:?}", solo_motor.len(), &solo_motor[..solo_motor.len().min(8)]);
    assert!(pct > 99.0, "solo coincide el {pct:.2} %");
}
