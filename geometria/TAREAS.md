# Geometría computacional: ¿sobre qué triángulo estoy parado?

**Responsable:** _por asignar_
**Rama:** `geometria`
**Fecha de entrega:** _por definir_

## El problema

En cada fotograma, el juego tiene que saber **sobre qué triángulo del suelo** está cada personaje y
**a qué altura** está ese suelo justo debajo de él. Si no, los personajes atravesarían el terreno o
flotarían.

> **Dado un punto (x, z), ¿qué triángulo del suelo lo contiene y cuál es la altura del suelo ahí?**

La herramienta central es la **prueba de orientación con producto cruz**: el signo del producto cruz
dice si un punto queda a la izquierda o a la derecha de un segmento. Un punto está dentro de un
triángulo si queda del mismo lado de sus tres lados.

El *Medal of Honor* original hacía exactamente esto en la PlayStation, con una instrucción de su
coprocesador geométrico (`NCLIP`). openpatterson tiene una versión fiel a esa del juego, que vas a usar
como **referencia** para validar la tuya.

## Reglas de tu carpeta

- **Trabaja solo dentro de `geometria/`.** No modifiques el `README.md`, `juego/LEEME.md`, el `.gitignore`
  ni las carpetas de los demás. Si crees que algo común debería cambiar, díselo al grupo.
- **Trabaja en tu rama `geometria`**, nunca directamente en `main`.
- **Entrega por pull request a `main`.** En la descripción, marca las tareas de este archivo que
  completaste. Otro integrante lo revisa antes de fusionarlo.
- **Antes de abrir el PR, revisa que solo cambiaste archivos de tu carpeta:**
  ```
  git diff --name-only main...HEAD
  ```
  Todas las rutas tienen que empezar por `geometria/`.
- Puedes marcar las casillas `- [ ]` → `- [x]` de este archivo a medida que avances: es parte de tu
  carpeta.
- **No subas nada que salga del disco** (JSON exportados, grabaciones, imágenes del juego): va en
  `salida/`, que está ignorada.

---

## Lo que vas a entregar

```
geometria/
├── Cargo.toml
├── src/
│   ├── lib.rs              ← el algoritmo (lo que se explica)
│   └── bin/
│       ├── exportar.rs     ← saca los triángulos de suelo
│       └── referencia.rs   ← alturas que calcula el motor, para validar
├── demo/
│   └── index.html          ← demo visual (HTML + canvas + JS)
├── presentacion/
└── salida/                 ← JSON generados (NO se sube)
```

---

## Bloque 0: preparación

- [ ] **0.1** Crea el proyecto dentro de `geometria/`: `cargo init --lib --name geometria`.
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
  `geometria/.cargo/config.toml` con:
  ```toml
  [net]
  git-fetch-with-cli = true
  ```
- [ ] **0.5** Ejecuta **todos** los comandos (`cargo build`, `cargo run`, `cargo test`) desde dentro
  de `geometria/`. Las rutas como `salida/` son relativas a esa carpeta.
- [ ] **0.6** `cargo build` compila sin errores. La primera vez tarda: descarga y compila openpatterson.

---

## Bloque A: herramientas

### A1. `exportar`: los triángulos de suelo

```
cargo run --release --bin exportar -- 1_1
```

```rust
let ruta = std::env::var("OPENPATTERSON_DISC").expect("define OPENPATTERSON_DISC");
let mut disco = disc::open_path(std::path::Path::new(&ruta)).expect("disco");

let nivel = game::nivel::cargar(&mut disco, "1_1").expect("nivel");
let esc = game::escenario::escenario(&nivel);   // sim::escenario::Escenario

for zona in &esc.zonas {
    // zona.vertices: Vec<[i16; 3]>   (x, y, z) en unidades del mundo
    // zona.normales: Vec<[i16; 3]>   normal en punto fijo 1.15 (32768 = 1.0)
    // zona.tris:     Vec<sim::escenario::Tri>
    //   tri.v: [u16; 3]   índices en zona.vertices
    //   tri.normal: u16   índice en zona.normales
    //   tri.d: i16        término independiente del plano
}
```

Datos útiles:
- **El eje Y apunta hacia abajo:** una `y` más pequeña significa más alto.
- **Un triángulo es suelo si** `zona.normales[tri.normal as usize][1] < 0`.
- **La ecuación del plano** de cada triángulo es `n.x·x + n.y·y + n.z·z + d·32768 = 0`, con `n` en 1.15.
  De ahí se despeja la `y` (la altura) en cualquier `(x, z)`.
- Las zonas pueden solaparse en x y z (por ejemplo, un puente sobre un camino): un mismo `(x, z)` puede
  tener varios suelos a distintas alturas.

- [ ] **A1.1** Exporta un JSON por nivel con, por zona, los vértices y los triángulos de suelo (índices
  + normal + `d`).
- [ ] **A1.2** Imprime un resumen: zonas y triángulos de suelo por zona.

### A2. `referencia`: lo que dice el motor

openpatterson tiene una función pública que hace todo el cálculo como el juego original:

```rust
use sim::fijo::{Fx, Vec3Fx};

// Un punto muy arriba (y muy negativa) para que encuentre el suelo más alto debajo de él.
let pos = Vec3Fx::new(Fx::ent(x), Fx::ent(-20000), Fx::ent(z));
match sim::suelo::suelo(&esc, pos) {
    Some(s) => { /* s.altura: i32 → altura del suelo en ese punto */ }
    None => { /* no hay suelo debajo */ }
}
```

> Las funciones internas del motor (`dentro`, `nclip`, en `crates/sim/src/suelo.rs` y
> `crates/sim/src/gte.rs`) son **privadas**: puedes leerlas para entender cómo lo hace el juego, pero tu
> implementación tiene que ser **propia**.

- [ ] **A2.1** Para una rejilla de puntos sobre el nivel (por ejemplo, cada 64 unidades dentro del
  rectángulo de cada zona), guarda `(x, z, altura del motor o null)` en `salida/referencia_1_1.json`.

---

## Bloque B: el algoritmo (lo que se presenta)

En `src/lib.rs`. **No uses nada de openpatterson aquí**: trabaja con tus propios tipos (puntos como
`[i64; 2]` o `[i64; 3]`). Usa `i64` para que los productos no se desborden.

- [ ] **B.1** `fn cruz(a, b, p) -> i64`: el producto cruz 2D de `(b - a)` y `(p - a)` en el plano
  `x-z`. Positivo, negativo o cero según de qué lado de `a→b` queda `p`.
- [ ] **B.2** `fn dentro(p, a, b, c) -> bool`: el punto está dentro (o en el borde) si los tres
  productos cruz **no tienen signos opuestos**. Tiene que funcionar con triángulos en **los dos
  sentidos de giro** (horario y antihorario).
- [ ] **B.3** Un descarte rápido por **caja delimitadora**: si `p` está fuera del rectángulo mínimo del
  triángulo, se descarta sin calcular productos cruz.
- [ ] **B.4** `fn altura(p, tri) -> i32`: la `y` del plano del triángulo en `(x, z)`, despejada de la
  ecuación del plano. Cuidado con los triángulos casi verticales (`n.y` cerca de 0).
- [ ] **B.5** `fn suelo_en(p, triangulos) -> Option<(indice, altura)>`: de todos los triángulos de suelo
  que contienen `p`, el más alto (la `y` más pequeña).
- [ ] **B.6** Tests (`cargo test`):
  - [ ] Un punto claramente dentro, uno claramente fuera, uno en un lado y uno en un vértice.
  - [ ] El mismo triángulo con los vértices en orden horario y antihorario da el mismo resultado.
  - [ ] Un triángulo degenerado (tres puntos en línea) no contiene ningún punto "dentro".
  - [ ] Una rampa: la altura en el centro es el promedio de los extremos.
  - [ ] Con datos reales (se salta si no hay `OPENPATTERSON_DISC`): sobre la rejilla de `referencia`,
    el **porcentaje de puntos donde tu altura coincide** con la del motor (±1). Debe ser muy alto.
  - [ ] Documenta en el test (o en un comentario) **por qué** difieren los que no coinciden. Algunas
    pistas: el juego original solo mira el vértice 0 para el mínimo de X en su descarte por caja; el
    motor elige entre varias zonas con sus propias reglas; los bordes compartidos entre triángulos.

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
>     // ... usa geometria::... (tu algoritmo) sobre los datos del juego
> }
> ```

---

## Bloque C: demo visual

La demo se abre con **doble clic** en `demo/index.html`: no necesita servidor ni instalar nada. Primero
generas el JSON con tu herramienta (bloque A) y luego lo cargas con el botón de la página.

`demo/index.html`: una sola página con `<canvas>` y JavaScript sin librerías. Carga el JSON con un
`<input type="file">`. La demo puede tener **su propia versión en JavaScript** de `cruz`, `dentro` y
`altura`, para que responda al ratón en tiempo real.

### Modo pizarra (para explicar la idea)

- [ ] **C.1** Un triángulo grande con **vértices que se pueden arrastrar** con el ratón.
- [ ] **C.2** Un punto que sigue al ratón. Cada lado del triángulo se colorea según el signo de su
  producto cruz con el punto (verde si es positivo, rojo si es negativo y amarillo si es 0), y los tres
  valores se ven en pantalla.
- [ ] **C.3** El triángulo se rellena cuando el punto está dentro. Se dibujan las flechas `a→b`, `b→c`
  y `c→a` para que se vea el sentido de giro.
- [ ] **C.4** Un botón que invierte el orden de los vértices, para mostrar que el resultado no cambia.

### Modo nivel (el caso real)

- [ ] **C.5** Carga el JSON de `exportar` y dibuja el suelo visto desde arriba (`x`, `z`). El color de
  cada triángulo indica su altura (claro = alto).
- [ ] **C.6** Al mover el ratón: se resalta el triángulo que hay debajo, se muestra su índice y la
  altura del suelo en ese punto.
- [ ] **C.7** Un contador de **cuántos triángulos se probaron**: sin descarte por caja (todos) y con
  descarte. Se ve cuánto trabajo ahorra.
- [ ] **C.8** Una vista lateral pequeña: un corte vertical bajo el cursor que muestra la altura del
  suelo.

---

## Bloque D: presentación

Guion sugerido (10-12 diapositivas):

1. El problema: un personaje caminando sobre un terreno de triángulos.
2. El producto cruz 2D: qué significa su signo (izquierda / derecha / alineado).
3. Prueba de orientación: dentro = mismo lado de los tres lados.
4. El sentido de giro y por qué se aceptan los dos.
5. Casos borde: puntos en un lado o en un vértice, triángulos degenerados.
6. Descarte por caja delimitadora: por qué ahorra trabajo.
7. De "qué triángulo" a "qué altura": la ecuación del plano.
8. Cómo lo hacía la PlayStation: `NCLIP`, la misma prueba en hardware.
9. Demo en vivo: modo pizarra y modo nivel.
10. Validación: tu versión contra la del motor, y por qué difieren los casos raros.
11. Complejidad: O(1) por triángulo; con descarte o con una rejilla espacial, solo se prueban unos
    pocos.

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
- [ ] `exportar` y `referencia` generan sus JSON para `1_1`.
- [ ] La demo funciona en los dos modos.
- [ ] Tu altura coincide con la del motor en la gran mayoría de los puntos, y explicas las diferencias.
- [ ] Puedes explicar, sin mirar el código, por qué el signo del producto cruz dice de qué lado queda
  un punto.

## Extras (opcionales)

- [ ] La versión con coordenadas baricéntricas, comparada con la de productos cruz.
- [ ] Usar la rejilla espacial de la zona (`zona.nodos`, un árbol que divide en X y Z) para probar solo
  los triángulos cercanos, y comparar cuántos se prueban.
- [ ] La intersección de un segmento con un triángulo (para saber si un disparo choca con una pared).

## Si te atascas

- Todos los puntos salen "fuera" → revisa que usas `x` y `z` (no `x` e `y`) y que solo tomas
  triángulos de suelo.
- Las alturas salen al revés → recuerda que Y apunta hacia abajo.
- Se desborda la multiplicación → usa `i64`.
- Falta algo en openpatterson → pídeselo a Pablo; no lo modifiques.
