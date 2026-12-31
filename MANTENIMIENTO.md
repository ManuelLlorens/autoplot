# Cómo publicar una versión nueva de autoplot

Hay tres destinos y los tres salen de este repositorio: el ámbito `mates` de typx, GitHub y Typst Universe.
Se edita **solo aquí**; la copia de typx se genera a partir de `paquete/`.

Las versiones publicadas no se modifican nunca: cada cambio, por pequeño que sea, es un número nuevo
(`0.4.0` → `0.4.1` los arreglos, `0.5.0` las novedades o los cambios que rompen algo).

## 1. Cambiar y probar

1. Cambia el código. Textos en `paquete/lang.typ` (una clave nueva va en los **nueve** idiomas), dibujo y
   opciones en `paquete/lib.typ`, cálculos en `src/`.
2. Sube el número en `paquete/typst.toml` y sustituye el anterior en `paquete/lib.typ`, `paquete/README.md`
   y `examples/demo.typ` (buscar `autoplot:0.4.0`).
3. Si has tocado `src/`:

   ```sh
   cargo test --release
   cargo build --release --target wasm32-unknown-unknown
   cp target/wasm32-unknown-unknown/release/autoplot.wasm paquete/
   ```

4. Toda opción nueva lleva en `paquete/README.md` (el manual, en inglés) un ejemplo seguido de su imagen
   `![descripción](docs/nombre.png)`, y su fila en la tabla de argumentos. Regenera las imágenes:

   ```sh
   python tools/gallery.py
   ```

   Míralas: el guion solo garantiza que compilan.
5. Compila con la versión nueva algún documento que ya la use, para ver que no cambia lo que no debe.

## 2. typx (ámbito mates)

Copia `paquete/` sin `docs/` a `plantillas-csmb/paquetes/mates/autoplot/<versión>/`. En la copia, cambia
`@preview/autoplot` por `@mates/autoplot` (en `lib.typ` y `README.md`) y quita las líneas de imagen del README.
Publica esa carpeta en el ámbito `mates` (conector typx de Claude, `publicar`, o desde typx).

Los documentos siguen con la versión anterior hasta que se actualizan en «Versiones de librerías y plantillas».
Recuerda que los textos siguen el idioma del documento: hace falta `#set text(lang: "es")`.

## 3. GitHub

```sh
git add -A
git commit -m "autoplot <versión>: qué cambia"
git tag v<versión>
git push --follow-tags
```

El repositorio es público: nada de documentos de alumnos, soluciones ni datos personales.

## 4. Typst Universe

Universe sirve cada versión desde `packages/preview/autoplot/<versión>/` del repositorio
[typst/packages](https://github.com/typst/packages). La página es el `README.md` de esa carpeta.

1. Comprueba el paquete (instalar una vez: `cargo install --git https://github.com/typst/package-check --locked`):

   ```sh
   python tools/universe.py          # copia paquete/ a ../typst-packages y pasa el comprobador
   ```

2. Con el comprobador sin errores:

   ```sh
   python tools/universe.py --enviar # además, crea la rama, sube a tu fork y abre el pull request
   ```

3. Espera la revisión en el pull request. Las correcciones que pidan se hacen aquí (punto 1) y se vuelve a
   ejecutar `--enviar` con el mismo número: actualiza el mismo pull request. Una vez aceptado, ese número ya no
   se toca.

Para corregir solo la página (una errata del README) también hace falta una versión nueva.
