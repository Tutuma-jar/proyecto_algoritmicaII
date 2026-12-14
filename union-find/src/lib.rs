//! Union Find (conjuntos disjuntos) para encontrar las "islas" de suelo de un nivel.
//!
//! Cada triángulo es un elemento. Dos triángulos que **comparten un lado** (dos vértices) se unen.
//! Al terminar, cada conjunto es una isla: un trozo de suelo por el que se puede caminar sin saltar.
//!
//! Este módulo no depende de openpatterson: solo recibe triángulos como `[u16; 3]` (índices de
//! vértices).

use std::collections::HashMap;

/// Bosque de conjuntos disjuntos con **unión por rango** y **compresión de caminos**.
///
/// Cada conjunto es un árbol; su raíz lo representa. `padre[x]` apunta hacia la raíz y
/// `rango[r]` es una cota de la altura del árbol de raíz `r`.
#[derive(Debug, Clone)]
pub struct UnionFind {
    padre: Vec<usize>,
    rango: Vec<u8>,
    /// Cuántos conjuntos quedan. Empieza en `n` y baja en 1 con cada unión real.
    conjuntos: usize,
}

impl UnionFind {
    /// `n` elementos, cada uno en su propio conjunto (es su propio padre).
    pub fn new(n: usize) -> Self {
        UnionFind {
            padre: (0..n).collect(),
            rango: vec![0; n],
            conjuntos: n,
        }
    }

    /// Número de elementos.
    pub fn len(&self) -> usize {
        self.padre.len()
    }

    /// Si no hay elementos.
    pub fn is_empty(&self) -> bool {
        self.padre.is_empty()
    }

    /// La raíz del conjunto de `x`, **con compresión de caminos**: al volver, todos los nodos del
    /// camino quedan colgando directamente de la raíz, así la próxima búsqueda es inmediata.
    pub fn find(&mut self, x: usize) -> usize {
        // Primera pasada: subir hasta la raíz.
        let mut raiz = x;
        while self.padre[raiz] != raiz {
            raiz = self.padre[raiz];
        }
        // Segunda pasada: colgar de la raíz cada nodo del camino.
        // (Iterativo para no desbordar la pila con caminos largos).
        let mut actual = x;
        while self.padre[actual] != raiz {
            let siguiente = self.padre[actual];
            self.padre[actual] = raiz;
            actual = siguiente;
        }
        raiz
    }

    /// Une los conjuntos de `a` y `b` **por rango**: el árbol más bajo cuelga del más alto, para
    /// que la altura crezca lo menos posible. Devuelve `true` si estaban separados y se unieron, o
    /// `false` si ya estaban en el mismo conjunto.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return false;
        }
        match self.rango[ra].cmp(&self.rango[rb]) {
            std::cmp::Ordering::Less => self.padre[ra] = rb,
            std::cmp::Ordering::Greater => self.padre[rb] = ra,
            std::cmp::Ordering::Equal => {
                // Misma altura: da igual cuál cuelga; el que queda de raíz crece en 1.
                self.padre[rb] = ra;
                self.rango[ra] += 1;
            }
        }
        self.conjuntos -= 1;
        true
    }

    /// Cuántos conjuntos quedan.
    pub fn componentes(&self) -> usize {
        self.conjuntos
    }
}

/// Lado sin orientación: el mismo lado tiene la misma clave lo recorra quien lo recorra.
fn lado(a: u16, b: u16) -> (u16, u16) {
    (a.min(b), a.max(b))
}

/// Resultado de [`islas_con_uniones`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Islas {
    /// Para cada triángulo, el identificador de su isla: `0..num_islas`, numeradas en el orden en
    /// que aparece su primer triángulo.
    pub isla: Vec<usize>,
    /// Cuántas islas hay.
    pub num_islas: usize,
    /// Las uniones reales, en el orden en que ocurrieron: pares `(anterior, actual)` de
    /// triángulos que comparten un lado y estaban en islas distintas. La demo las usa para animar.
    pub uniones: Vec<(usize, usize)>,
}

impl Islas {
    /// El tamaño (número de triángulos) de cada isla, indexado por su identificador.
    pub fn tamanos(&self) -> Vec<usize> {
        let mut t = vec![0; self.num_islas];
        for &i in &self.isla {
            t[i] += 1;
        }
        t
    }
}

/// Calcula las islas y además devuelve la lista de uniones en orden.
///
/// Para no comparar todos los triángulos con todos (O(n²)), se guarda en un `HashMap` cada lado
/// junto con el **primer** triángulo que lo tiene. Cuando otro triángulo tiene el mismo lado, se
/// unen los dos. Así cada triángulo se procesa una vez: O(n · α(n)) en total, casi lineal.
pub fn islas_con_uniones(tris: &[[u16; 3]]) -> Islas {
    let mut uf = UnionFind::new(tris.len());
    let mut primero: HashMap<(u16, u16), usize> = HashMap::with_capacity(tris.len() * 3 / 2);
    let mut uniones = Vec::new();

    for (i, &[a, b, c]) in tris.iter().enumerate() {
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if p == q {
                // Triángulo degenerado: un vértice repetido no forma un lado.
                continue;
            }
            match primero.get(&lado(p, q)) {
                Some(&j) => {
                    if uf.union(j, i) {
                        uniones.push((j, i));
                    }
                }
                None => {
                    primero.insert(lado(p, q), i);
                }
            }
        }
    }

    // Numera las raíces 0, 1, 2… en el orden en que aparecen.
    let mut id_de_raiz: HashMap<usize, usize> = HashMap::new();
    let isla: Vec<usize> = (0..tris.len())
        .map(|i| {
            let r = uf.find(i);
            let siguiente = id_de_raiz.len();
            *id_de_raiz.entry(r).or_insert(siguiente)
        })
        .collect();

    debug_assert_eq!(id_de_raiz.len(), uf.componentes());
    Islas {
        isla,
        num_islas: uf.componentes(),
        uniones,
    }
}

/// Para cada triángulo, el identificador de su isla (`0..número de islas`).
///
/// Dos triángulos están en la misma isla si se puede ir de uno a otro pasando por triángulos que
/// comparten un **lado** (no basta con un vértice).
pub fn islas(tris: &[[u16; 3]]) -> Vec<usize> {
    islas_con_uniones(tris).isla
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tamaños de las islas, de mayor a menor.
    fn tamanos(tris: &[[u16; 3]]) -> Vec<usize> {
        let mut t = islas_con_uniones(tris).tamanos();
        t.sort_unstable_by(|a, b| b.cmp(a));
        t
    }

    #[test]
    fn union_find_basico() {
        let mut uf = UnionFind::new(5);
        assert_eq!(uf.componentes(), 5);
        assert!(uf.union(0, 1));
        assert!(uf.union(3, 4));
        assert!(!uf.union(1, 0), "ya estaban juntos");
        assert_eq!(uf.componentes(), 3);
        assert_eq!(uf.find(0), uf.find(1));
        assert_ne!(uf.find(0), uf.find(3));
        assert!(uf.union(1, 4));
        assert_eq!(uf.find(0), uf.find(3));
        assert_eq!(uf.componentes(), 2);
    }

    #[test]
    fn la_compresion_deja_el_camino_plano() {
        let mut uf = UnionFind::new(4);
        // Montamos a mano una cadena 3 → 2 → 1 → 0.
        uf.padre = vec![0, 0, 1, 2];
        assert_eq!(uf.find(3), 0);
        assert_eq!(uf.padre, vec![0, 0, 0, 0]);
    }

    #[test]
    fn dos_cuadrados_separados() {
        // Cuadrado 0-1-2-3 y cuadrado 4-5-6-7, cada uno partido en dos triángulos.
        let tris = [[0, 1, 2], [0, 2, 3], [4, 5, 6], [4, 6, 7]];
        assert_eq!(tamanos(&tris), vec![2, 2]);
        let isla = islas(&tris);
        assert_eq!(isla[0], isla[1]);
        assert_eq!(isla[2], isla[3]);
        assert_ne!(isla[0], isla[2]);
    }

    #[test]
    fn tira_de_10_triangulos() {
        // Una tira: el triángulo i usa los vértices i, i+1, i+2 y comparte un lado con el siguiente.
        let tris: Vec<[u16; 3]> = (0..10).map(|i| [i, i + 1, i + 2]).collect();
        let r = islas_con_uniones(&tris);
        assert_eq!(r.num_islas, 1);
        assert_eq!(r.uniones.len(), 9, "n triángulos conectados = n - 1 uniones");
    }

    #[test]
    fn triangulo_suelto() {
        assert_eq!(tamanos(&[[0, 1, 2]]), vec![1]);
    }

    #[test]
    fn compartir_solo_un_vertice_no_une() {
        // Se tocan solo en el vértice 2.
        assert_eq!(tamanos(&[[0, 1, 2], [2, 3, 4]]), vec![1, 1]);
    }

    #[test]
    fn el_orden_de_los_vertices_no_importa() {
        // Mismo lado 1-2 recorrido en sentidos opuestos.
        assert_eq!(tamanos(&[[0, 1, 2], [3, 2, 1]]), vec![2]);
    }

    #[test]
    fn un_lado_compartido_por_tres_triangulos() {
        // Los tres comparten el lado 0-1: todos en la misma isla.
        assert_eq!(tamanos(&[[0, 1, 2], [1, 0, 3], [0, 1, 4]]), vec![3]);
    }

    #[test]
    fn sin_triangulos() {
        let r = islas_con_uniones(&[]);
        assert_eq!(r.num_islas, 0);
        assert!(r.isla.is_empty());
    }

    #[test]
    fn identificadores_consecutivos() {
        let tris = [[0, 1, 2], [10, 11, 12], [0, 2, 3], [20, 21, 22]];
        assert_eq!(islas(&tris), vec![0, 1, 0, 2]);
    }
}
