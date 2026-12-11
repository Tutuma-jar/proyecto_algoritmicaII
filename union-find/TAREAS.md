# Union Find: islas de suelo de un nivel

**Responsable:** _por asignar_
**Rama:** `union-find`
**Fecha de entrega:** _por definir_

## El problema

El suelo de cada nivel de *Medal of Honor* es una malla de triángulos. Dos triángulos que comparten un
lado están conectados: el jugador puede pasar caminando de uno al otro. La pregunta es:

> **¿Cuántas "islas" de suelo hay y qué triángulos forman cada una?**

Una isla grande suele ser el terreno principal. Las pequeñas son tejados, plataformas, escalones o, a
veces, triángulos sueltos por errores en los datos del nivel.

Union Find (conjuntos disjuntos) responde exactamente esa pregunta: se recorren los triángulos, se
**unen** los que comparten un lado y al final cada conjunto es una isla.

> Dato real para orientarte: en el nivel `1_1`, la primera zona tiene 689 triángulos de suelo; su isla
> más grande tiene 655 y el resto son islas pequeñas.

## Reglas de tu carpeta

- **Trabaja solo dentro de `union-find/`.** No modifiques el `README.md`, `juego/LEEME.md`, el `.gitignore`
  ni las carpetas de los demás. Si crees que algo común debería cambiar, díselo al grupo.
- **Trabaja en tu rama `union-find`**, nunca directamente en `main`.
- **Entrega por pull request a `main`.** En la descripción, marca las tareas de este archivo que
  completaste. Otro integrante lo revisa antes de fusionarlo.
- **Antes de abrir el PR, revisa que solo cambiaste archivos de tu carpeta:**
  ```
  git diff --name-only main...HEAD
  ```
  Todas las rutas tienen que empezar por `union-find/`.
- Puedes marcar las casillas `- [ ]` → `- [x]` de este archivo a medida que avances: es parte de tu
  carpeta.
- **No subas nada que salga del disco** (JSON exportados, grabaciones, imágenes del juego): va en
  `salida/`, que está ignorada.

---

## Lo que vas a entregar

```
union-find/
├── Cargo.toml
├── src/
│   ├── lib.rs              ← el algoritmo (lo que se explica)
│   └── bin/
│       └── exportar.rs     ← herramienta que saca los datos del juego
├── demo/
│   └── index.html          ← demo visual (HTML + canvas + JS)
├── presentacion/           ← diapositivas (PDF o enlace)
└── salida/                 ← JSON generados (NO se sube)
```

---

## Bloque 0: preparación

- [ ] **0.1** Crea el proyecto dentro de `union-find/`: `cargo init --lib --name union_find`.
- [ ] **0.2** En `Cargo.toml`, pon `edition = "2024"` y añade las dependencias:
  ```toml
  [dependencies]
  disc = { git = "https://github.com/Tutuma-jar/openpatterson_rust", branch = "main" }
  game = { git = "https://github.com/Tutuma-jar/openpatterson_rust", branch = "main" }
  sim  = { git = "https://github.com/Tutuma-jar/openpatterson_rust", branch = "main" }
  serde = { version = "1", features = ["derive"] }
  serde_json = "1"
  ```
- [ ] **0.3** Pon tu disco en `juego/` y define `OPENPATTERSON_DISC` (mira `juego/LEEME.md`).
- [ ] **0.4** openpatterson es un repositorio **privado**: necesitas que Pablo te dé acceso y haber
  iniciado sesión en Git con tu cuenta de GitHub. Para que Cargo use esas credenciales, crea
  `union-find/.cargo/config.toml` con:
  ```toml
  [net]
  git-fetch-with-cli = true
  ```
- [ ] **0.5** Ejecuta **todos** los comandos (`cargo build`, `cargo run`, `cargo test`) desde dentro
  de `union-find/`. Las rutas como `salida/` son relativas a esa carpeta.
- [ ] **0.6** `cargo build` compila sin errores. La primera vez tarda: descarga y compila openpatterson.

---

## Bloque A: herramienta para sacar los datos

Un binario `src/bin/exportar.rs` que se usa así:

```
cargo run --release --bin exportar -- 1_1
```

y escribe `salida/1_1.json` con las zonas de colisión del nivel.

### Cómo se cargan los datos con openpatterson

```rust
let ruta = std::env::var("OPENPATTERSON_DISC").expect("define OPENPATTERSON_DISC");
let mut disco = disc::open_path(std::path::Path::new(&ruta)).expect("disco");

let nivel = game::nivel::cargar(&mut disco, "1_1").expect("nivel");
let esc = game::escenario::escenario(&nivel);   // sim::escenario::Escenario

for zona in &esc.zonas {                         // Vec<sim::escenario::Zona>
    // zona.vertices: Vec<[i16; 3]>   (x, y, z) en unidades del mundo
    // zona.normales: Vec<[i16; 3]>   normales en punto fijo 1.15
    // zona.tris:     Vec<sim::escenario::Tri>
    //   tri.v:       [u16; 3]  índices en zona.vertices
    //   tri.normal:  u16       índice en zona.normales
    // zona.x0, z0, x1, z1: el rectángulo que cubre la zona
}
```

Datos útiles:
- Un nivel se divide en **zonas** (por ejemplo, `1_1` tiene 9). Cada zona tiene **sus propios vértices**: los
  índices de una zona no valen en otra.
- **Un triángulo es suelo si la `y` de su normal es negativa**:
  `zona.normales[tri.normal as usize][1] < 0`. En este juego el eje Y apunta **hacia abajo**. Los
  demás triángulos son paredes y techos: descártalos.
- Para ver el nivel desde arriba, usa `x` y `z`; la `y` es la altura.
- `game::campana::niveles()` devuelve los 24 niveles de la campaña (`"1_1"`, `"1_2"`…).

### Tareas

- [ ] **A.1** Lee el nivel del argumento de la línea de comandos (por defecto `1_1`).
- [ ] **A.2** Por cada zona, quédate solo con los triángulos de suelo.
- [ ] **A.3** Exporta un JSON con un formato como este (puedes cambiarlo si lo documentas):
  ```json
  { "nivel": "1_1",
    "zonas": [ { "rect": [x0, z0, x1, z1],
                 "vertices": [[x, y, z], ...],
                 "tris": [[a, b, c], ...] } ] }
  ```
- [ ] **A.4** Imprime un resumen por consola: zonas y triángulos de suelo por zona.
- [ ] **A.5** Opcional: un modo `--todos` que exporte los 24 niveles.

---

## Bloque B: el algoritmo (lo que se presenta)

En `src/lib.rs`. **No uses nada de openpatterson aquí**: solo recibe triángulos como `[u16; 3]`. Así
el algoritmo queda limpio y se puede explicar solo.

- [ ] **B.1** `struct UnionFind { padre: Vec<usize>, rango: Vec<u8> }` con:
  - `new(n)`: cada elemento es su propio padre.
  - `find(x)`: devuelve la raíz **con compresión de caminos**.
  - `union(a, b)`: une las dos raíces **por rango** (el árbol bajo cuelga del alto). Devuelve si
    realmente unió algo.
  - `componentes()`: cuántos conjuntos quedan.
- [ ] **B.2** Una versión **ingenua** (`UnionFindIngenuo`): `find` sin compresión y `union` sin rango.
  Sirve para mostrar en la presentación por qué hacen falta las dos optimizaciones.
- [ ] **B.3** `fn islas(tris: &[[u16; 3]]) -> Vec<usize>`: devuelve, para cada triángulo, el
  identificador de su isla.
  - Dos triángulos están conectados si **comparten un lado** (dos vértices), no solo uno.
  - Para encontrarlos sin comparar todos con todos (O(n²)), usa un
    `HashMap<(u16, u16), usize>` de **lado → primer triángulo que lo tiene**. Guarda el lado sin
    orientación: `(a.min(b), a.max(b))`.
- [ ] **B.4** Una función que, además del resultado, devuelva la **lista de uniones en orden** (pares
  de triángulos que se unieron). La demo la usa para animar.
- [ ] **B.5** Tests (`cargo test`):
  - [ ] Dos cuadrados separados (2 triángulos cada uno) → 2 islas.
  - [ ] Una tira de 10 triángulos → 1 isla.
  - [ ] Un triángulo suelto → 1 isla de tamaño 1.
  - [ ] Dos triángulos que **solo comparten un vértice** → 2 islas.
  - [ ] El peor caso de la versión ingenua: uniones en cadena que forman un árbol de profundidad n.
    Comprueba que con las optimizaciones la profundidad máxima es pequeña.
  - [ ] Con datos reales (test que se salta si no hay `OPENPATTERSON_DISC`): en cada zona de `1_1`,
    la suma de los tamaños de las islas es igual al número de triángulos de suelo.

> **Dónde va cada test.** Los tests del algoritmo van en `src/lib.rs`, dentro de
> `#[cfg(test)] mod tests`, y no usan openpatterson. El test con **datos reales** sí lo usa, así que va
> aparte, en `tests/datos_reales.rs`, y empieza así para saltarse cuando no hay disco:
> ```rust
> #[test]
> fn con_el_nivel_1_1() {
>     let Ok(ruta) = std::env::var("OPENPATTERSON_DISC") else {
>         eprintln!("sin OPENPATTERSON_DISC: se salta");
>         return;
>     };
>     let mut disco = disc::open_path(std::path::Path::new(&ruta)).unwrap();
>     // ... usa union_find::... (tu algoritmo) sobre los datos del juego
> }
> ```

---

## Bloque C: demo visual

La demo se abre con **doble clic** en `demo/index.html`: no necesita servidor ni instalar nada. Primero
generas el JSON con tu herramienta (bloque A) y luego lo cargas con el botón de la página.

`demo/index.html`: una sola página con `<canvas>` y JavaScript sin librerías. Carga el JSON con un
`<input type="file">`, porque abrir archivos locales con `fetch` falla al abrir la página con doble
clic. Para la animación, la demo puede tener **su propia versión en JavaScript** de Union Find: es el
mismo algoritmo y facilita animar paso a paso.

- [ ] **C.1** Dibuja la zona vista desde arriba (x, z), con todos los triángulos de suelo en gris y el
  zoom ajustado a la pantalla.
- [ ] **C.2** Colorea cada isla con un color distinto. La más grande, en un color suave.
- [ ] **C.3** Un selector de zona y un botón **"Animar"** que procesa los triángulos uno a uno:
  - Cada unión cambia el color del conjunto absorbido al del que lo absorbe.
  - Velocidad ajustable y botones de pausa y paso a paso.
  - Un contador de islas que va bajando con cada unión.
- [ ] **C.4** Un panel lateral con el número de islas y la lista de sus tamaños, ordenada. Al pasar el
  ratón por una isla de la lista, se resalta en el mapa.
- [ ] **C.5** Una vista del **bosque de padres**: dibuja algunos árboles (los más grandes) como nodos y
  flechas al padre, con un interruptor **ingenuo / optimizado** para que se vea la diferencia de
  profundidad.
- [ ] **C.6** Al hacer clic en un triángulo, se muestra el camino que recorre `find` hasta la raíz.

---

## Bloque D: presentación

Guion sugerido (10-12 diapositivas):

1. El problema: un nivel de MoH visto desde arriba. ¿Qué partes del suelo están conectadas?
2. Modelado: triángulo = elemento, lado compartido = unión.
3. La idea de Union Find: un bosque de árboles; la raíz representa el conjunto.
4. La versión ingenua y su peor caso (una cadena de longitud n).
5. Unión por rango.
6. Compresión de caminos.
7. Complejidad: O(α(n)) amortizado. Qué es α (crece tan lento que en la práctica vale ≤ 4).
8. Cómo encontrar los lados compartidos con un `HashMap` sin hacer O(n²).
9. Demo en vivo.
10. Resultados reales: islas por zona; qué son las islas pequeñas.
11. Por qué no DFS/BFS: Union Find permite añadir triángulos o zonas nuevas sin recalcular todo.

- [ ] **D.1** Diapositivas en `presentacion/`.
- [ ] **D.2** Ensaya la demo en vivo y ten capturas de respaldo.

---

## Entregas sugeridas

Un pull request por etapa, para que el avance quede registrado y se pueda revisar por partes:

1. **PR 1:** bloques 0 y A (el proyecto compila y la herramienta exporta el JSON).
2. **PR 2:** bloque B (el algoritmo con sus tests).
3. **PR 3:** bloque C (la demo).
4. **PR 4:** bloque D (la presentación).

---

## Criterios de terminado

- [ ] `cargo test` pasa.
- [ ] `cargo run --release --bin exportar -- 1_1` genera el JSON.
- [ ] La demo carga el JSON de `1_1`, colorea las islas y anima las uniones.
- [ ] El conteo de islas de la demo y el de Rust coinciden en al menos 3 zonas.
- [ ] Puedes explicar, sin mirar el código, por qué la complejidad es casi constante.

## Extras (opcionales)

- [ ] **Unir zonas entre sí:** las zonas no comparten índices de vértices, pero sí posiciones. Empareja
  los vértices por coordenadas (`HashMap<[i16; 3], …>`) y calcula las islas de **todo el nivel**.
- [ ] Una tabla de islas de los 24 niveles: ¿cuál tiene más fragmentos?
- [ ] Animar la unión de una zona nueva a las ya procesadas (la ventaja incremental de Union Find).

## Si te atascas

- Hay muchísimas islas de 1 triángulo → revisa que estás comparando **lados** y no vértices sueltos, y
  que solo usas triángulos de suelo.
- El dibujo sale espejado → es normal según cómo mapees `z` a la pantalla; elige una orientación y
  mantenla.
- Falta algo en openpatterson → pídeselo a Pablo; no lo modifiques.
