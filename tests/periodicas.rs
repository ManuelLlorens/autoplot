//! Funciones periódicas: la curva no puede atravesar una asíntota vertical al pasar de un periodo al siguiente.
use autoplot::{expr::parse, plot::{curves, Window}, study::study};

#[test]
fn las_ramas_no_se_unen_a_traves_de_la_asintota() {
    for f in ["tan(x)", "sin(x)/cos(x)", "1/tan(x)", "1/cos(x)", "1/sin(x)"] {
        let s = study(&parse(f).unwrap()).unwrap();
        for x in [(-3.14159265, 3.14159265), (-4.0, 4.0)] {
            let w = Window { x, y: (-6.0, 6.0) };
            for p in curves(&s, &w) {
                // Cada tramo: dos controles y el final. Ninguno salta de arriba a abajo del dibujo
                let ends: Vec<f64> = p.iter().skip(1).step_by(2).copied().skip(2).step_by(3).collect();
                let all: Vec<f64> = std::iter::once(p[1]).chain(ends).collect();
                assert!(all.windows(2).all(|v| (v[1] - v[0]).abs() < 1.0), "{f} en {x:?}");
            }
        }
    }
}
