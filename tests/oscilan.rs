//! Funciones que oscilan sin ser periódicas: solo hay asíntota si la oscilación se apaga.
use autoplot::{expr::parse, study::study};

#[test]
fn asintotas_si_la_oscilacion_se_apaga() {
    for (f, h, o) in [
        ("sin(x)/x", vec!["0", "0"], vec![]),
        ("sin(x)/x + x", vec![], vec!["1 0", "1 0"]),
        ("sin(x)/x + 2x - 3", vec![], vec!["2 -3", "2 -3"]),
        ("1 + cos(x)/x^2", vec!["1", "1"], vec![]),
        ("e^(-x) sin(x)", vec!["0"], vec![]),
        ("sin(x) + x", vec![], vec![]),
        ("x sin(x)", vec![], vec![]),
        ("sin(x^0.5)", vec![], vec![]),
        ("sin(ln(x))", vec![], vec![]),
    ] {
        let s = study(&parse(f).unwrap()).unwrap();
        assert_eq!(s.horizontal.iter().map(|a| a.n.s.clone()).collect::<Vec<_>>(), h, "{f}");
        assert_eq!(s.oblique.iter().map(|a| format!("{} {}", a.m.s, a.n.s)).collect::<Vec<_>>(), o, "{f}");
    }
}
