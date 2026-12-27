# Sprite Baker

Convierte un clip 3D en una animación 2D desde un editor Rust + GPUI o una terminal. Blender evalúa la animación y renderiza una cámara ortográfica con fondo transparente. Rust selecciona las poses, calcula los tiempos y compone los archivos.

![Sprite Baker con el clip Run de Courier](docs/editor.png)

## Empezar

En el paquete para Linux x86-64, descomprime los archivos y ejecuta `./sprite-baker`. Incluye el editor, la CLI y tres ejemplos precalculados. Para importar o volver a capturar necesitas **Blender**. Se ha probado con Blender 5.3.1 y Rust 1.100 en Ubuntu 24.04. El ejecutable incluye el puente Python y usa el intérprete y NumPy de Blender.

Para compilar desde el código fuente con Rust estable y Cargo, en Ubuntu instala las bibliotecas nativas si faltan.

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libfontconfig1-dev libfreetype-dev libwayland-dev libvulkan1
cargo run --locked
```

El editor usa X11 o Wayland en Linux. Si el sistema no dispone de un portal de archivos, arrastra el modelo a la ventana o pega la ruta con Ctrl+V. Puedes indicar otra instalación de Blender con la variable `BLENDER`.

```sh
export BLENDER=/ruta/al/ejecutable/blender
cargo run --locked -- gui examples/fox.glb
```

### Editor

1. Elige **Courier**, **Rover** o **Fox** para probar o usa **Abrir modelo**. Selecciona un clip en **Animaciones**.
2. Elige la cámara lateral, tres cuartos, frontal, isométrica o cenital. Ajusta el giro y la elevación si el modelo tiene otra orientación. El giro de 0° mira desde −Y hacia +Y, con Z hacia arriba.
3. Indica el número de cuadros y el método de selección. Desactiva **Bucle** para incluir la pose final. **Centrar en X** compensa el desplazamiento horizontal de la silueta sin eliminar los saltos. Los cambios de captura lanzan Blender en segundo plano. Esc cancela la vista pendiente.
4. Reproduce con espacio y recorre la secuencia con las flechas o haciendo clic en un cuadro. **Hoja** muestra la distribución final. **Fondo** cambia solo el visor.
5. Elige el formato, el tamaño de celda y las columnas. Haz clic en la ruta inferior o arrastra una carpeta para cambiar el destino. **Exportar** o Ctrl+S guarda la selección y el JSON. **Copiar comando CLI** copia la orden equivalente para un shell POSIX.

Cada combinación de modelo y clip usa el mismo nombre base. Exportar otra vez en la misma carpeta sustituye los archivos del mismo nombre. Usa carpetas separadas para distintas versiones. En las secuencias de PNG individuales, consulta la lista de archivos del JSON si la carpeta ya contenía una captura más larga.

### Terminal y agentes

Para instalar únicamente la CLI, sin las dependencias de escritorio ni un servidor gráfico, ejecuta `cargo install --path . --locked --no-default-features`. Para instalar ambas interfaces, omite `--no-default-features`. También puedes usar `cargo run --locked --no-default-features --` en lugar de `sprite-baker`. En el paquete descargado usa `./sprite-baker`.

```sh
sprite-baker inspect examples/courier.glb
sprite-baker bake examples/courier.glb --clip correr --frames 8 --columns 4 \
  --size 320 --yaw 32 --elevation 9 --format png,gif --out output/carrera

sprite-baker bake examples/rover.blend --clip salto --once --frames 7 \
  --size 192 --yaw 42 --elevation 12 --format png,frames --out output/salto

sprite-baker bake examples/fox.glb --clip Idle --sampling uniform \
  --frames 12 --fps 8 --format webp,gif --out output/reposo
```

`inspect` devuelve los nombres, los rangos y los FPS. `bake` escribe un manifiesto JSON en stdout y en disco. Los mensajes de avance y los errores van a stderr. Un error produce un código de salida distinto de cero. Los nombres exactos tienen prioridad. Se aceptan equivalentes habituales en español e inglés y se rechazan coincidencias ambiguas. Si omites `--clip` se usa la primera entrada de `inspect`.

El manifiesto contiene la cámara, los archivos, las columnas, las filas y, por cuadro, `x`, `y`, `w`, `h`, `source_frame` y `duration_ms`. El origen del atlas está arriba a la izquierda. El orden es de izquierda a derecha y de arriba abajo. La última fila puede tener celdas vacías. Los rectángulos describen el atlas incluso si solo se pidió un GIF animado.

| Valor de `--format` | Archivo |
| --- | --- |
| `png` | Hoja RGBA con transparencia |
| `jpg` o `jpeg` | Hoja sobre blanco |
| `webp` | Hoja WebP sin pérdida |
| `gif` | Animación con los tiempos de cada pose |
| `gif-sheet` | Hoja GIF de una sola imagen |
| `frames` | Un PNG transparente por cuadro |

GIF reduce los colores a una paleta y la transparencia a un bit. Los tiempos se redondean a centésimas de segundo. Con `--fps` puedes imponer una cadencia fija. Usa `--start` y `--end` para recortar el rango en fotogramas de Blender. Con `--frames 1 --start 10` puedes tomar una pose fija. Consulta `sprite-baker bake --help` para el resto de las opciones.

## Cómo se eligen las poses

- **Poses clave** (`adaptive`) evalúa una secuencia densa con subfotogramas. Proyecta 192 vértices de las mallas deformadas al plano de cámara y compara el movimiento real con la interpolación de los extremos. Divide los intervalos con mayor error y pondera también su duración para distribuir las capturas. Puede encontrar el punto más alto de un salto aunque el personaje empiece y termine en la misma pose.
- **Uniforme** (`uniform`) toma muestras equidistantes. Es útil para animaciones de materiales sin cambios geométricos o si la topología de la malla varía.
- La cámara se calcula una sola vez a partir de los límites de las poses analizadas. Solo se renderizan los cuadros elegidos. En un bucle se excluye el extremo final para evitar repetir la primera pose. Con `--once` se conservan ambos extremos si hay al menos dos cuadros.
- El límite es de 1 a 256 cuadros y 16 a 2048 píxeles por celda, hasta 64 megapíxeles de capturas. La CLI permite aumentar `--samples` para reducir el ruido de Cycles. El tiempo de captura depende de la complejidad del modelo, el equipo, la resolución y el número de muestras.

## Modelos y alcance

| Ejemplo original | Animaciones |
| --- | --- |
| [Courier](examples/courier.blend), robot humanoide | Run, Jump, Idle |
| [Rover](examples/rover.blend), vehículo todoterreno | Drive, Jump, Idle |
| [Fox](examples/fox.blend), zorro | Run, Idle |

Cada ejemplo también tiene una versión GLB en `examples/`. El importador admite GLB/glTF, BLEND, FBX, Alembic y USD/USDA/USDC/USDZ mediante los operadores de Blender. OBJ, STL y PLY sirven para capturas estáticas. Para otros formatos, convierte el modelo a GLB o guárdalo como BLEND con la animación incluida. Mantén las texturas y los archivos vinculados disponibles.

La compatibilidad depende de los importadores, los materiales y la estructura de las pistas. Se detectan pistas NLA, acciones activas, tomas FBX y acciones individuales compatibles con un único esqueleto. Para clips que dependen de varias pistas simultáneas, física o restricciones, utiliza la línea de tiempo `@scene` de un BLEND y el rango deseado. La captura encuadra todas las mallas visibles y aplica iluminación de estudio. Desactiva los decorados que no deban aparecer. Los scripts de inicio automático se deshabilitan. Los rigs que los necesitan pueden requerir hornear la animación antes de exportar.

## Desarrollo y verificación

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked -- --include-ignored
cargo test --locked --no-default-features -- --include-ignored
```

Los dos últimos comandos ejecutan las pruebas reales con Blender y verifican tamaños, transparencia, imágenes distintas y cantidad de cuadros de ambos tipos de GIF. Para regenerar los modelos y las vistas incluidas, desde la raíz del proyecto ejecuta lo siguiente con Blender y la CLI instalados. Esto reemplaza los ejemplos originales y sus vistas.

```sh
blender --background --factory-startup --python-exit-code 1 -P blender/examples.py
python3 blender/previews.py sprite-baker
```
