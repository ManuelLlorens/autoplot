//! Respuestas conocidas y un resumen de todos los casos (`cargo test -- --nocapture`).
use autoplot::{expr::parse, study::study};

#[test]
fn resumen() {
    for l in include_str!("casos.txt").lines() {
        let t = std::time::Instant::now();
        let out = autoplot::plot_all(l.as_bytes(), b"estudio");
        match out {
            Err(e) => println!("{l}: ERROR {e}"),
            Ok(_) => {
                let raw = parse(l).unwrap();
                let s = study(autoplot::cases::without_abs(&raw).as_ref().unwrap_or(&raw)).unwrap();
                let dom: Vec<String> = s.domain.iter().map(|p| format!("{}{:.3},{:.3}{}", if p.ina { '[' } else { '(' }, p.a, p.b, if p.inb { ']' } else { ')' })).collect();
                let ex: Vec<String> = s.extrema.iter().map(|e| format!("{} ({}; {})", if e.0 == 1 { "M" } else { "m" }, e.1.x.s, e.1.y.s)).collect();
                let pi: Vec<String> = s.inflections.iter().map(|p| format!("({}; {})", p.x.s, p.y.s)).collect();
                let h: Vec<String> = s.horizontal.iter().map(|a| a.n.s.clone()).collect();
                let o: Vec<String> = s.oblique.iter().map(|a| format!("{}x+{}", a.m.s, a.n.s)).collect();
                let v: Vec<String> = s.vertical.iter().map(|v| format!("{:.3}", v.0)).collect();
                println!("{l}: D={dom:?} z={:?} av={v:?} ah={h:?} ao={o:?} ex={ex:?} pi={pi:?} sim={} T={:?} {} {:?}", s.zeros, s.symmetry, s.period, if s.complete { "" } else { "INCOMPLETO" }, t.elapsed());
            }
        }
    }
}

/// (fórmula, asíntotas horizontales, oblicuas, número de extremos, número de inflexiones)
#[test]
fn respuestas_conocidas() {
    let casos: [(&str, usize, usize, usize, usize); 14] = [
        ("x^3 - 3x", 0, 0, 2, 1),
        ("x^3/(x^2-1)", 0, 2, 2, 1),
        ("(x^2-1)/(x-1)", 0, 0, 0, 0),
        ("e^(-x)+1", 1, 0, 0, 0),
        ("1/(2+ln(x))", 1, 0, 0, 1),
        ("sqrt(x^2+1)", 0, 2, 1, 0),
        ("ln(1+e^x)", 1, 1, 0, 0),
        ("abs(x^2-4)", 0, 0, 3, 0),
        ("x^4 - 2x^2", 0, 0, 3, 2),
        ("x e^(-x)", 1, 0, 1, 1),
        ("sin(x)", 0, 0, 2, 2),
        ("x^x", 0, 0, 1, 0),
        ("cases: x^2+1 @ x<1 # 1 @ x=1 # 4/(x+1) @ x>1", 1, 0, 1, 0),
        ("cases: -x+3 @ x<3 # x-3 @ x>=3", 0, 0, 1, 0),
    ];
    for (f, h, o, e, i) in casos {
        let raw = parse(f).unwrap();
        let s = study(autoplot::cases::without_abs(&raw).as_ref().unwrap_or(&raw)).unwrap();
        assert_eq!((s.horizontal.len(), s.oblique.len(), s.extrema.len(), s.inflections.len()), (h, o, e, i), "{f}");
    }
}

#[test]
fn varias() {
    for (f, cortes, recintos) in [
        ("x^2\u{1}x+2", 2, 1),
        ("x^3\u{1}x", 3, 2),
        ("sqrt(x)\u{1}x", 2, 1),
        ("e^x\u{1}x+1", 1, 0),
        ("1/x\u{1}x", 2, 0),
        ("4-x^2\u{1}0", 2, 1),
        ("abs(x)\u{1}2-x^2", 2, 1),
        ("x^2+1\u{1}x^2", 0, 0),
        ("x e^(-x)\u{1}(4-x)/e^2", 1, 0),
    ] {
        let out = String::from_utf8(autoplot::plot_all(f.as_bytes(), b"areas").unwrap()).unwrap();
        let part = |k: &str| out[out.find(k).unwrap() + k.len()..].to_string();
        let c = part("\"crosses\":");
        let c = &c[..c.find("\"areas\"").unwrap()];
        let a = part("\"areas\":");
        let a = &a[..a.find("\"complete\"").unwrap()];
        println!("{f:?}: {c}");
        assert!(out.contains("\"complete\":true,\"xrange\""), "{f:?}");
        assert_eq!((c.matches("\"x\"").count(), a.matches('[').count().saturating_sub(1)), (cortes, recintos), "{f:?}");
    }
}

#[test]
fn derivada_simplificada() {
    let out = String::from_utf8(autoplot::plot_all(b"(x^2-1)/(x^2-3x+2)", b"estudio").unwrap()).unwrap();
    for t in ["\"d1\":\"-frac(3, (x - 2)^(2))\"", "\"d2\":\"frac(6, (x - 2)^(3))\""] {
        assert!(out.contains(t), "{}", &out[..400]);
    }
}

#[test]
fn ventana_a_mano_y_puntos_anadidos() {
    let run = |m: &str| String::from_utf8(autoplot::plot_all(b"x^2", m.as_bytes()).unwrap()).unwrap();
    assert!(run("x:-3:3 y:-1:9").contains("\"xrange\":[-3,3],\"yrange\":[-1,9]"));
    let out = run("p:20:5");
    let x = &out[out.find("\"xrange\":[").unwrap() + 10..];
    let hi: f64 = x[..x.find(']').unwrap()].split(',').nth(1).unwrap().parse().unwrap();
    assert!(hi > 20.0, "{hi}");
}

#[test]
fn cortes_tangentes_exactos() {
    let out = String::from_utf8(autoplot::plot_all("sin x\u{1}tan x".as_bytes(), b"estudio").unwrap()).unwrap();
    let c = &out[out.find("\"crosses\":").unwrap()..out.find("\"areas\"").unwrap()];
    assert!(c.contains("2 pi") && !c.contains("10^"), "{c}");
}
