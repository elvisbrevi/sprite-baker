<h1 align="center">Sprite Baker</h1>

<p align="center">
  <strong>Crea sprites 2D a partir de animaciones 3D.</strong><br>
  Elige el ángulo y el número de cuadros. Sprite Baker selecciona las poses y conserva el ritmo del clip.
</p>

<p align="center">
  <a href="assets/courier.png"><img src="docs/demos/courier-Run.gif" width="26%" alt="Courier corriendo en ocho cuadros. Abrir la hoja PNG"></a>
  <a href="docs/demos/rover-Jump.png"><img src="docs/demos/rover-Jump.gif" width="29%" alt="Rover saltando en ocho cuadros. Abrir la hoja PNG"></a>
  <a href="assets/fox.png"><img src="docs/demos/fox-Run.gif" width="29%" alt="Fox corriendo en ocho cuadros. Abrir la hoja PNG"></a>
  <br>
  <sub>Ocho cuadros por animación. Haz clic en cada GIF para abrir su hoja PNG.</sub>
</p>

<p align="center">
  <a href="#inicio-rápido">Inicio</a> ·
  <a href="#terminal-y-agentes">CLI y agentes</a> ·
  <a href="#modelos-de-ejemplo">Modelos</a> ·
  <a href="#formatos-de-salida">Formatos</a>
</p>

## El editor en acción

Reproduce la carrera de Courier, revisa las ocho poses en **Hoja** y activa **Fondo** para comprobar la transparencia antes de exportar. La cuadrícula solo aparece en el visor.

[![Demostración del editor GPUI. Courier corre, la vista cambia a una hoja de cuatro columnas, se exporta el PNG y se reproduce la carrera de Fox.](docs/demos/editor.gif)](docs/editor.png)

[Ver captura a tamaño completo](docs/editor.png) · [Abrir el PNG exportado](assets/courier.png) · [Ver el GIF de la carrera](docs/demos/courier-Run.gif)

## Inicio rápido

El editor está escrito en **Rust y GPUI**. Puedes reproducir y exportar los tres ejemplos incluidos sin instalar Blender. Para importar tus modelos o cambiar la captura, instala **Blender** y comprueba que `blender --version` funciona en la terminal.

Si tienes Rust estable y Cargo, abre la carpeta del repositorio y ejecuta el editor.

```sh
cargo run --locked
```

Si tienes el **paquete para Linux x86-64**, descomprímelo y ejecuta `./sprite-baker` dentro de la carpeta extraída.

<details>
<summary>Dependencias de Linux y ruta de Blender</summary>

Probado con Ubuntu 24.04, Rust 1.100 y Blender 5.3.1. El editor usa X11 o Wayland. Para compilar en Ubuntu, instala las bibliotecas que te falten.

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
  libxcb1-dev libfontconfig1-dev libfreetype-dev libwayland-dev libvulkan1
```

Si Blender está fuera de `PATH`, indica dónde está el ejecutable. Sprite Baker usa el intérprete de Python y NumPy que incluye Blender.

```sh
export BLENDER=/ruta/al/ejecutable/blender
cargo run --locked -- gui examples/fox.glb
```

Si el selector de archivos de Linux no está disponible, arrastra un modelo a la ventana o pega su ruta con <kbd>Ctrl</kbd> + <kbd>V</kbd>.

</details>

### Tu primera hoja de sprites

1. **Abre el modelo.** Elige un ejemplo o arrastra tu archivo. En **Animaciones**, selecciona el clip que quieres extraer.
2. **Encuadra la escena.** Prueba las vistas lateral, frontal, tres cuartos, isométrica o cenital. Ajusta el giro y la elevación. Activa **Centrar en X** si quieres que el personaje corra en el sitio sin perder la altura de los saltos.
3. **Elige las poses.** Indica la cantidad de cuadros. Usa **Poses clave** para captar los cambios de movimiento o **Uniforme** para tomar muestras a intervalos regulares. Desactiva **Bucle** para incluir la última pose de una acción.
4. **Revisa y exporta.** Elige el tamaño de celda, las columnas y el formato. Haz clic en la ruta inferior o arrastra una carpeta para elegir el destino. **Exportar** guarda las imágenes y el manifiesto JSON.

<details>
<summary>Atajos de teclado</summary>

| Acción | Teclas |
| --- | --- |
| Reproducir o pausar | <kbd>Espacio</kbd> |
| Cambiar de cuadro | <kbd>←</kbd> <kbd>→</kbd> |
| Cancelar la captura | <kbd>Esc</kbd> |
| Abrir modelo | <kbd>Ctrl</kbd> + <kbd>O</kbd> |
| Exportar | <kbd>Ctrl</kbd> + <kbd>S</kbd> |

</details>

## Terminal y agentes

> Extrae la carrera de Courier en ocho cuadros, en vista de tres cuartos. Guarda una hoja PNG de cuatro columnas y un GIF animado.

Instala la CLI con `cargo install --path . --locked --no-default-features`. Funciona sin servidor gráfico. Si ya tienes el paquete de Linux, sustituye `sprite-baker` por `./sprite-baker`. Para instalar también el editor con Cargo, omite `--no-default-features`.

```sh
sprite-baker inspect examples/courier.glb

sprite-baker bake examples/courier.glb --clip correr --frames 8 --columns 4 \
  --size 320 --yaw 32 --elevation 9 --format png,gif --out output/carrera
```

En `output/carrera/` encontrarás **courier-Run.png** (1280 × 640 px), **courier-Run.gif** y **courier-Run.json**. La hoja se lee de izquierda a derecha y de arriba abajo.

![Ocho poses de Courier en dos filas de cuatro celdas transparentes](assets/courier.png)

**¿Ya ajustaste la cámara en el editor?** Usa **Copiar comando CLI** para repetir la captura desde un shell POSIX. [AGENTS.md](AGENTS.md) explica cómo seleccionar el clip y verificar los archivos desde un agente de IA.

<details>
<summary>Cómo interpretar la respuesta JSON</summary>

`inspect` devuelve los clips, sus rangos y los FPS. Los nombres exactos tienen prioridad. El comando acepta equivalentes habituales como `correr` para `Run` o `salto` para `Jump`. Si hay varias coincidencias, usa el nombre exacto. Si omites `--clip`, se usa la primera entrada.

`bake` escribe el manifiesto en disco y en la salida estándar. El progreso y los errores van a `stderr`. Un error produce un código de salida distinto de cero. El manifiesto incluye la cámara, los archivos, las columnas, las filas y una entrada por cuadro. Esta es la primera de la carrera de Courier.

```json
{
  "x": 0, "y": 0, "w": 320, "h": 320,
  "source_frame": 1.0,
  "duration_ms": 122
}
```

Las coordenadas parten de la esquina superior izquierda de la hoja. La última fila puede tener celdas vacías. Los rectángulos describen la hoja incluso si solo pediste un GIF animado. Usa `duration_ms` para reproducir la secuencia con su ritmo original.

</details>

## Modelos de ejemplo

Puedes editar los tres modelos originales en Blender. Los clips con enlace abren los GIF de la portada.

| Modelo | Archivos 3D | Clips |
| --- | --- | --- |
| **Courier** | [GLB](examples/courier.glb) · [BLEND](examples/courier.blend) | [Run](docs/demos/courier-Run.gif), Jump, Idle |
| **Rover** | [GLB](examples/rover.glb) · [BLEND](examples/rover.blend) | Drive, [Jump](docs/demos/rover-Jump.gif), Idle |
| **Fox** | [GLB](examples/fox.glb) · [BLEND](examples/fox.blend) | [Run](docs/demos/fox-Run.gif), Idle |

<details>
<summary>Reproducir las capturas de Rover y Fox</summary>

```sh
sprite-baker bake examples/rover.glb --clip salto --frames 8 --columns 4 \
  --size 320 --yaw 42 --elevation 12 --format png,gif --out output/salto

sprite-baker bake examples/fox.glb --clip Run --frames 8 --columns 4 \
  --size 256 --yaw 18 --elevation 6 --format png,gif --out output/zorro
```

Para reproducir el salto una sola vez e incluir el aterrizaje final, añade `--once`. Para fijar la cadencia de una animación, por ejemplo a 8 FPS, añade `--fps 8`.

</details>

## Formatos de salida

Combina varios formatos en una sola captura con `--format png,gif,frames`.

| Opción | Resultado |
| --- | --- |
| `png` | Hoja RGBA con transparencia |
| `jpg` o `jpeg` | Hoja JPEG sobre fondo blanco |
| `webp` | Hoja WebP sin pérdida |
| `gif` | GIF animado con la duración de cada pose |
| `gif-sheet` | GIF estático con toda la hoja |
| `frames` | Un PNG transparente por cuadro |

GIF usa una paleta limitada, transparencia de un bit e intervalos de centésimas de segundo. Para conservar bordes semitransparentes, elige PNG o WebP.

> **Guarda cada variante en su propia carpeta.** El nombre base depende del modelo y del clip. Otra exportación con el mismo nombre reemplaza esos archivos. Para secuencias de PNG, consulta `files` en el JSON si la carpeta ya contenía una captura más larga.

## Referencia técnica

<details>
<summary>Selección de poses, cámara y límites</summary>

**Poses clave** (`--sampling adaptive`) evalúa una secuencia densa con subfotogramas. Proyecta 192 vértices de las mallas deformadas al plano de cámara y compara su movimiento con la interpolación entre los extremos. Divide los intervalos con mayor error y pondera su duración. Así puede detectar el punto más alto de un salto aunque la acción empiece y termine en la misma pose.

**Uniforme** (`--sampling uniform`) toma muestras equidistantes. Es útil si la topología cambia o si la animación afecta a los materiales sin mover la geometría.

La cámara ortográfica mantiene una escala común a partir de los límites de las poses analizadas. El giro de 0° mira desde −Y hacia +Y, con Z hacia arriba. Solo se renderizan los cuadros elegidos. En bucle se excluye el extremo final para evitar repetir la primera pose. Con `--once` se incluyen ambos extremos si hay al menos dos cuadros.

Usa `--start` y `--end` para recortar el rango en fotogramas de Blender. Para una pose fija prueba `--frames 1 --start 10`. Se admiten de 1 a 256 cuadros y celdas de 16 a 2048 px, hasta 64 megapíxeles de capturas. Aumentar `--samples` reduce el ruido de Cycles y alarga el renderizado. Consulta `sprite-baker bake --help` para ver todas las opciones.

</details>

<details>
<summary>Importación de modelos y compatibilidad</summary>

El puente de Blender admite GLB/glTF, BLEND, FBX, Alembic y USD/USDA/USDC/USDZ. OBJ, STL y PLY sirven para capturas estáticas. Para otros formatos, convierte el modelo a GLB o guárdalo como BLEND con su animación. Conserva las texturas y los archivos vinculados.

La compatibilidad depende de los importadores, los materiales y la estructura de las pistas. Se detectan pistas NLA, acciones activas, tomas FBX y acciones individuales compatibles con un único esqueleto. Si un clip combina varias pistas, física o restricciones, utiliza la línea de tiempo `@scene` de un BLEND con el rango deseado.

La captura encuadra las mallas visibles y aplica iluminación de estudio. Oculta los decorados que no deban aparecer. Los scripts de inicio automático se deshabilitan. Si tu rig depende de ellos, puede que necesites hornear la animación antes de exportar.

</details>

<details>
<summary>Desarrollo, pruebas y regeneración de ejemplos</summary>

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked -- --include-ignored
cargo test --locked --no-default-features -- --include-ignored
```

Los dos últimos comandos usan Blender para verificar dimensiones, transparencia, poses distintas y cantidad de cuadros de los GIF animados y estáticos.

Con Blender y la CLI instalados, ejecuta estas órdenes desde la raíz del proyecto para reemplazar los modelos de ejemplo y las vistas precalculadas del editor.

```sh
blender --background --factory-startup --python-exit-code 1 -P blender/examples.py
python3 blender/previews.py sprite-baker
```

</details>
