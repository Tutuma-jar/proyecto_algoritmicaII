# geometria/

Esta carpeta es de **Mateo Díaz**, que en el proyecto de Algorítmica II (repo `proyecto_algoritmicaII`)
se encarga del algoritmo de **geometría computacional (punto en triángulo y altura del suelo)**.

- Lee primero `README.md` (en la raíz) y `geometria/TAREAS.md`: tienen el contexto y las tareas que hay que
  cumplir.
- Trabaja **únicamente** dentro de `geometria/` y en la rama `geometria`.
- No crees, modifiques ni borres nada en `union-find/` (de Fabiana), `busqueda-binaria/` (de Pablo) ni en los archivos comunes (`README.md`, `juego/`,
  `.gitignore`). Si algo común necesita cambiar, avisa en lugar de hacerlo.
- openpatterson se usa solo como dependencia de Cargo y nunca se modifica. Hay una copia clonada en
  `../../openpatterson_rust` (la crea `preparar.ps1`): úsala **solo para leer** el código del motor y
  sus grabaciones, nunca para editarla ni como dependencia `path`.
- Nada que salga del disco del juego se sube al repo: va en `geometria/salida/`, que está ignorada.
- Antes de cada commit, comprueba con `git diff --name-only main...HEAD` que todos los archivos están
  dentro de `geometria/`.
