//! Test con el nivel real `1_1`. Se salta si no hay disco (`OPENPATTERSON_DISC`).

use geometria::{Triangulo, dentro, suelo_en};

#[test]
fn con_el_nivel_1_1() {
    let Ok(ruta) = std::env::var("OPENPATTERSON_DISC") else {
        eprintln!("sin OPENPATTERSON_DISC: se salta");
        return;
    };
    let mut disco = disc::open_path(std::path::Path::new(&ruta)).unwrap();
    let nivel = game::nivel::cargar(&mut disco, "1_1").unwrap();
    let esc = game::escenario::escenario(&nivel);

    let (mut probados, mut degenerados, mut redondeo, mut fallos) =
        (0usize, 0usize, 0usize, Vec::new());

    for (iz, zona) in esc.zonas.iter().enumerate() {
        // Solo los triángulos de suelo, convertidos a nuestros propios tipos.
        let suelo: Vec<Triangulo> = zona
            .tris
            .iter()
            .filter(|t| zona.normales[t.normal as usize][1] < 0)
            .map(|t| {
                let v = |k: usize| zona.vertices[t.v[k] as usize].map(i64::from);
                let n = zona.normales[t.normal as usize].map(i64::from);
                Triangulo { v: [v(0), v(1), v(2)], normal: n, d: i64::from(t.d) }
            })
            .collect();

        for (i, t) in suelo.iter().enumerate() {
            let [a, b, c] = t.xz();
            // Un triángulo de área cero visto desde arriba no contiene nada.
            if geometria::cruz(a, b, c) == 0 {
                degenerados += 1;
                continue;
            }
            // Baricentro EXACTO: se multiplica todo por 3 y el centro es simplemente a + b + c,
            // sin dividir (si se dividiera, el redondeo sacaría de su triángulo a los muy finos).
            let por3 = |p: [i64; 2]| [p[0] * 3, p[1] * 3];
            let exacto = [a[0] + b[0] + c[0], a[1] + b[1] + c[1]];
            probados += 1;
            if !dentro(exacto, por3(a), por3(b), por3(c)) {
                fallos.push((iz, i, exacto));
                continue;
            }
            // Con el baricentro redondeado a entero, el punto cae en el mundo real. Si aún está dentro
            // de este triángulo, `suelo_en` tiene que encontrar suelo ahí.
            let centro = [exacto[0].div_euclid(3), exacto[1].div_euclid(3)];
            if !dentro(centro, a, b, c) {
                redondeo += 1;
                continue;
            }
            // Y el suelo más alto en ese punto existe y es, como mucho, el de este triángulo.
            let (_, y) = suelo_en(centro, &suelo).expect("debe haber suelo bajo el centro");
            let y_propio = geometria::altura(centro, t);
            assert!(y <= y_propio, "suelo_en devolvió algo más bajo que el propio triángulo");

            // En triángulos casi planos (|n.y| grande) la altura del plano en cada vértice tiene que
            // ser la y de ese vértice, salvo el error de la normal de 16 bits.
            if t.normal[1].abs() > 28000 {
                for k in 0..3 {
                    let h = geometria::altura([t.v[k][0], t.v[k][2]], t);
                    assert!((h - t.v[k][1] as i32).abs() <= 4, "zona {iz} tri {i} vértice {k}: {h} vs {}", t.v[k][1]);
                }
            }
        }
    }

    eprintln!(
        "probados {probados}, degenerados {degenerados}, \
         baricentros que el redondeo a entero saca del triángulo {redondeo}, fallos {}",
        fallos.len()
    );
    assert!(probados > 1000, "debería haber miles de triángulos de suelo");
    assert!(
        fallos.is_empty(),
        "triángulos que no contienen a su baricentro (zona, índice, punto): {fallos:?}"
    );
}
