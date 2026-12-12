//! Genera dos partidas que se separan en un fotograma conocido y las exporta para la demo.
//!
//! Uso (desde `busqueda-binaria/`):
//!
//! ```text
//! cargo run --release --bin divergencia -- salida/piloto_1_1.opgrab --paso 2160 [--duracion 15] [--salida salida/divergencia.json]
//! ```
//!
//! Toma la grabación, hace una copia en la que el jugador 0 gira a tope durante `duracion` fotogramas
//! desde `paso`, reproduce las dos con openpatterson y escribe un JSON con las trayectorias, las huellas
//! de cada fotograma y el suelo del nivel.

use std::path::{Path, PathBuf};

use serde::Serialize;
use sim::grabacion::{Grabacion, Traza};

struct Args {
    grabacion: PathBuf,
    paso: usize,
    duracion: usize,
    salida: PathBuf,
}

fn leer_args() -> Result<Args, String> {
    let mut grabacion = None;
    let mut paso = None;
    let mut duracion = 15;
    let mut salida = PathBuf::from("salida/divergencia.json");
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut valor = |nombre: &str| it.next().ok_or(format!("falta el valor de {nombre}"));
        match a.as_str() {
            "--paso" => paso = Some(valor("--paso")?.parse().map_err(|_| "--paso no es un número")?),
            "--duracion" => {
                duracion = valor("--duracion")?.parse().map_err(|_| "--duracion no es un número")?
            }
            "--salida" => salida = PathBuf::from(valor("--salida")?),
            _ if a.starts_with("--") => return Err(format!("opción desconocida: {a}")),
            _ => grabacion = Some(PathBuf::from(a)),
        }
    }
    Ok(Args {
        grabacion: grabacion.ok_or("falta la ruta de la grabación")?,
        paso: paso.ok_or("falta --paso")?,
        duracion,
        salida,
    })
}

#[derive(Serialize)]
struct Partida {
    /// Posición (x, z) del jugador 0 en cada fotograma.
    posiciones: Vec<[i32; 2]>,
    /// Huella de cada fotograma, en hexadecimal (JavaScript no guarda enteros de 64 bits).
    huellas: Vec<String>,
}

fn partida(t: &Traza) -> Result<(Partida, Vec<u64>), String> {
    let mut posiciones = Vec::with_capacity(t.lineas.len());
    let mut huellas = Vec::with_capacity(t.lineas.len());
    for l in &t.lineas {
        let (h, p) = busqueda_binaria::leer_linea_traza(l)?;
        posiciones.push(p);
        huellas.push(h);
    }
    let hex = huellas.iter().map(|h| format!("{h:016X}")).collect();
    Ok((Partida { posiciones, huellas: hex }, huellas))
}

#[derive(Serialize)]
struct Busqueda {
    fotograma: Option<usize>,
    comprobaciones: usize,
}

#[derive(Serialize)]
struct Salida {
    grabacion: String,
    nivel: String,
    /// El primer fotograma alterado (`comandos[paso]`).
    paso: usize,
    duracion: usize,
    /// El valor de `girar` que se puso en esos fotogramas.
    girar: i8,
    /// Lo que dice la búsqueda lineal del motor (`Traza::primera_diferencia`).
    primera_diferencia_motor: Option<usize>,
    /// Lo que dice nuestra búsqueda binaria sobre las huellas encadenadas.
    binaria: Busqueda,
    lineal: Busqueda,
    original: Partida,
    alterada: Partida,
    /// Triángulos de suelo del nivel, vistos desde arriba: [x0, z0, x1, z1, x2, z2].
    suelo: Vec<[i16; 6]>,
}

/// Los triángulos de suelo de todas las zonas del nivel (normal con y < 0: el eje Y apunta abajo).
fn suelo<R: std::io::Read + std::io::Seek>(
    disco: &mut disc::Disc<R>,
    nivel: &str,
) -> Result<Vec<[i16; 6]>, String> {
    let nivel = game::nivel::cargar(disco, nivel)?;
    let esc = game::escenario::escenario(&nivel);
    let mut tris = Vec::new();
    for z in &esc.zonas {
        for t in &z.tris {
            if z.normales.get(t.normal as usize).is_some_and(|n| n[1] < 0) {
                let v = t.v.map(|i| z.vertices[i as usize]);
                tris.push([v[0][0], v[0][2], v[1][0], v[1][2], v[2][0], v[2][2]]);
            }
        }
    }
    Ok(tris)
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

    // 1. Cargar la grabación.
    let bytes = std::fs::read(&args.grabacion)
        .map_err(|e| format!("{}: {e}", args.grabacion.display()))?;
    let original = Grabacion::from_bytes(&bytes)?;
    let total = original.comandos.len();
    let (k, dur) = (args.paso, args.duracion.max(1));
    if k + dur > total {
        return Err(format!("--paso {k} + --duracion {dur} se pasa de los {total} fotogramas"));
    }

    // 2. Copiarla y alterar la entrada del jugador 0 desde el fotograma k. Si ya giraba a tope a la
    //    derecha, poner 127 no cambiaría nada: entonces gira a tope a la izquierda.
    let ya_a_tope = original.comandos[k..k + dur].iter().all(|c| c[0].girar == 127);
    let girar: i8 = if ya_a_tope { -127 } else { 127 };
    let mut alterada = original.clone();
    for c in &mut alterada.comandos[k..k + dur] {
        c[0].girar = girar;
    }

    // 3. Reproducir las dos.
    println!("Reproduciendo {} ({total} fotogramas, nivel {})...", args.grabacion.display(), original.arranque.nivel);
    let ta = game::partida::reproducir(&mut disco, &original)?;
    let tb = game::partida::reproducir(&mut disco, &alterada)?;
    let (pa, ha) = partida(&ta)?;
    let (pb, hb) = partida(&tb)?;

    // 4. Comparar: la búsqueda lineal del motor contra la nuestra.
    let motor = ta.primera_diferencia(&tb);
    let (bin, comp_bin) = busqueda_binaria::primera_divergencia(&ha, &hb);
    let (lin, comp_lin) = busqueda_binaria::primera_divergencia_lineal(&ha, &hb);
    println!("Alterados los fotogramas {k}..{} (girar = {girar})", k + dur);
    println!("  motor (lineal, primera_diferencia): {motor:?}");
    println!("  búsqueda binaria:                   {bin:?} en {comp_bin} comprobaciones");
    println!("  búsqueda lineal:                    {lin:?} en {comp_lin} comprobaciones");
    if motor != Some(k + 1) {
        println!("  AVISO: se esperaba Some({}); prueba con otro --paso", k + 1);
    }
    if bin != motor {
        return Err(format!("la búsqueda binaria ({bin:?}) no coincide con el motor ({motor:?})"));
    }

    let salida = Salida {
        grabacion: args.grabacion.display().to_string(),
        nivel: original.arranque.nivel.clone(),
        paso: k,
        duracion: dur,
        girar,
        primera_diferencia_motor: motor,
        binaria: Busqueda { fotograma: bin, comprobaciones: comp_bin },
        lineal: Busqueda { fotograma: lin, comprobaciones: comp_lin },
        original: pa,
        alterada: pb,
        suelo: suelo(&mut disco, &original.arranque.nivel)?,
    };
    if let Some(dir) = args.salida.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let json = serde_json::to_string(&salida).map_err(|e| e.to_string())?;
    std::fs::write(&args.salida, json).map_err(|e| format!("{}: {e}", args.salida.display()))?;
    println!("Escrito {} ({} triángulos de suelo)", args.salida.display(), salida.suelo.len());
    Ok(())
}
