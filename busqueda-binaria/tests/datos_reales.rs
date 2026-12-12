//! Test con datos reales: necesita el disco (`OPENPATTERSON_DISC`) y la grabación en
//! `salida/piloto_1_1.opgrab`. Si falta alguno, se salta.

use busqueda_binaria::{leer_linea_traza, primera_divergencia, primera_divergencia_lineal};
use sim::grabacion::Grabacion;

#[test]
fn coincide_con_el_motor_en_piloto_1_1() {
    let Ok(ruta) = std::env::var("OPENPATTERSON_DISC") else {
        eprintln!("sin OPENPATTERSON_DISC: se salta");
        return;
    };
    let Ok(bytes) = std::fs::read("salida/piloto_1_1.opgrab") else {
        eprintln!("sin salida/piloto_1_1.opgrab: se salta");
        return;
    };
    let mut disco = disc::open_path(std::path::Path::new(&ruta)).unwrap();
    let original = Grabacion::from_bytes(&bytes).unwrap();

    let k = 2160;
    let mut alterada = original.clone();
    for c in &mut alterada.comandos[k..k + 15] {
        c[0].girar = if c[0].girar == 127 { -127 } else { 127 };
    }

    let ta = game::partida::reproducir(&mut disco, &original).unwrap();
    let tb = game::partida::reproducir(&mut disco, &alterada).unwrap();
    let huellas = |t: &sim::grabacion::Traza| -> Vec<u64> {
        t.lineas.iter().map(|l| leer_linea_traza(l).unwrap().0).collect()
    };
    let (ha, hb) = (huellas(&ta), huellas(&tb));

    let motor = ta.primera_diferencia(&tb);
    let (binaria, comprobaciones) = primera_divergencia(&ha, &hb);
    let (lineal, _) = primera_divergencia_lineal(&ha, &hb);

    // La línea 0 es el estado inicial: alterar comandos[k] cambia la línea k + 1.
    assert_eq!(motor, Some(k + 1));
    assert_eq!(binaria, motor);
    assert_eq!(lineal, motor);
    assert!(comprobaciones <= 14, "{comprobaciones} comprobaciones");
}
