//! Geometría computacional: ¿sobre qué triángulo del suelo estoy y a qué altura?
//!
//! Todo el algoritmo trabaja en el plano `x-z` con enteros `i64` (así los productos no se desbordan)
//! y no usa nada de openpatterson. Recuerda: el eje **Y apunta hacia abajo**, de modo que una `y`
//! más pequeña es más alta.

/// Un punto en el plano `x-z`: `[x, z]`.
pub type Punto = [i64; 2];

/// Un triángulo de suelo en 3D (`[x, y, z]` por vértice), con su plano.
///
/// El plano es `n.x·x + n.y·y + n.z·z + d·32768 = 0`, con la normal `n` en punto fijo 1.15
/// (32768 = 1.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangulo {
    pub v: [[i64; 3]; 3],
    pub normal: [i64; 3],
    pub d: i64,
}

impl Triangulo {
    /// Los tres vértices proyectados al plano `x-z`.
    pub fn xz(&self) -> [Punto; 3] {
        [
            [self.v[0][0], self.v[0][2]],
            [self.v[1][0], self.v[1][2]],
            [self.v[2][0], self.v[2][2]],
        ]
    }
}

/// B.1. Producto cruz 2D de `(b - a)` y `(p - a)`.
///
/// Positivo, negativo o cero según de qué lado de la recta `a→b` queda `p`
/// (cero si está alineado con ella).
pub fn cruz(a: Punto, b: Punto, p: Punto) -> i64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// B.3. Descarte rápido: ¿cae `p` dentro del rectángulo mínimo que encierra al triángulo?
pub fn en_caja(p: Punto, a: Punto, b: Punto, c: Punto) -> bool {
    let (x0, x1) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
    let (z0, z1) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
    (x0..=x1).contains(&p[0]) && (z0..=z1).contains(&p[1])
}

/// B.2. ¿Está `p` dentro del triángulo `abc` (bordes y vértices incluidos)?
///
/// Está dentro si los tres productos cruz **no tienen signos opuestos**. Funciona igual con el
/// triángulo en sentido horario o antihorario. Un triángulo degenerado (los tres puntos alineados,
/// área cero) no contiene a ningún punto.
pub fn dentro(p: Punto, a: Punto, b: Punto, c: Punto) -> bool {
    if !en_caja(p, a, b, c) {
        return false;
    }
    if cruz(a, b, c) == 0 {
        return false;
    }
    let c1 = cruz(a, b, p);
    let c2 = cruz(b, c, p);
    let c3 = cruz(c, a, p);
    let hay_negativo = c1 < 0 || c2 < 0 || c3 < 0;
    let hay_positivo = c1 > 0 || c2 > 0 || c3 > 0;
    !(hay_negativo && hay_positivo)
}

/// B.4. La `y` del plano del triángulo en `(x, z)`, despejada de la ecuación del plano:
///
/// `y = -(n.x·x + n.z·z + d·32768) / n.y`, redondeada al entero más cercano.
///
/// Un triángulo casi vertical (`|n.y| <= 0x100`) no tiene una altura bien definida: dividir por un
/// `n.y` tan pequeño amplifica el error de la normal y da valores disparatados (en `1_1` ocurre en
/// 560 de los 5372 triángulos de suelo, un 10 %). Igual que el juego original, en ese caso se devuelve la `y`
/// de su primer vértice.
pub fn altura(p: Punto, tri: &Triangulo) -> i32 {
    let [nx, ny, nz] = tri.normal;
    if ny.abs() <= UMBRAL_VERTICAL {
        return tri.v[0][1] as i32;
    }
    let mut num = -(nx * p[0] + nz * p[1] + tri.d * 32768);
    let mut den = ny;
    if den < 0 {
        num = -num;
        den = -den;
    }
    // Redondeo al más cercano: floor((2·num + den) / (2·den)).
    let y = (2 * num + den).div_euclid(2 * den);
    y.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// Por debajo de este `|n.y|` (en 1.15) el triángulo se considera casi vertical.
pub const UMBRAL_VERTICAL: i64 = 0x100;

/// B.5. De todos los triángulos que contienen a `p`, el más alto (la `y` más pequeña).
///
/// Devuelve su índice en `triangulos` y la altura del suelo en `p`.
pub fn suelo_en(p: Punto, triangulos: &[Triangulo]) -> Option<(usize, i32)> {
    let mut mejor: Option<(usize, i32)> = None;
    for (i, t) in triangulos.iter().enumerate() {
        let [a, b, c] = t.xz();
        if !dentro(p, a, b, c) {
            continue;
        }
        let y = altura(p, t);
        if mejor.is_none_or(|(_, ym)| y < ym) {
            mejor = Some((i, y));
        }
    }
    mejor
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Punto = [0, 0];
    const B: Punto = [10, 0];
    const C: Punto = [0, 10];

    #[test]
    fn signo_del_producto_cruz() {
        // Con a→b hacia +x, el +z queda de un lado y el -z del otro.
        assert!(cruz(A, B, [5, 5]) > 0);
        assert!(cruz(A, B, [5, -5]) < 0);
        assert_eq!(cruz(A, B, [20, 0]), 0);
    }

    #[test]
    fn dentro_fuera_lado_y_vertice() {
        assert!(dentro([2, 2], A, B, C), "claramente dentro");
        assert!(!dentro([20, 20], A, B, C), "claramente fuera");
        assert!(!dentro([6, 6], A, B, C), "dentro de la caja pero fuera del triángulo");
        assert!(dentro([5, 0], A, B, C), "en un lado");
        assert!(dentro([5, 5], A, B, C), "en la hipotenusa");
        assert!(dentro([0, 0], A, B, C), "en un vértice");
        assert!(dentro([10, 0], A, B, C), "en otro vértice");
    }

    #[test]
    fn mismo_resultado_en_los_dos_sentidos() {
        let puntos = [[2, 2], [20, 20], [6, 6], [5, 0], [5, 5], [0, 0], [-1, 3], [3, -1]];
        for p in puntos {
            let ccw = dentro(p, A, B, C);
            let cw = dentro(p, A, C, B);
            assert_eq!(ccw, cw, "el punto {p:?} cambia con el sentido de giro");
        }
    }

    #[test]
    fn triangulo_degenerado() {
        // Tres puntos en línea: no contiene nada, ni siquiera sus propios puntos.
        let (a, b, c) = ([0, 0], [5, 5], [10, 10]);
        for p in [[0, 0], [5, 5], [10, 10], [3, 3], [2, 7]] {
            assert!(!dentro(p, a, b, c), "{p:?} no puede estar dentro");
        }
        // Dos vértices iguales.
        assert!(!dentro([1, 1], [1, 1], [1, 1], [9, 4]));
    }

    #[test]
    fn caja_delimitadora() {
        assert!(en_caja([5, 5], A, B, C));
        assert!(en_caja([10, 10], A, B, C), "la caja incluye la esquina vacía");
        assert!(!en_caja([11, 0], A, B, C));
        assert!(!en_caja([0, -1], A, B, C));
    }

    /// Plano `y = x / 2`: normal (16384, -32768, 0), `d = 0`.
    fn rampa() -> Triangulo {
        Triangulo {
            v: [[0, 0, 0], [100, 50, 0], [0, 0, 100]],
            normal: [16384, -32768, 0],
            d: 0,
        }
    }

    #[test]
    fn altura_en_una_rampa() {
        let t = rampa();
        // En x = 0 la altura es 0 y en x = 100 es 50: en x = 50 es el promedio, 25.
        assert_eq!(altura([0, 10], &t), 0);
        assert_eq!(altura([100, 0], &t), 50);
        assert_eq!(altura([50, 10], &t), 25);
    }

    #[test]
    fn altura_en_el_centro_es_el_promedio_de_los_vertices() {
        // Rampa y = x / 2 sobre el triángulo (0,0), (90,0), (0,90): alturas 0, 45 y 0.
        let t = Triangulo {
            v: [[0, 0, 0], [90, 45, 0], [0, 0, 90]],
            normal: [16384, -32768, 0],
            d: 0,
        };
        let centro = [30, 30]; // baricentro: ((0+90+0)/3, (0+0+90)/3)
        let [a, b, c] = t.xz();
        assert!(dentro(centro, a, b, c));
        assert_eq!(altura(centro, &t), (0 + 45 + 0) / 3);
    }

    #[test]
    fn altura_con_plano_desplazado() {
        // Suelo plano: normal (0, -32768, 0), d = -100 → 0 + (-32768)·y + (-100)·32768 = 0 → y = -100.
        let t = Triangulo {
            v: [[0, -100, 0], [10, -100, 0], [0, -100, 10]],
            normal: [0, -32768, 0],
            d: -100,
        };
        assert_eq!(altura([2, 2], &t), -100);
    }

    #[test]
    fn triangulo_casi_vertical_usa_el_primer_vertice() {
        // Pared: n.y = 0. No hay una altura única; se devuelve la y del primer vértice (como el juego).
        let t = Triangulo {
            v: [[0, 7, 0], [10, 0, 0], [0, 10, 0]],
            normal: [0, 0, 32768],
            d: 0,
        };
        assert_eq!(altura([1, 1], &t), 7);
        // Casi vertical (|n.y| <= 0x100): lo mismo, en vez de un valor disparatado.
        let t = Triangulo { normal: [32767, -200, 0], ..t };
        assert_eq!(altura([1, 1], &t), 7);
    }

    #[test]
    fn suelo_en_elige_el_mas_alto() {
        // Un puente (y = -50) sobre un camino (y = 0), mismo (x, z).
        let camino = Triangulo {
            v: [[0, 0, 0], [10, 0, 0], [0, 0, 10]],
            normal: [0, -32768, 0],
            d: 0,
        };
        let puente = Triangulo {
            v: [[0, -50, 0], [10, -50, 0], [0, -50, 10]],
            normal: [0, -32768, 0],
            d: -50,
        };
        assert_eq!(suelo_en([2, 2], &[camino, puente]), Some((1, -50)));
        assert_eq!(suelo_en([2, 2], &[puente, camino]), Some((0, -50)));
        assert_eq!(suelo_en([50, 50], &[camino, puente]), None);
    }
}
