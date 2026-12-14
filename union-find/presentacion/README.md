# Presentación: Union Find, islas de suelo de un nivel

Diapositivas (12): https://claude.ai/artifact/83HzqusyK5YhgCGLDfuDGM

Se entregan como enlace y no como PDF porque la diapositiva 2 lleva una captura de la demo con
datos sacados del disco del juego, y nada que salga del disco se sube al repo.

## Guion

1. Portada
2. El problema: el suelo es una malla de triángulos
3. Modelado: triángulo = elemento, lado compartido = unión
4. La idea: un bosque de árboles (`find` y `union`)
5. La versión ingenua y su peor caso
6. Unión por rango
7. Compresión de caminos
8. Complejidad: O(α(n)) amortizado
9. Encontrar los lados compartidos con un `HashMap`
10. Demo en vivo
11. Resultados reales del nivel 1_1
12. ¿Por qué Union Find y no DFS/BFS?

## Demo en vivo

Desde `union-find/`:

1. `cargo run --release --bin exportar -- 1_1`
2. Abrir `demo/index.html` con doble clic.
3. Cargar `salida/1_1.json` y pulsar **Animar**.

Las capturas de respaldo están en `salida/capturas/`, que no se sube.
