# Validación contra el motor (nivel `1_1`)

Se compara nuestra `suelo_en` con `sim::suelo::suelo` de openpatterson sobre una rejilla de puntos
cada 64 unidades dentro del rectángulo de cada zona (`cargo run --release --bin referencia -- 1_1`
la guarda en `salida/referencia_1_1.json`; el test `tests/referencia.rs` hace la comparación).

| | Puntos |
|---|---|
| Rejilla (puntos únicos) | 187 134 |
| Sin suelo en ambos | 115 251 |
| Misma altura (±1) | 71 818 |
| **Coinciden** | **187 069 (99,97 %)** |
| Altura distinta | 15 |
| Solo el motor encuentra suelo | 50 |
| Solo el nuestro encuentra suelo | 0 |

## Por qué difieren los 65 puntos restantes

**Una sola causa: el motor trata los muros verticales como si fueran suelo.**

- Nosotros llamamos suelo a un triángulo con `n.y < 0` (mira hacia arriba), como pide `TAREAS.md`.
- El juego original solo **descarta** los que miran hacia abajo (`n.y > 0`). Un muro perfectamente
  vertical tiene `n.y = 0`, así que **pasa el filtro**.
- Visto desde arriba, un muro es un triángulo de área cero: sus tres vértices quedan alineados en
  `x-z`. Los tres productos cruz del motor (`nclip <= 0`) valen cero para cualquier punto de esa
  recta, así que acepta los puntos que caen sobre ella. Nuestro `dentro` rechaza los triángulos
  degenerados a propósito.
- La altura que devuelve el motor para ese muro es la `y` de su primer vértice (porque `|n.y|` es
  menor que `0x100`), la misma regla que usamos nosotros.

Efectos en la rejilla:

- **50 puntos «solo el motor»** (por ejemplo `x = -4962`, `z` de `-4867` a `-4419`): ahí no hay
  ningún suelo, pero la recta del muro pasa justo por el punto y el motor devuelve `-956`.
- **15 puntos «altura distinta»** (por ejemplo `(-4130, -7043)`: nosotros `-46`, el motor `-76`):
  hay suelo, pero un muro cuya primera `y` está más arriba (`-76 < -46`) gana al suelo real.

Las dos cosas pasan en una línea exacta de puntos, por eso la rejilla las agrupa en tiras.

## Pistas de `TAREAS.md` que se miraron

- *El descarte por caja del original solo mira v0 para el mínimo de X*: no explica estas
  diferencias. Ese descarte lo hace el motor más estricto, no más permisivo, y en esta rejilla no
  aparece ningún punto donde nosotros encontremos suelo y el motor no (0 casos).
- *El motor elige entre varias zonas*: los dos coinciden en elegir el suelo más alto
  (en el motor, el más cercano por debajo de un punto muy arriba). Las diferencias salen del muro,
  no de la elección entre zonas.
- *Bordes compartidos entre triángulos*: nuestro `dentro` incluye los bordes y los vértices, y el
  motor también (`<= 0`); en la rejilla no produjo ninguna discrepancia.

## Conclusión

Para el caso de uso del juego (el personaje camina sobre suelo) los dos algoritmos coinciden en el
99,97 % de los puntos. Las diferencias son una regla del original (los muros con `n.y = 0` cuentan
como candidatos) que nuestra versión deja fuera a propósito.
