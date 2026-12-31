# autoplot

La gráfica y el estudio de una función de `x`, sin dar rangos ni dominios.

```typst
#import "@mates/autoplot:0.3.2": *

#autoplot($x^3 / (x^2 - 1)$)
#autoplot($x e^(-x)$, estudio: true)
#autoplot($cases(x^2 & "si" x < 1, 2 - x & "si" x >= 1)$, rejilla: true)
```

- `estudio: true`: dominio, simetría, puntos de corte, asíntotas, monotonía y extremos, curvatura y puntos de inflexión, y la gráfica.
- `rejilla: true`: rejilla fina detrás de la gráfica.
- `ancho`, `alto`: tamaño de la gráfica.

Admite polinomios, racionales, raíces, exponenciales, logaritmos, trigonométricas, valores absolutos y funciones a trozos.

## Cuidado

- Contrasta el resultado antes de dárselo a los alumnos.
- Cuando no puede asegurar que esté completo, lo avisa en rojo.
- En las funciones oscilantes no periódicas solo estudia una ventana, y lo dice.
- No admite parámetros: la única letra variable es `x`.

## Varias gráficas (desde la 0.2.0)

```typ
#autoplot($x^2$, $x + 2$, areas: true)
```

Hasta cuatro funciones en los mismos ejes. La ventana abarca la de todas, los puntos de corte salen marcados
con sus coordenadas y `areas: true` rellena los recintos que encierran las gráficas dos a dos.
El área entre una función y el eje se consigue añadiendo `$0$`. `areas` no calcula el valor del área.
`datos(...)` devuelve ahora `funcs` (un estudio por función), `crosses` y los ejes comunes.

## Opciones (desde la 0.3.0)

Todo es opcional. Junto a las funciones se pueden pasar `punto`, `segmento`, `recta`, `vertical`, `horizontal`,
`vector`, `texto`, `franja` y `funcion` (trazo y nombre propios):

```typ
#import "@mates/autoplot:0.3.2": autoplot, punto, vector
#autoplot($x^2$, punto(1, 1, etiqueta: $P$), vector((1, 2)), ejes: "fuera", borde: true)
```

Parámetros: `x`, `y`, `paso-x`, `paso-y`, `ejes`, `nombres`, `borde`, `rejilla`, `numeros`, `fondo-numeros`,
`fondo-etiquetas`, `coordenadas`, `marcas`, `asintotas`, `trazo`, `colores`, `areas`, `leyenda`, `letra`.
Están descritos en los comentarios `///` de `lib.typ`.
