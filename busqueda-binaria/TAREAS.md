# Búsqueda binaria en la respuesta: ¿en qué fotograma divergieron?

**Responsable:** Pablo Ramírez
**Rama:** `busqueda-binaria`

## El problema

openpatterson es **determinista**: si se le dan las mismas entradas (los botones de cada fotograma),
la partida sale exactamente igual cada vez. Por eso se pueden **grabar** partidas: solo se guardan
las entradas y, al reproducirlas, se obtiene el mismo resultado.

Ahora tomamos una partida grabada y la **alteramos**: cambiamos la entrada de un solo momento (por
ejemplo, el jugador gira un poco más). A partir de ahí la partida se separa de la original. La
pregunta es:

> **¿Cuál es el primer fotograma en que las dos partidas dejan de coincidir?**

Se podría revisar fotograma por fotograma (búsqueda lineal), pero con **búsqueda binaria en la
respuesta** bastan unas 13 comprobaciones para 5.400 fotogramas. La clave es que el predicado
*"en el fotograma k todavía coinciden"* es **monótono**: verdadero hasta cierto punto y falso desde
ahí. Esta tarea también trata de **cómo garantizar** esa monotonía.

> Dato real: en la grabación `piloto_1_1` (5.400 fotogramas), si se cambia el giro del fotograma 2.160,
> las partidas coinciden hasta el 2.160 y difieren desde el 2.161. Al final, los jugadores están a
> miles de unidades de distancia.

## Reglas de tu carpeta

- **Trabaja solo dentro de `busqueda-binaria/`.** No modifiques el `README.md`, `juego/LEEME.md`, el `.gitignore`
  ni las carpetas de los demás. Si crees que algo común debería cambiar, díselo al grupo.
- **Trabaja en tu rama `busqueda-binaria`**, nunca directamente en `main`.
- **Entrega por pull request a `main`.** En la descripción, marca las tareas de este archivo que
  completaste. Otro integrante lo revisa antes de fusionarlo.
- **Antes de abrir el PR, revisa que solo cambiaste archivos de tu carpeta:**
  ```
  git diff --name-only main...HEAD
  ```
  Todas las rutas tienen que empezar por `busqueda-binaria/`.
- Puedes marcar las casillas `- [ ]` → `- [x]` de este archivo a medida que avances: es parte de tu
  carpeta.
- **No subas nada que salga del disco** (JSON exportados, grabaciones, imágenes del juego): va en
  `salida/`, que está ignorada.

---

## Lo que vas a entregar

```
busqueda-binaria/
├── Cargo.toml
├── src/
│   ├── lib.rs              ← el algoritmo (lo que se explica)
│   └── bin/
│       └── divergencia.rs  ← herramienta que genera las dos partidas
├── demo/
│   └── index.html          ← demo visual (HTML + canvas + JS)
├── presentacion/
└── salida/                 ← grabaciones y JSON generados (NO se sube)
```

---

## Bloque 0: preparación

- [x] **0.1** Crea el proyecto dentro de `busqueda-binaria/`: `cargo init --lib --name busqueda_binaria`.
- [x] **0.2** En `Cargo.toml`, pon `edition = "2024"` y añade las dependencias:
  ```toml
  [dependencies]
  disc = { git = "https://github.com/Tutuma-jar/openpatterson_rust", branch = "main" }
  game = { git = "https://github.com/Tutuma-jar/openpatterson_rust", branch = "main" }
  sim  = { git = "https://github.com/Tutuma-jar/openpatterson_rust", branch = "main" }
  serde = { version = "1", features = ["derive"] }
  serde_json = "1"
  ```
- [x] **0.3** Pon tu disco en `juego/` y define `OPENPATTERSON_DISC` (mira `juego/LEEME.md`).
- [x] **0.4** Copia la grabación `piloto_1_1.opgrab` a tu `salida/`. Si ejecutaste `preparar.ps1`, está
  en `../../openpatterson_rust/grabaciones/`; si no, descárgala de
  `https://github.com/Tutuma-jar/openpatterson_rust/tree/main/grabaciones`.
  Es una partida de 5.400 fotogramas (3 minutos) por el nivel `1_1`, con piloto automático, y recorre
  bastante mapa.
- [x] **0.5** Ejecuta **todos** los comandos (`cargo build`, `cargo run`, `cargo test`) desde dentro
  de `busqueda-binaria/`. Las rutas como `salida/` son relativas a esa carpeta.
- [x] **0.6** `cargo build` compila sin errores. La primera vez tarda: descarga y compila openpatterson.

---

## Bloque A: herramienta para generar las dos partidas

Un binario `src/bin/divergencia.rs` que se usa así:

```
cargo run --release --bin divergencia -- salida/piloto_1_1.opgrab --paso 2160
```

y escribe `salida/divergencia.json` con las dos trayectorias.

### Cómo funciona con openpatterson

```rust
use sim::grabacion::Grabacion;

let ruta = std::env::var("OPENPATTERSON_DISC").expect("define OPENPATTERSON_DISC");
let mut disco = disc::open_path(std::path::Path::new(&ruta)).expect("disco");

// 1. Cargar la grabación.
let bytes = std::fs::read("salida/piloto_1_1.opgrab").unwrap();
let original = Grabacion::from_bytes(&bytes).unwrap();
// original.arranque.nivel  → "1_1"
// original.comandos        → Vec<Vec<Comando>>: uno por fotograma y, dentro, uno por jugador

// 2. Copiarla y alterar la entrada del fotograma k.
let k = 2160;
let mut alterada = original.clone();
for p in k..k + 15 {                       // 15 fotogramas seguidos: la separación se ve mejor
    alterada.comandos[p][0].girar = 127;   // jugador 0 gira a la derecha a tope
}

// 3. Reproducir las dos. Cada una devuelve una Traza: una línea de texto por fotograma.
let a = game::partida::reproducir(&mut disco, &original).unwrap();
let b = game::partida::reproducir(&mut disco, &alterada).unwrap();
// a.lineas: Vec<String>

// La búsqueda lineal del motor, para comparar:
println!("{:?}", a.primera_diferencia(&b));   // Some(2161)
```

### Formato de cada línea de la traza

```
  2161 9EE440724FAC3BF7 | CD437EA1 01E40000 3FFBF88C 90F2A00 02AA0000 800000 0 8 24
  ^^^^ ^^^^^^^^^^^^^^^^   ^^^^^^^^ ^^^^^^^^ ^^^^^^^^
  paso huella (hash de     x        y        z          (después: giro, cabeceo, vida, arma…)
       todo el estado)
```

- La **línea 0** es el estado inicial; la línea `i` es el estado **después** del fotograma `i - 1`. Por
  eso, si alteras `comandos[k]`, la primera línea distinta es la `k + 1`.
- La **huella** es un hash (64 bits, hexadecimal) de **todo** el estado de la partida en ese fotograma.
  Es lo que vas a comparar.
- `x`, `y` y `z` están en hexadecimal y en punto fijo 16.16: se leen como `u32`, se convierten a `i32`
  y se desplazan 16 bits a la derecha para obtener unidades del mundo.
  ```rust
  let x = (u32::from_str_radix(campo, 16).unwrap() as i32) >> 16;
  ```
  Para dibujar desde arriba se usan `x` y `z`.
- El contorno del nivel, para el fondo de la demo, se saca igual que en Union Find:
  `game::nivel::cargar` → `game::escenario::escenario` → los triángulos de suelo de cada zona
  (`zona.normales[tri.normal as usize][1] < 0`), dibujando `x` y `z` de sus vértices.

### Tareas

- [x] **A.1** Lee los argumentos: ruta de la grabación, `--paso k` y, opcional, `--duracion n` (cuántos
  fotogramas se alteran, 15 por defecto).
- [x] **A.2** Genera la partida alterada y reproduce las dos. **Ojo:** si en esos fotogramas el
  jugador ya giraba a tope (`girar == 127`), poner 127 no cambia nada y las partidas no divergen. En ese
  caso usa `-127`. Comprueba siempre con `primera_diferencia` que la divergencia empieza en `k + 1`, y
  que `k + duración` no se pasa del número de fotogramas.
- [x] **A.3** Exporta un JSON con: `k`, las dos listas de posiciones `[x, z]`, las dos listas de
  huellas (como texto hexadecimal) y los triángulos de suelo del nivel para el fondo.
- [x] **A.4** Imprime por consola lo que dice `primera_diferencia` (la búsqueda lineal del motor), para
  comparar con tu resultado.

---

## Bloque B: el algoritmo (lo que se presenta)

En `src/lib.rs`. **No uses nada de openpatterson aquí**: trabaja con listas de huellas (`&[u64]`).

- [x] **B.1** Una búsqueda binaria genérica sobre un predicado monótono:
  ```rust
  /// Primer índice en [lo, hi) donde pred es falso (o hi si nunca lo es).
  /// Además, devuelve cuántas veces se llamó a pred.
  fn primer_falso(lo: usize, hi: usize, pred: impl FnMut(usize) -> bool) -> (usize, usize)
  ```
  Escríbela **a mano** (sin `partition_point`). El objetivo es explicar los invariantes de `lo` y `hi`.
- [x] **B.2** Una versión que, además, devuelva **la lista de pasos** `(lo, hi, mid, resultado)`. La
  demo la usa para animar.
- [x] **B.3** `fn encadenar(huellas: &[u64]) -> Vec<u64>`: **hash encadenado**,
  `h[i] = H(h[i-1], huella[i])`, con FNV-1a:
  ```rust
  let mut h: u64 = 0xcbf29ce484222325;
  for byte in huella.to_le_bytes() { h ^= byte as u64; h = h.wrapping_mul(0x100000001b3); }
  ```
  **Por qué hace falta:** comparando las huellas de cada fotograma por separado, el predicado podría no
  ser monótono. Si dos estados distintos vuelven a coincidir más adelante, la búsqueda binaria se
  equivoca. Con el hash encadenado, una vez que difieren, difieren para siempre.
- [x] **B.4** `fn primera_divergencia(a: &[u64], b: &[u64]) -> (Option<usize>, usize)`: encadena las
  dos listas y busca con `primer_falso`. Devuelve el fotograma y el número de comprobaciones.
- [x] **B.5** Tests (`cargo test`):
  - [x] Listas iguales → `None`.
  - [x] Distintas desde el índice 0, desde el último y desde uno del medio.
  - [x] El número de comprobaciones nunca pasa de ⌈log₂(n)⌉ + 1.
  - [x] **Caso sintético no monótono:** dos listas que difieren **solo** en el índice 300 (vuelven a
    coincidir después). Demuestra que la binaria sobre las huellas sueltas **falla** y que con
    `encadenar` **acierta**.
  - [x] Con datos reales (se salta si no hay `OPENPATTERSON_DISC`): sobre `piloto_1_1` con un valor de
    `k`, tu resultado coincide con `Traza::primera_diferencia`.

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
>     // ... usa busqueda_binaria::... (tu algoritmo) sobre los datos del juego
> }
> ```

---

## Bloque C: demo visual

La demo se abre con **doble clic** en `demo/index.html`: no necesita servidor ni instalar nada. Primero
generas el JSON con tu herramienta (bloque A) y luego lo cargas con el botón de la página.

`demo/index.html`: una sola página con `<canvas>` y JavaScript sin librerías. Carga el JSON con un
`<input type="file">`. La demo puede tener **su propia versión en JavaScript** de la búsqueda binaria y
del hash encadenado, para animar paso a paso.

- [x] **C.1** **Mapa desde arriba:** el suelo del nivel en gris y encima las dos trayectorias, la
  original en azul y la alterada en naranja. Se superponen en una sola línea hasta `k` y ahí se abren
  en dos.
- [x] **C.2** **Barra de tiempo** bajo el mapa, con todos los fotogramas de izquierda a derecha.
- [x] **C.3** Botón **"Buscar"** que anima la búsqueda binaria paso a paso:
  - Se marca el fotograma `mid` en la barra y su punto en **las dos** trayectorias del mapa.
  - Verde si coinciden, rojo si no.
  - La mitad descartada de la barra se oscurece.
  - El intervalo `[lo, hi)` se ve en todo momento.
- [x] **C.4** **Contador** de comprobaciones: búsqueda binaria contra búsqueda lineal, que necesitaría
  `k + 1`.
- [x] **C.5** Botones de pausa y paso a paso, y velocidad ajustable.

---

## Bloque D: presentación

Guion sugerido (10-12 diapositivas):

1. ¿Qué es una partida grabada y por qué se puede reproducir igual (determinismo)?
2. El problema: dos partidas que se separan. Imagen de las dos trayectorias.
3. Solución lineal: O(n).
4. "Búsqueda binaria en la respuesta": la respuesta es un fotograma y hay un predicado sobre ella.
5. Por qué hace falta la **monotonía** del predicado.
6. El contraejemplo: estados que vuelven a coincidir (el caso sintético del test, en una diapositiva).
7. El hash encadenado garantiza la monotonía.
8. El algoritmo: invariantes de `lo` y `hi`, y por qué termina.
9. Complejidad: O(log n) comprobaciones (13 contra 2.161).
10. Demo en vivo.
11. Cuándo vale la pena: cuando cada comprobación es cara (por ejemplo, simular hasta ese fotograma).
    Es la misma idea que `git bisect`.

- [x] **D.1** Diapositivas en `presentacion/`.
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

- [x] `cargo test` pasa, incluido el test del caso no monótono.
- [x] `divergencia` genera el JSON de `piloto_1_1`.
- [x] La demo muestra las dos trayectorias y anima la búsqueda hasta el fotograma correcto.
- [x] Tu resultado coincide con `Traza::primera_diferencia` del motor.
- [ ] Puedes explicar, sin mirar el código, por qué sin hash encadenado la binaria puede fallar.

## Extras (opcionales)

Para reforzar la explicación:

- [ ] Test con 1.000 casos aleatorios: el resultado de la binaria coincide con una búsqueda lineal.
- [ ] Test con datos reales sobre `piloto_1_1` con 5 valores de `k` distintos.
- [x] En la demo, un interruptor **"huella por fotograma / huella encadenada"** con un modo de datos
  sintéticos (el caso del test B.5): con huellas sueltas la búsqueda acaba en un fotograma equivocado
  y con encadenadas acierta.

Más allá de la tarea:

- [ ] Un campo en la demo para elegir `k` y regenerar el JSON en varios `k`, para compararlos.
- [ ] Usar otras grabaciones de `grabaciones/` (`piloto_2_1`, `piloto_5_1`…) en otros niveles.
- [ ] Contar el **coste real**: cuánto tarda simular hasta cada `mid`, comparado con simular todo.
- [x] **Demo de bugs gráficos** (`graficos` + `demo/graficos.html`): cada fotograma de la partida se dibuja
  con una versión correcta y con una con un bug (huecos cerca de la cámara, zonas que desaparecen en los
  bordes o un triángulo de menos por zona) y se marcan los fotogramas que se ven distintos. Las
  diferencias van y vienen, así que ahí no sirve la binaria sobre fotogramas; sí sirve dentro de un
  fotograma, para encontrar el primer polígono que falta con el hash encadenado de la lista de dibujo.

## Si te atascas

- Las trayectorias no se separan casi nada → el jugador puede estar contra una pared. Prueba con otro
  `k` o aumenta `--duracion`.
- `from_bytes` da error de versión → la grabación es de otra versión de openpatterson; descárgala otra
  vez de la misma rama que usas en `Cargo.toml`.
- La traza tiene una línea más que fotogramas → es correcto: la línea 0 es el estado inicial.
- Falta algo en openpatterson → pídeselo a Pablo; no lo modifiques.
