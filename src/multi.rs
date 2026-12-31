//! Varias funciones en los mismos ejes: ventana común, puntos de corte y recintos entre curvas.

use crate::cases::breakpoints;
use crate::expr::{add, diff, int, mul, together, E};
use crate::num::eval;
use crate::plot::Window;
use crate::study::Study;
use crate::zeros::Finder;

/// Los trozos de una función: dónde vale cada expresión.
fn pieces(f: &E) -> Vec<(f64, f64, E)> {
    match f {
        E::Cases(v) => v.iter().map(|t| (t.a, t.b, t.e.clone())).collect(),
        o => vec![(f64::NEG_INFINITY, f64::INFINITY, o.clone())],
    }
}

/// Abscisas donde se cortan dos gráficas, buscadas en `range`.
pub fn crossings(f: &Study, g: &Study, range: (f64, f64), complete: &mut bool) -> Vec<f64> {
    let mut cand: Vec<f64> = Vec::new();
    for (a, b, p) in pieces(&f.f) {
        for (c, d, q) in pieces(&g.f) {
            let (lo, hi) = (a.max(c), b.min(d));
            if lo > hi {
                continue;
            }
            let h = together(&add(vec![p.clone(), mul(vec![int(-1), q])]));
            if h.has_x() {
                let smooth = f.vertical.is_empty() && g.vertical.is_empty() && [f, g].iter().all(|s| matches!(s.domain.as_slice(), [d] if d.a == f64::NEG_INFINITY && d.b == f64::INFINITY)) && !matches!(f.f, E::Cases(_)) && !matches!(g.f, E::Cases(_));
                let mut own = Finder::new(range);
                let mut found = own.zeros(&h);
                if !own.complete && smooth {
                    if let Some(z) = rolle(&h, range, 3) {
                        found = z;
                        own.complete = true;
                    }
                }
                *complete &= own.complete;
                cand.extend(found.into_iter().filter(|x| *x >= lo && *x <= hi));
            }
        }
    }
    // Los bordes de los dominios, donde una búsqueda por signos no llega (√x y x en el 0)
    cand.extend(f.domain.iter().chain(&g.domain).flat_map(|p| [p.a, p.b]).filter(|x| x.is_finite()));
    cand.retain(|x| {
        let (u, v) = (eval(&f.f, *x), eval(&g.f, *x));
        *x >= range.0 && *x <= range.1 && u.is_finite() && v.is_finite() && (u - v).abs() <= 1e-7 * (1.0 + u.abs())
    });
    // En una tangencia la raíz sale con pocas cifras (sen x y tan x en 2π): si al lado hay un múltiplo de π/12
    // o una fracción sencilla donde las dos coinciden de verdad, es esa
    for x in &mut cand {
        let gap = |t: f64| (eval(&f.f, t) - eval(&g.f, t)).abs();
        let step = std::f64::consts::PI / 12.0;
        for c in [(*x / step).round() * step, (*x * 12.0).round() / 12.0] {
            if (c - *x).abs() <= 1e-4 * (1.0 + x.abs()) && gap(c) <= 1e-12 * (1.0 + eval(&f.f, c).abs()) && gap(c) <= gap(*x) {
                *x = c;
                break;
            }
        }
    }
    cand.sort_by(f64::total_cmp);
    cand.dedup_by(|a, b| (*a - *b).abs() <= 1e-6 * (1.0 + b.abs()));
    cand
}

/// Todas las raíces de una función derivable en toda la recta, por Rolle: entre dos puntos críticos seguidos
/// es monótona. Sirve para las tangencias (raíces dobles o triples), que la búsqueda por intervalos no cierra.
fn rolle(h: &E, range: (f64, f64), depth: u8) -> Option<Vec<f64>> {
    let mut finder = Finder::new(range);
    let z = finder.zeros(h);
    if finder.complete {
        return Some(z);
    }
    if depth == 0 {
        return None;
    }
    let mut pts = rolle(&together(&diff(h)), range, depth - 1)?;
    pts.retain(|x| *x > range.0 && *x < range.1);
    pts.sort_by(f64::total_cmp);
    let zero = |x: f64| eval(h, x).abs() <= 1e-10;
    let mut out: Vec<f64> = pts.iter().copied().filter(|x| zero(*x)).collect();
    pts.insert(0, range.0);
    pts.push(range.1);
    for w in pts.windows(2) {
        let (mut a, mut b) = (w[0], w[1]);
        let (u, v) = (eval(h, a), eval(h, b));
        if zero(a) || zero(b) || !(u * v < 0.0) {
            continue;
        }
        for _ in 0..200 {
            let m = 0.5 * (a + b);
            if (eval(h, m) < 0.0) == (u < 0.0) {
                a = m;
            } else {
                b = m;
            }
        }
        out.push(0.5 * (a + b));
    }
    out.sort_by(f64::total_cmp);
    Some(out)
}

/// La ventana que abarca las de todas y los puntos de corte.
pub fn union(ws: &[Window], cuts: &[(f64, f64)]) -> Window {
    let mut w = Window { x: ws[0].x, y: ws[0].y };
    for o in &ws[1..] {
        w.x = (w.x.0.min(o.x.0), w.x.1.max(o.x.1));
        w.y = (w.y.0.min(o.y.0), w.y.1.max(o.y.1));
    }
    let (px, py) = ((w.x.1 - w.x.0) * 0.08, (w.y.1 - w.y.0) * 0.1);
    for (x, y) in cuts {
        w.x = (w.x.0.min(x - px), w.x.1.max(x + px));
        w.y = (w.y.0.min(y - py), w.y.1.max(y + py));
    }
    w
}

/// Los recintos encerrados entre dos cortes seguidos, como polígonos en fracciones de la ventana.
pub fn areas(f: &Study, g: &Study, cuts: &[f64], w: &Window) -> Vec<Vec<f64>> {
    let poles: Vec<f64> = f.vertical.iter().chain(&g.vertical).map(|v| v.0).collect();
    let mut out = Vec::new();
    for c in cuts.windows(2) {
        let (a, b) = (c[0], c[1]);
        if poles.iter().any(|p| *p > a && *p < b) {
            continue;
        }
        // Las uniones de las funciones a trozos se toman exactas, por los dos lados
        let mut xs: Vec<f64> = (0..=80).map(|i| a + (b - a) * i as f64 / 80.0).collect();
        let e = (b - a) * 1e-9;
        for j in breakpoints(&f.f).into_iter().chain(breakpoints(&g.f)).filter(|j| *j > a && *j < b) {
            xs.extend([j - e, j + e]);
        }
        xs.sort_by(f64::total_cmp);
        let ys: Vec<(f64, f64, f64)> = xs.iter().map(|x| (*x, eval(&f.f, *x), eval(&g.f, *x))).collect();
        if ys.iter().any(|p| !p.1.is_finite() || !p.2.is_finite()) || ys.iter().all(|p| (p.1 - p.2).abs() < 1e-9) {
            continue;
        }
        let u = |x: f64| (x - w.x.0) / (w.x.1 - w.x.0);
        let v = |y: f64| ((y - w.y.0) / (w.y.1 - w.y.0)).clamp(-1.0, 2.0);
        let mut path = Vec::new();
        path.extend(ys.iter().flat_map(|p| [u(p.0), v(p.1)]));
        path.extend(ys.iter().rev().flat_map(|p| [u(p.0), v(p.2)]));
        out.push(path);
    }
    out
}
