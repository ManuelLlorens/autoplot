#import "@preview/autoplot:0.4.0": *
#set page(height: auto, width: 17cm, margin: 1cm)
#set text(lang: "es")
#autoplot($x^3/(x^2-1)$, estudio: true)
#pagebreak()
#for f in ($x^3 - 3x$, $x e^(-x)$, $ln(x)/x$, $sqrt(x^2-4)$, $abs(x^2-4)$, $sin(x) + cos(x)$, $e^(1/x)$, $tan x$) [
  #f #autoplot(f, ancho: 70%, alto: 5cm)
]
#pagebreak()
#autoplot($f(x) = cases(x^2+1 & "si" x<1, 1 & "si" x=1, 4/(x+1) & "si" x>1)$, estudio: true)
#pagebreak()
#autoplot($cases(3^x & "si" x <= 1, 4-x & "si" 1<x<3, sqrt(x^2-8) & "si" x >= 3)$)
#autoplot($cases(ln(x) & ", si" x in (0, e], x + 1 & ", si" x in (e, +infinity))$)
#autoplot($abs(x^2-4)$, estudio: true)
