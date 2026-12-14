//! Union Find sobre los datos del juego. Se salta si no hay `OPENPATTERSON_DISC`.

#[test]
fn con_el_nivel_1_1() {
    let Ok(ruta) = std::env::var("OPENPATTERSON_DISC") else {
        eprintln!("sin OPENPATTERSON_DISC: se salta");
        return;
    };
    let mut disco = disc::open_path(std::path::Path::new(&ruta)).unwrap();
    let nivel = game::nivel::cargar(&mut disco, "1_1").unwrap();
    let esc = game::escenario::escenario(&nivel);
    assert!(!esc.zonas.is_empty());

    for (z, zona) in esc.zonas.iter().enumerate() {
        // Solo suelo: la y de la normal es negativa (el eje Y apunta hacia abajo).
        let suelo: Vec<[u16; 3]> = zona
            .tris
            .iter()
            .filter(|t| zona.normales[t.normal as usize][1] < 0)
            .map(|t| t.v)
            .collect();

        let r = union_find::islas_con_uniones(&suelo);
        let mut tamanos = r.tamanos();
        tamanos.sort_unstable_by(|a, b| b.cmp(a));
        eprintln!(
            "zona {z}: {} triángulos, {} islas, mayores {:?}",
            suelo.len(),
            r.num_islas,
            &tamanos[..tamanos.len().min(5)]
        );

        assert_eq!(tamanos.iter().sum::<usize>(), suelo.len());
        assert_eq!(r.isla.len(), suelo.len());
        assert_eq!(r.uniones.len(), suelo.len() - r.num_islas);

        if z == 0 {
            // Dato de TAREAS.md: 689 triángulos de suelo, la isla mayor tiene 655.
            assert_eq!(suelo.len(), 689);
            assert_eq!(tamanos[0], 655);
        }
    }
}
