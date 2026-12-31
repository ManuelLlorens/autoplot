//! Escribir un número como lo escribiría un alumno: fracción, raíz, múltiplo de π o de e. Si no, «aprox.».

/// Para dibujar solo la gráfica no hace falta buscar raíces, e ni logaritmos: esos textos no se enseñan.
pub static QUICK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Decimales con punto (en vez de coma) y «sin» (en vez de «sen»): lo decide el idioma del documento.
pub static POINT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static SIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn mark() -> &'static str {
    if POINT.load(std::sync::atomic::Ordering::Relaxed) { "." } else { "," }
}

#[derive(Clone, Debug)]
pub struct Num {
    pub v: f64,
    /// En matemáticas de Typst.
    pub s: String,
    pub exact: bool,
}

fn frac(n: i64, d: i64, unit: &str) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let n = n.abs();
    let top = match (n, unit) {
        (_, "") => n.to_string(),
        (1, u) => u.to_string(),
        (_, u) => format!("{n} {u}"),
    };
    if d == 1 {
        format!("{sign}{top}")
    } else {
        format!("{sign}frac({top}, {d})")
    }
}

fn ratio(v: f64, max_d: i64, tol: f64) -> Option<(i64, i64)> {
    (1..=max_d).find_map(|d| {
        let n = (v * d as f64).round();
        (n.abs() < 1e7 && (n / d as f64 - v).abs() <= tol * (1.0 + v.abs())).then_some((n as i64, d))
    })
}

pub fn decimal(v: f64) -> String {
    if v != 0.0 && (v.abs() >= 1e6 || v.abs() < 1e-3) {
        let k = v.abs().log10().floor();
        let m = format!("{:.2}", v / 10f64.powf(k)).replace('.', mark());
        return format!("\"{m}\" dot 10^({k})");
    }
    let t = format!("{v:.3}");
    let t = t.trim_end_matches('0').trim_end_matches('.').replace('.', mark());
    if let Some(r) = t.strip_prefix('-') {
        format!("-\"{r}\"")
    } else {
        format!("\"{t}\"")
    }
}

/// `tol`: precisión con la que se conoce el número.
pub fn show(v: f64, tol: f64) -> Num {
    let ok = |s: String| Num { v, s, exact: true };
    if v.abs() <= tol {
        return Num { v: 0.0, s: "0".into(), exact: true };
    }
    if let Some((n, d)) = ratio(v, 64, tol) {
        return ok(frac(n, d, ""));
    }
    use std::f64::consts::{E, PI};
    for (c, u) in [(PI, "pi"), (E, "e"), (E * E, "e^2")] {
        if let Some((n, d)) = ratio(v / c, 12, tol) {
            if n.abs() <= 36 && n != 0 {
                return ok(frac(n, d, u));
            }
        }
    }
    if QUICK.load(std::sync::atomic::Ordering::Relaxed) {
        return Num { v, s: decimal(v), exact: false };
    }
    for (k, u) in [(1i32, "e"), (2, "e^2"), (3, "e^3")] {
        if let Some((n, d)) = ratio(v * E.powi(k), 12, tol) {
            if n.abs() <= 36 && n != 0 {
                let s = if d == 1 { u.to_string() } else { format!("({d} {u})") };
                return ok(format!("{}frac({}, {s})", if n < 0 { "-" } else { "" }, n.abs()));
            }
        }
    }
    // (a + b √c) / d
    for d in 1..=12i64 {
        for c in [2i64, 3, 5, 6, 7, 10, 11, 13, 14, 15, 17, 19, 21, 22, 23, 29, 31, 33] {
            let r = (c as f64).sqrt();
            for b in (1..=12i64).flat_map(|b| [b, -b]) {
                let a = v * d as f64 - b as f64 * r;
                if a.abs() < 100.0 && (a - a.round()).abs() <= tol * d as f64 * (1.0 + v.abs()) {
                    let a = a.round() as i64;
                    let root = if b.abs() == 1 { format!("sqrt({c})") } else { format!("{} sqrt({c})", b.abs()) };
                    let (sign, top) = match (a, b > 0) {
                        (0, true) => ("", root),
                        (0, false) => ("-", root),
                        (a, true) => ("", format!("{a} + {root}")),
                        (a, false) => ("", format!("{a} - {root}")),
                    };
                    return ok(if d == 1 { format!("{sign}{top}") } else { format!("{sign}frac({top}, {d})") });
                }
            }
        }
    }
    // k · e^(p/q)
    for k in [1i64, -1, 2, -2, 3, -3] {
        if v / (k as f64) > 0.0 {
            if let Some((n, d)) = ratio((v / k as f64).ln(), 3, tol) {
                if n != 0 && n.abs() <= 6 {
                    let power = frac(n, d, "");
                    let c = match k { 1 => String::new(), -1 => "-".into(), k => format!("{k} ") };
                    return ok(format!("{c}e^({power})"));
                }
            }
        }
    }
    for k in 2..=12u32 {
        if let Some((n, d)) = ratio(v / (k as f64).ln(), 4, tol) {
            if n != 0 && n.abs() <= 12 {
                return ok(frac(n, d, &format!("ln {k}")));
            }
        }
    }
    Num { v, s: decimal(v), exact: false }
}
