//! Búsqueda binaria en la respuesta: el primer fotograma en que dos partidas dejan de coincidir.
//!
//! Este módulo no depende de openpatterson: trabaja con listas de huellas (`u64`), una por fotograma.
//! La huella de un fotograma es un hash de todo el estado de la partida en ese momento.

/// Un paso de la búsqueda: el intervalo `[lo, hi)` que quedaba, el punto que se probó y lo que dio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paso {
    pub lo: usize,
    pub hi: usize,
    pub mid: usize,
    /// El valor del predicado en `mid`.
    pub verdadero: bool,
}

/// Primer índice en `[lo, hi)` donde `pred` es falso, o `hi` si nunca lo es. Devuelve también cuántas
/// veces se llamó a `pred`.
///
/// Exige que `pred` sea **monótono** en `[lo, hi)`: verdadero hasta cierto índice y falso desde ahí.
pub fn primer_falso(lo: usize, hi: usize, pred: impl FnMut(usize) -> bool) -> (usize, usize) {
    let (r, pasos) = primer_falso_con_pasos(lo, hi, pred);
    (r, pasos.len())
}

/// Como [`primer_falso`], pero devuelve la lista de pasos en orden (la demo la usa para animar).
///
/// Invariantes, ciertos al empezar y después de cada paso:
/// - todo índice en `[lo inicial, lo)` cumple `pred`;
/// - todo índice en `[hi, hi inicial)` no lo cumple.
///
/// Cada paso reduce `hi - lo` al menos a la mitad, así que termina tras ⌈log₂(n + 1)⌉ pasos como
/// mucho. Al terminar, `lo == hi` es justo la frontera: el primer índice donde `pred` es falso.
pub fn primer_falso_con_pasos(
    mut lo: usize,
    mut hi: usize,
    mut pred: impl FnMut(usize) -> bool,
) -> (usize, Vec<Paso>) {
    let mut pasos = Vec::new();
    while lo < hi {
        // Sin desbordar: (lo + hi) / 2 podría pasarse de usize con números muy grandes.
        let mid = lo + (hi - lo) / 2;
        let verdadero = pred(mid);
        pasos.push(Paso { lo, hi, mid, verdadero });
        if verdadero {
            lo = mid + 1; // la frontera está más a la derecha
        } else {
            hi = mid; // mid ya es falso: la frontera es mid o algo anterior
        }
    }
    (lo, pasos)
}

/// Un paso de FNV-1a de 64 bits: mezcla los 8 bytes de `valor` en el hash `h`.
pub fn fnv1a(mut h: u64, valor: u64) -> u64 {
    for byte in valor.to_le_bytes() {
        h ^= u64::from(byte);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Valor inicial de FNV-1a de 64 bits.
pub const FNV_BASE: u64 = 0xcbf29ce484222325;

/// Hash encadenado: `h[i] = H(h[i-1], huellas[i])`.
///
/// Cada valor depende de **todas** las huellas anteriores. Por eso, si dos partidas difieren en el
/// fotograma `k`, sus hashes encadenados difieren en `k` y en todos los siguientes, aunque los estados
/// vuelvan a coincidir más adelante. Eso es lo que hace monótono el predicado "coinciden en `i`".
pub fn encadenar(huellas: &[u64]) -> Vec<u64> {
    let mut h = FNV_BASE;
    huellas
        .iter()
        .map(|&x| {
            h = fnv1a(h, x);
            h
        })
        .collect()
}

/// El primer fotograma en que `a` y `b` dejan de coincidir, y cuántas comprobaciones hizo falta.
///
/// Encadena las dos listas y busca con [`primer_falso`] la frontera del predicado
/// "en el fotograma `i` coinciden". Si una lista es más larga y la parte común coincide, la divergencia
/// es el final de la más corta. Si son iguales, devuelve `None`.
pub fn primera_divergencia(a: &[u64], b: &[u64]) -> (Option<usize>, usize) {
    let (ca, cb) = (encadenar(a), encadenar(b));
    buscar(&ca, &cb, a.len() != b.len())
}

/// La misma búsqueda pero **sin encadenar**, comparando las huellas sueltas. Solo sirve para mostrar
/// que puede fallar cuando los estados vuelven a coincidir: el predicado deja de ser monótono.
pub fn primera_divergencia_sin_encadenar(a: &[u64], b: &[u64]) -> (Option<usize>, usize) {
    buscar(a, b, a.len() != b.len())
}

fn buscar(a: &[u64], b: &[u64], longitudes_distintas: bool) -> (Option<usize>, usize) {
    let n = a.len().min(b.len());
    let (i, comprobaciones) = primer_falso(0, n, |i| a[i] == b[i]);
    let r = if i < n || longitudes_distintas { Some(i) } else { None };
    (r, comprobaciones)
}

/// Búsqueda lineal, para comparar: revisa los fotogramas uno a uno. Devuelve también cuántas
/// comprobaciones hizo.
pub fn primera_divergencia_lineal(a: &[u64], b: &[u64]) -> (Option<usize>, usize) {
    let n = a.len().min(b.len());
    for i in 0..n {
        if a[i] != b[i] {
            return (Some(i), i + 1);
        }
    }
    let r = if a.len() != b.len() { Some(n) } else { None };
    (r, n)
}

/// Lee una línea de una traza de openpatterson: `  paso HUELLA | x y z ...`.
///
/// Devuelve la huella del fotograma y la posición (x, z) del jugador 0 en unidades del mundo. Las
/// coordenadas vienen en hexadecimal y en punto fijo 16.16: se leen como `u32`, se pasan a `i32` y se
/// desplazan 16 bits.
pub fn leer_linea_traza(linea: &str) -> Result<(u64, [i32; 2]), String> {
    let (izq, der) = linea.split_once('|').ok_or(format!("línea sin '|': {linea}"))?;
    let huella = izq.split_whitespace().nth(1).ok_or("línea sin huella")?;
    let huella = u64::from_str_radix(huella, 16).map_err(|e| format!("huella: {e}"))?;
    let campos: Vec<&str> = der.split_whitespace().collect();
    let coord = |i: usize| -> Result<i32, String> {
        let c = campos.get(i).ok_or("línea sin posición")?;
        let v = u32::from_str_radix(c, 16).map_err(|e| format!("posición: {e}"))?;
        Ok((v as i32) >> 16)
    };
    Ok((huella, [coord(0)?, coord(2)?]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_una_linea_de_la_traza() {
        let l = "  2161 9EE440724FAC3BF7 | CD437EA1 01E40000 3FFBF88C 90F2A00 02AA0000 800000 0 8 24";
        let (h, [x, z]) = leer_linea_traza(l).unwrap();
        assert_eq!(h, 0x9EE440724FAC3BF7);
        assert_eq!(x, (0xCD437EA1u32 as i32) >> 16); // negativa
        assert_eq!(z, 0x3FFB);
    }

    /// Huellas de prueba: una lista "original" de n fotogramas, y una copia que cambia desde `k`.
    fn par(n: usize, k: usize) -> (Vec<u64>, Vec<u64>) {
        let a: Vec<u64> = (0..n as u64).map(|i| i.wrapping_mul(0x9E3779B97F4A7C15)).collect();
        let mut b = a.clone();
        for x in &mut b[k..] {
            *x ^= 0xDEAD_BEEF; // desde k, todos los estados son distintos
        }
        (a, b)
    }

    fn techo_log2(n: usize) -> usize {
        (usize::BITS - n.saturating_sub(1).leading_zeros()) as usize
    }

    #[test]
    fn primer_falso_basico() {
        // pred: i < 7 → la frontera es 7
        assert_eq!(primer_falso(0, 100, |i| i < 7).0, 7);
        // siempre verdadero → hi
        assert_eq!(primer_falso(0, 100, |_| true).0, 100);
        // siempre falso → lo
        assert_eq!(primer_falso(0, 100, |_| false).0, 0);
        // intervalo vacío: no se llama a pred
        assert_eq!(primer_falso(5, 5, |_| panic!("no debería llamarse")), (5, 0));
    }

    #[test]
    fn pasos_respetan_los_invariantes() {
        let frontera = 4321;
        let (r, pasos) = primer_falso_con_pasos(0, 5400, |i| i < frontera);
        assert_eq!(r, frontera);
        for p in &pasos {
            assert!(p.lo <= p.mid && p.mid < p.hi);
            assert!(p.lo <= frontera && frontera <= p.hi, "la frontera siempre queda dentro");
            assert_eq!(p.verdadero, p.mid < frontera);
        }
    }

    #[test]
    fn listas_iguales() {
        let (a, _) = par(5400, 0);
        assert_eq!(primera_divergencia(&a, &a).0, None);
    }

    #[test]
    fn distintas_desde_el_principio_el_final_y_el_medio() {
        let n = 5400;
        for k in [0, n - 1, 2161] {
            let (a, b) = par(n, k);
            assert_eq!(primera_divergencia(&a, &b).0, Some(k), "k = {k}");
            assert_eq!(primera_divergencia_lineal(&a, &b).0, Some(k), "k = {k}");
        }
    }

    #[test]
    fn longitudes_distintas() {
        let (a, _) = par(100, 0);
        assert_eq!(primera_divergencia(&a, &a[..60]).0, Some(60));
    }

    #[test]
    fn pocas_comprobaciones() {
        for n in [1, 2, 3, 10, 1000, 5400, 100_000] {
            let cota = techo_log2(n) + 1;
            for k in [0, n / 3, n / 2, n - 1] {
                let (a, b) = par(n, k);
                let (r, comprobaciones) = primera_divergencia(&a, &b);
                assert_eq!(r, Some(k));
                assert!(comprobaciones <= cota, "n={n} k={k}: {comprobaciones} > {cota}");
            }
        }
        // El ejemplo de la presentación: 5.400 fotogramas, divergencia en 2.161.
        let (a, b) = par(5400, 2161);
        let (_, binaria) = primera_divergencia(&a, &b);
        let (_, lineal) = primera_divergencia_lineal(&a, &b);
        assert!(binaria <= 13, "binaria: {binaria}");
        assert_eq!(lineal, 2162);
    }

    #[test]
    fn el_hash_encadenado_hace_monotono_el_predicado() {
        // Caso sintético: las partidas difieren SOLO en el fotograma 300 y después vuelven a coincidir.
        let n = 1000;
        let (a, _) = par(n, 0);
        let mut b = a.clone();
        b[300] ^= 1;

        // Comparando huellas sueltas, "coinciden en i" es verdadero, falso en 300 y verdadero otra vez:
        // no es monótono, y la búsqueda binaria se equivoca (prueba 500, ve que coinciden y descarta
        // toda la mitad izquierda, donde estaba la respuesta).
        let (sin, _) = primera_divergencia_sin_encadenar(&a, &b);
        assert_ne!(sin, Some(300), "sin encadenar debería fallar");

        // Encadenando, desde 300 todos los valores difieren: la búsqueda acierta.
        let (ca, cb) = (encadenar(&a), encadenar(&b));
        assert!(ca[..300] == cb[..300]);
        assert!((300..n).all(|i| ca[i] != cb[i]));
        assert_eq!(primera_divergencia(&a, &b).0, Some(300));
    }
}
