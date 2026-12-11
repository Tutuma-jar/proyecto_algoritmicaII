# Proyecto Algorítmica II: algoritmos sobre Medal of Honor (PS1)

## La idea

Vamos a explicar tres algoritmos del curso usando como ejemplo **un juego real**: *Medal of Honor*
(PlayStation, 1999). No buscamos problemas de libro inventados, sino preguntas que aparecen de verdad
cuando se estudia cómo está hecho un juego:

- ¿Qué partes del suelo de un nivel están conectadas entre sí?
- ¿En qué momento exacto dos ejecuciones de la misma partida empezaron a ser distintas?
- ¿Sobre qué triángulo del suelo está parado el personaje, y a qué altura?

Para sacar los datos del juego (la geometría de los niveles y las partidas grabadas) usamos
**[openpatterson](https://github.com/Tutuma-jar/openpatterson_rust)**, una reescritura del motor del
juego en Rust. Sabe leer el disco original, cargar los niveles y reproducir partidas grabadas fotograma
a fotograma.

**Lo importante es explicar el algoritmo.** La demo visual sirve para que la explicación se entienda;
no es un fin en sí misma. Cada integrante se encarga de un algoritmo completo:

1. **Herramientas:** un programa en Rust que usa openpatterson y exporta los datos que necesita.
2. **Algoritmo:** su propia implementación, con tests. Es lo que se presenta.
3. **Demo visual:** una página web (HTML + canvas) que muestra el algoritmo en acción sobre datos
   reales.
4. **Presentación:** las diapositivas para explicarlo.

## Algoritmos

| Pregunta del formulario | Algoritmo | Problema que resuelve | Carpeta | Responsable |
|---|---|---|---|---|
| Union Find / Segment Tree / Fenwick Tree | **Union Find** | Agrupar los triángulos del suelo de un nivel en "islas" conectadas, para encontrar zonas aisladas o inalcanzables. | [`union-find/`](union-find/TAREAS.md) | Fabiana Ávila |
| Búsqueda Binaria en la respuesta / Programación Dinámica | **Búsqueda binaria en la respuesta** | Dada una partida grabada y una versión alterada, encontrar el primer fotograma en que dejan de coincidir. | [`busqueda-binaria/`](busqueda-binaria/TAREAS.md) | Pablo Ramírez |
| Geometría Computacional / Grafos | **Geometría computacional** | Determinar sobre qué triángulo del suelo está un personaje (prueba de orientación con producto cruz) y a qué altura. | [`geometria/`](geometria/TAREAS.md) | Mateo Díaz |

Cada carpeta tiene un `TAREAS.md` con las tareas paso a paso de ese algoritmo.

## Integrantes

- Pablo Ramírez
- Mateo Díaz
- Fabiana Ávila

## Requisitos

- **Rust 1.85 o superior** ([rustup.rs](https://rustup.rs)). openpatterson usa la edición 2024.
- **Tu propia copia del disco** de *Medal of Honor (USA)* para PlayStation, en formato `.cue` + `.bin`.
  Mira [`juego/LEEME.md`](juego/LEEME.md).
- Un navegador moderno para las demos.

## Preparar el entorno (una sola vez)

Desde la raíz del repo, ejecuta el script de preparación:

```powershell
powershell -ExecutionPolicy Bypass -File .\preparar.ps1
```

o, en bash:

```bash
bash preparar.sh
```

El script hace tres cosas:
1. **Clona openpatterson al lado de este repo**, en `../openpatterson_rust`, o lo actualiza si ya
   estaba. Esa copia es **solo para leer** el código del motor y usar sus grabaciones: no la modifiques.
   Al clonarlo inicias sesión en GitHub, que es lo mismo que necesita Cargo para descargarlo.
2. Comprueba que tienes Rust.
3. Busca tu disco en `juego/` y te dice cómo definir `OPENPATTERSON_DISC`.

```
Proyectos/
├── openpatterson_rust/        ← lo clona preparar (solo lectura)
└── proyecto_algoritmicaII/    ← este repo
```

Puedes ejecutarlo de nuevo cuando quieras para actualizar openpatterson.

## Cómo se usa openpatterson

Ninguna carpeta copia código de openpatterson: se usa como **dependencia de Cargo** desde GitHub.
En el `Cargo.toml` de tu carpeta:

```toml
[dependencies]
disc = { git = "https://github.com/Tutuma-jar/openpatterson_rust", branch = "main" }
game = { git = "https://github.com/Tutuma-jar/openpatterson_rust", branch = "main" }
sim  = { git = "https://github.com/Tutuma-jar/openpatterson_rust", branch = "main" }
```

Ninguno de estos tres crates depende de la parte gráfica del motor (wgpu), así que compilan rápido.

**openpatterson es un repositorio privado.** Para que Cargo pueda descargarlo:
1. Pablo te tiene que dar acceso de lectura.
2. Tienes que haber iniciado sesión en Git con tu cuenta de GitHub. Por ejemplo, haz un `git clone`
   del repo una vez y acepta el inicio de sesión.
3. En tu carpeta, crea `.cargo/config.toml` con `[net]` y `git-fetch-with-cli = true`, para que Cargo
   use las credenciales de Git. Cada `TAREAS.md` lo explica en el bloque 0.
Antes de presentar, cambien `branch = "main"` por `rev = "<hash>"` con el commit que usaron, para que
nada cambie el día de la presentación.

Los crates que más se usan:

| Crate | Para qué |
|---|---|
| `disc` | Abrir la imagen del disco y leer sus archivos. |
| `game` | Cargar un nivel (`game::nivel`), construir su escenario de colisión (`game::escenario`) y reproducir partidas (`game::partida`). |
| `sim` | Los tipos de la simulación: zonas y triángulos (`sim::escenario`), grabaciones y trazas (`sim::grabacion`), comandos (`sim::comando`), punto fijo (`sim::fijo`). |

## Reglas

1. **Nada que salga del disco se sube al repositorio:** ni la imagen, ni niveles exportados, ni JSON
   generados a partir de él. Todo eso va en `juego/` o en `salida/`, que están en el `.gitignore`.
2. **Cada uno trabaja solo en su carpeta.** Ninguna carpeta depende de otra.
3. **openpatterson no se modifica.** Si te falta algo (por ejemplo, una función que es privada),
   pídeselo a Pablo.
4. **El algoritmo lo escribe cada uno.** Pueden leer el código del motor para entenderlo, pero la
   implementación que se presenta tiene que ser propia.

## Flujo de trabajo

1. Cada uno trabaja en su propia rama: `union-find`, `busqueda-binaria` o `geometria`.
2. Hagan commits pequeños y frecuentes. El historial es la prueba de lo que aportó cada uno.
3. Para entregar un avance, abran un **pull request a `main`** y marquen en la descripción las tareas
   del `TAREAS.md` que completaron.
4. Otro integrante revisa el PR antes de fusionarlo.

## Estructura

```
proyecto_algoritmicaII/
├── README.md
├── juego/              ← tu copia del disco (no se sube)
├── union-find/         ← proyecto Cargo + demo web
├── busqueda-binaria/   ← proyecto Cargo + demo web
└── geometria/          ← proyecto Cargo + demo web
```
