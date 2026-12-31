//! El estudio de la función: dominio, cortes, signo, asíntotas, monotonía y curvatura.

use crate::cases::breakpoints;
use crate::exact::{show, Num};
use crate::expr::*;
use crate::num::{eval, range, Iv};
use crate::rat::R;
use crate::zeros::{to_ratio, Finder};
use std::f64::consts::PI;

const INF: f64 = f64::INFINITY;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Need {
    NonZero,
    NonNeg,
    Positive,
}

fn conditions(e: &E) -> Vec<(E, Need)> {
    let mut out: Vec<(E, Need)> = Vec::new();
    e.walk(&mut |t| match t {
        E::Pow(a, b) if a.has_x() || b.has_x() => match simplify(b).num() {
            Some(k) => {
                let even = k.d % 2 == 0;
                if a.has_x() {
                    if k.n < 0 && !even {
                        out.push(((**a).clone(), Need::NonZero));
                    }
                    if even {
                        out.push(((**a).clone(), if k.n < 0 { Need::Positive } else { Need::NonNeg }));
                    }
                }
            }
            None => {
                if **a != E::Euler && a.has_x() {
                    out.push(((**a).clone(), Need::Positive));
                }
            }
        },
        E::F(g, a) if a.has_x() => match g {
            Fun::Ln | Fun::Log(_) => out.push(((**a).clone(), Need::Positive)),
            Fun::Asin | Fun::Acos => {
                let h = add(vec![int(1), mul(vec![int(-1), raw_pow((**a).clone(), int(2))])]);
                out.push((h, Need::NonNeg));
            }
            Fun::Tan => out.push((f(Fun::Cos, (**a).clone()), Need::NonZero)),
            _ => {}
        },
        _ => {}
    });
    out
}

/// ¿Está x en el dominio? `edge`: x es una raíz de alguna condición, con su error de redondeo.
fn holds(conds: &[(E, Need)], x: f64, edge: bool) -> bool {
    conds.iter().all(|(g, need)| {
        let v = eval(g, x);
        let zero = v == 0.0 || (edge && v.abs() < 1e-8);
        match need {
            Need::NonZero => !v.is_nan() && !zero,
            Need::Positive => v > 0.0 && !zero,
            Need::NonNeg => v >= 0.0 || zero,
        }
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub a: f64,
    pub b: f64,
    pub ina: bool,
    pub inb: bool,
}

/// Puntos interiores de prueba de un intervalo, aunque no tenga fin.
pub fn samples(a: f64, b: f64) -> Vec<f64> {
    let fr = [0.5, 0.01, 0.1, 0.2, 0.3, 0.4, 0.6, 0.7, 0.8, 0.9, 0.99];
    if a.is_finite() && b.is_finite() {
        fr.iter().map(|t| a + (b - a) * t).collect()
    } else {
        let d = [1.0, 0.01, 0.1, 0.5, 2.0, 5.0, 10.0, 30.0, 100.0];
        if a.is_finite() {
            d.iter().map(|t| a + t).collect()
        } else if b.is_finite() {
            d.iter().map(|t| b - t).collect()
        } else {
            vec![0.5, -10.0, -3.0, -1.0, -0.1, 0.1, 1.0, 3.0, 10.0]
        }
    }
}

#[derive(Clone, Debug)]
pub struct Stretch {
    pub a: f64,
    pub b: f64,
    pub sign: i8,
}

#[derive(Clone, Debug)]
pub enum Lim {
    Inf(i8),
    Value(f64),
    None,
}

/// Límite a lo largo de una sucesión. Solo se usan los valores que los intervalos dan por fiables.
pub fn limit(e: &E, at: f64, side: i8) -> Lim {
    let xs: Vec<f64> = if at.is_finite() {
        let mut h: Vec<i32> = vec![2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        if at == 0.0 {
            h.extend([16, 24, 32, 64, 128, 256]);
        }
        h.iter().map(|k| at + side as f64 * 10f64.powi(-k) * (1.0 + at.abs())).collect()
    } else {
        let near = [10.0, 20.0, 40.0, 80.0, 160.0, 320.0, 640.0];
        let far = [3, 4, 5, 6, 7, 8, 12, 16, 24, 32, 64, 128, 256].iter().map(|k| 10f64.powi(*k));
        near.into_iter().chain(far).map(|x| at.signum() * x).collect()
    };
    let mut v: Vec<f64> = Vec::new();
    for x in xs {
        let y = eval(e, x);
        if y.is_nan() {
            continue;
        }
        if y.is_infinite() {
            let settled = v.len() >= 3 && {
                let (p, q, r) = (v[v.len() - 3], v[v.len() - 2], v[v.len() - 1]);
                (r - q).abs() <= (q - p).abs() * 0.75 || (r - q).abs() <= 1e-9 * (1.0 + r.abs())
            };
            if settled {
                break;
            }
            return Lim::Inf(if y > 0.0 { 1 } else { -1 });
        }
        let Some(r) = range(e, Iv { lo: x, hi: x }) else { continue };
        if r.hi - r.lo > 1e-6 * (1.0 + y.abs()) && r.hi - r.lo > 1e-9 {
            break;
        }
        v.push(y);
    }
    let n = v.len();
    if n < 3 {
        return Lim::None;
    }
    let (p, q, r) = (v[n - 3], v[n - 2], v[n - 1]);
    let (d1, d2) = (q - p, r - q);
    if r.abs() > 1e4 && r.abs() > q.abs() * 1.2 && q.abs() > p.abs() {
        return Lim::Inf(if r > 0.0 { 1 } else { -1 });
    }
    if d2.abs() <= 1e-9 * (1.0 + r.abs()) {
        return Lim::Value(r);
    }
    // Crece sin frenar: logaritmos
    if d2.abs() >= d1.abs() * 0.95 && d1 * d2 > 0.0 && r.abs() > q.abs() && r.abs() > 8.0 {
        return Lim::Inf(if r > 0.0 { 1 } else { -1 });
    }
    if d2.abs() < d1.abs() * 0.75 {
        // Aceleración de Aitken, repetida mientras mejore: la convergencia logarítmica es muy lenta
        let mut seq: Vec<f64> = v[n.saturating_sub(7)..].to_vec();
        let mut a = r - d2 * d2 / (d2 - d1);
        while seq.len() >= 3 {
            seq = seq
                .windows(3)
                .map(|w| {
                    let (e1, e2) = (w[1] - w[0], w[2] - w[1]);
                    if (e2 - e1).abs() > 1e-300 { w[2] - e2 * e2 / (e2 - e1) } else { w[2] }
                })
                .collect();
            let last = *seq.last().unwrap();
            if !last.is_finite() || (last - a).abs() > d2.abs() {
                break;
            }
            a = last;
        }
        if a.is_finite() {
            return Lim::Value(if a.abs() < 1e-6 || a.abs() < 0.03 * r.abs() { 0.0 } else { a });
        }
    }
    Lim::None
}

pub struct Asym {
    pub side: i8,
    pub m: Num,
    pub n: Num,
}

pub struct Point {
    pub x: Num,
    pub y: Num,
}

pub struct Study {
    pub f: E,
    pub d1: E,
    pub d2: E,
    pub domain: Vec<Piece>,
    pub period: Option<f64>,
    /// La función oscila sin ser periódica: solo se estudia una ventana.
    pub window_only: Option<(f64, f64)>,
    pub symmetry: i8,
    pub zeros: Vec<f64>,
    pub zero_pieces: Vec<(f64, f64)>,
    pub ycut: Option<f64>,
    pub sign: Vec<Stretch>,
    pub vertical: Vec<(f64, Lim, Lim)>,
    pub holes: Vec<(f64, f64)>,
    pub ends: Vec<(f64, f64, bool)>,
    pub horizontal: Vec<Asym>,
    pub oblique: Vec<Asym>,
    pub at_inf: Vec<(i8, Lim)>,
    pub mono: Vec<Stretch>,
    pub extrema: Vec<(i8, Point)>,
    pub curv: Vec<Stretch>,
    pub inflections: Vec<Point>,
    pub complete: bool,
}

fn has_trig(e: &E) -> bool {
    let mut t = false;
    e.walk(&mut |x| {
        if matches!(x, E::F(Fun::Sin | Fun::Cos | Fun::Tan, a) if a.has_x()) {
            t = true;
        }
    });
    t
}

fn find_period(e: &E) -> Option<f64> {
    if !has_trig(e) {
        return None;
    }
    let mut base: Vec<f64> = Vec::new();
    e.walk(&mut |x| {
        if let E::F(Fun::Sin | Fun::Cos | Fun::Tan, a) = x {
            let m = eval(&diff(&simplify(a)), 0.37).abs();
            if m > 0.0 && m.is_finite() {
                base.push(2.0 * PI / m);
            }
        }
    });
    let top = base.iter().cloned().fold(0.0, f64::max);
    let repeats = |t: f64| {
        let mut seen = 0;
        for i in 0..40 {
            let x = -7.3 + i as f64 * 0.377;
            let (a, b) = (eval(e, x), eval(e, x + t));
            if a.is_nan() != b.is_nan() {
                return false;
            }
            if !a.is_nan() {
                if (a - b).abs() > 1e-6 * (1.0 + a.abs()) {
                    return false;
                }
                seen += 1;
            }
        }
        seen > 3
    };
    let t = (1..=12).map(|k| top * k as f64).find(|t| repeats(*t))?;
    Some((2..=8).rev().map(|k| t / k as f64).find(|s| repeats(*s)).unwrap_or(t))
}

fn sign_of(v: f64) -> i8 {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

/// Parte el dominio por los puntos de corte y da el signo de cada trozo, comprobándolo en varios puntos.
fn partition(h: &E, domain: &[Piece], cuts: &[f64], complete: &mut bool) -> Vec<Stretch> {
    let mut out = Vec::new();
    for p in domain {
        let mut xs = vec![p.a];
        xs.extend(cuts.iter().copied().filter(|c| *c > p.a + 1e-9 && *c < p.b - 1e-9));
        xs.push(p.b);
        for w in xs.windows(2) {
            if w[1] <= w[0] {
                continue;
            }
            let signs: Vec<i8> = samples(w[0], w[1]).iter().map(|x| eval(h, *x)).filter(|v| v.is_finite()).map(sign_of).collect();
            let main = signs.iter().copied().find(|s| *s != 0).unwrap_or(0);
            if signs.iter().any(|s| *s != 0 && *s != main) {
                *complete = false;
            }
            out.push(Stretch { a: w[0], b: w[1], sign: main });
        }
    }
    out
}

/// Puntos donde cambia el signo entre dos trozos seguidos y la función es continua.
fn turns(f: &E, stretches: &[Stretch], periodic: bool) -> Vec<(i8, f64, f64)> {
    let mut pairs: Vec<(&Stretch, &Stretch, f64)> =
        stretches.windows(2).filter(|w| (w[1].a - w[0].b).abs() <= 1e-12).map(|w| (&w[0], &w[1], w[0].b)).collect();
    if let (true, Some(first), Some(last)) = (periodic, stretches.first(), stretches.last()) {
        if stretches.len() > 1 && first.a == 0.0 {
            pairs.insert(0, (last, first, 0.0));
        }
    }
    let mut out = Vec::new();
    for (l, r, c) in pairs {
        if l.sign * r.sign != -1 {
            continue;
        }
        let y = eval(f, c);
        let near = |s: f64| eval(f, c + s * 1e-7 * (1.0 + c.abs()));
        if y.is_finite() && (near(1.0) - y).abs() < 1e-2 && (near(-1.0) - y).abs() < 1e-2 {
            out.push((l.sign, c, y));
        }
    }
    out
}

/// En un pico (pendientes laterales finitas y distintas) no hay punto de inflexión.
fn corner(d1: &E, c: f64) -> bool {
    let h = 1e-7 * (1.0 + c.abs());
    let (a, b) = (eval(d1, c - h), eval(d1, c + h));
    a.abs() < 1e3 && b.abs() < 1e3 && (a - b).abs() > 1e-3
}

fn branch_conditions(e: &E) -> Vec<(E, Need)> {
    match e {
        E::Cases(v) => v.iter().flat_map(|t| conditions(&t.e)).collect(),
        _ => conditions(e),
    }
}

pub fn study(raw: &E) -> Result<Study, String> {
    let fx = simplify(raw);
    // Cada trozo tiene sus propias condiciones
    let groups: Vec<Vec<(E, Need)>> = match raw {
        E::Cases(v) => v.iter().map(|t| conditions(&t.e)).collect(),
        _ => vec![conditions(raw)],
    };
    let conds: Vec<(E, Need)> = groups.concat();
    let defined = |x: f64, edge: bool| match raw {
        E::Cases(v) => v.iter().position(|t| t.has(x)).map_or(false, |i| holds(&groups[i], x, edge)),
        _ => holds(&groups[0], x, edge),
    };
    let joints = breakpoints(&fx);
    let period = find_period(&fx);
    let window_only = (has_trig(&fx) && period.is_none()).then_some((-4.0 * PI, 4.0 * PI));
    let search = match (period, window_only) {
        (Some(t), _) => (0.0, t),
        (_, Some(w)) => w,
        _ => (-200.0, 200.0),
    };
    let mut finder = Finder::new(search);
    let inside = |x: f64| period.is_none() && window_only.is_none() || x >= search.0 - 1e-9 && x <= search.1 + 1e-9;

    // Dominio
    let mut cand: Vec<f64> = Vec::new();
    for (g, _) in &conds {
        cand.extend(finder.zeros(&simplify(g)).into_iter().filter(|x| inside(*x)));
    }
    cand.extend(joints.iter().copied());
    cand.sort_by(f64::total_cmp);
    cand.dedup_by(|a, b| (*a - *b).abs() <= 1e-8 * (1.0 + b.abs()));
    let (lo, hi) = if period.is_some() || window_only.is_some() { search } else { (-INF, INF) };
    let mut xs = vec![lo];
    xs.extend(cand.iter().copied().filter(|c| *c > lo && *c < hi));
    xs.push(hi);
    let mut domain: Vec<Piece> = Vec::new();
    for w in xs.windows(2) {
        let (a, b) = (w[0], w[1]);
        let tests: Vec<bool> = samples(a, b).iter().map(|x| defined(*x, false)).collect();
        if tests.iter().any(|t| *t != tests[0]) {
            finder.complete = false;
        }
        if !tests[0] {
            continue;
        }
        let ina = a.is_finite() && defined(a, true);
        let inb = b.is_finite() && defined(b, true);
        match domain.last_mut() {
            Some(p) if p.b == a && ina => {
                p.b = b;
                p.inb = inb;
            }
            _ => domain.push(Piece { a, b, ina, inb }),
        }
    }
    // Puntos sueltos («x = 1») entre dos trozos abiertos
    for c in &joints {
        if defined(*c, true) && !domain.iter().any(|p| *c >= p.a && *c <= p.b) {
            domain.push(Piece { a: *c, b: *c, ina: true, inb: true });
        }
    }
    domain.sort_by(|p, q| p.a.total_cmp(&q.a));
    if domain.is_empty() {
        return Err("the function is not defined on any interval".into());
    }
    let in_domain = |x: f64| domain.iter().any(|p| (x > p.a && x < p.b) || (p.ina && x == p.a) || (p.inb && x == p.b));

    let d1 = together(&diff(&fx));
    let d2 = together(&diff(&d1));
    let mut complete = true;

    // Cortes y signo
    let zero_all = fx.num().map_or(false, |r| r.n == 0);
    let tf = together(&fx);
    let mut zeros: Vec<f64> = finder
        .zeros(&tf)
        .into_iter()
        .filter(|x| inside(*x) && defined(*x, true) && eval(&fx, *x).abs() < 1e-6 || (domain.iter().any(|p| (p.ina && (p.a - x).abs() < 1e-9) || (p.inb && (p.b - x).abs() < 1e-9))))
        .collect();
    zeros.retain(|x| {
        let v = eval(&fx, *x);
        v.abs() < 1e-6 || v.is_nan() && domain.iter().any(|p| (p.ina && (p.a - x).abs() < 1e-9) || (p.inb && (p.b - x).abs() < 1e-9))
    });
    if period.is_some() {
        zeros.retain(|x| (x - search.1).abs() > 1e-7);
    }
    let ycut = (in_domain(0.0) || defined(0.0, false)).then(|| eval(&fx, 0.0)).filter(|v| v.is_finite());
    let mut sign_cuts = zeros.clone();
    sign_cuts.extend(joints.iter().copied());
    sign_cuts.sort_by(f64::total_cmp);
    let sign = partition(&fx, &domain, &sign_cuts, &mut complete);
    let zero_pieces: Vec<(f64, f64)> = sign.iter().filter(|s| s.sign == 0 && !zero_all).map(|s| (s.a, s.b)).collect();

    // Bordes del dominio: asíntotas verticales, agujeros y extremos
    let mut vertical = Vec::new();
    let mut holes = Vec::new();
    let mut ends = Vec::new();
    let mut edges: Vec<f64> = domain.iter().flat_map(|p| [p.a, p.b]).filter(|x| x.is_finite()).collect();
    if window_only.is_some() || period.is_some() {
        // Los bordes de la ventana no son bordes del dominio
        edges.retain(|x| ((x - search.0).abs() > 1e-9 && (x - search.1).abs() > 1e-9) || !defined(*x, true));
    }
    if period.is_some() && edges.iter().any(|x| (x - search.0).abs() <= 1e-9) {
        edges.retain(|x| (x - search.1).abs() > 1e-9);
    }
    edges.extend(joints.iter().copied());
    edges.sort_by(f64::total_cmp);
    edges.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    for c in edges {
        let left = domain.iter().any(|p| p.a < c - 1e-9 && p.b >= c - 1e-9);
        let right = domain.iter().any(|p| p.b > c + 1e-9 && p.a <= c + 1e-9);
        let l = if left { limit(&fx, c, -1) } else { Lim::None };
        let r = if right { limit(&fx, c, 1) } else { Lim::None };
        let included = defined(c, true) || domain.iter().any(|p| (p.ina && (p.a - c).abs() < 1e-9) || (p.inb && (p.b - c).abs() < 1e-9));
        let fc = included.then(|| eval(&fx, c)).map(|y| if y.is_nan() { 0.0 } else { y });
        if matches!(l, Lim::Inf(_)) || matches!(r, Lim::Inf(_)) {
            vertical.push((c, l.clone(), r.clone()));
        }
        let meets = |v: &Lim| matches!((v, fc), (Lim::Value(a), Some(b)) if (a - b).abs() < 1e-5);
        match (&l, &r) {
            (Lim::Value(a), Lim::Value(b)) if (a - b).abs() < 1e-5 && fc.is_none() => holes.push((c, *a)),
            _ if meets(&l) && meets(&r) => {}
            _ => {
                for v in [&l, &r] {
                    if let Lim::Value(y) = v {
                        if !meets(v) {
                            ends.push((c, *y, false));
                        }
                    }
                }
                // El valor en el propio punto: extremo del dominio o salto
                if let Some(y) = fc {
                    ends.push((c, y, true));
                }
            }
        }
        for (side, v) in [(left, &l), (right, &r)] {
            if side && matches!(v, Lim::None) {
                complete = false;
            }
        }
    }

    // En el infinito
    let mut horizontal = Vec::new();
    let mut oblique = Vec::new();
    let mut at_inf = Vec::new();
    let is_line = |side: f64, m: f64, n: f64| {
        [3.7, 7.1, 37.0, 113.0].iter().all(|t| {
            let x = side * t;
            let y = eval(&fx, x);
            (y - (m * x + n)).abs() <= 4e-15 * y.abs()
        })
    };
    if period.is_none() && window_only.is_none() {
        for side in [-1i8, 1] {
            let unbounded = domain.iter().any(|p| if side < 0 { p.a == -INF } else { p.b == INF });
            if !unbounded {
                continue;
            }
            let at = side as f64 * INF;
            let l = limit(&fx, at, side);
            match l {
                Lim::Value(v) => {
                    if !is_line(side as f64, 0.0, v) {
                        // Convergencia muy lenta: un entero casi exacto es ese entero
                        let v = if (v - v.round()).abs() < 5e-5 { v.round() } else { v };
                        horizontal.push(Asym { side, m: show(0.0, 1e-9), n: show(v, 1e-7) });
                    }
                }
                // Una recta no tiene asíntotas (con pendiente irracional, el redondeo confundía el límite)
                Lim::Inf(_) if together(&diff(&together(&diff(&fx)))).num().is_some_and(|k| k.n == 0) => {}
                Lim::Inf(_) => {
                    match slant(&fx, side) {
                        Ok(a) => oblique.extend(a.filter(|a| !is_line(side as f64, a.m.v, a.n.v))),
                        Err(()) => complete = false,
                    }
                }
                Lim::None => complete = false,
            }
            at_inf.push((side, l));
        }
    }

    // Si oscila sin ser periódica, `limit` no sirve: se exige que la oscilación se apague
    if window_only.is_some() {
        for side in [-1i8, 1] {
            let far = side as f64 * INF;
            if !domain.iter().any(|p| if side < 0 { p.a == -search.1 || p.a == search.0 } else { p.b == search.1 }) || !defined(side as f64 * 1e5, false) {
                continue;
            }
            if let Some(v) = settle(&fx, side) {
                horizontal.push(Asym { side, m: show(0.0, 1e-9), n: show(v, 1e-6) });
                at_inf.push((side, Lim::Value(v)));
            } else if let Some(m) = settle(&mul(vec![fx.clone(), pow(E::X, int(-1))]), side).filter(|m| m.abs() > 1e-6) {
                let Some(q) = as_rat(m) else { continue };
                if let Some(n) = settle(&add(vec![fx.clone(), mul(vec![int(-1), E::N(q), E::X])]), side) {
                    oblique.push(Asym { side, m: show(m, 1e-6), n: show(n, 1e-6) });
                    at_inf.push((side, Lim::Inf(if m * far.signum() > 0.0 { 1 } else { -1 })));
                }
            }
        }
    }

    // Monotonía
    let mut cuts: Vec<f64> = finder.zeros(&d1).into_iter().filter(|x| inside(*x)).collect();
    for (g, _) in branch_conditions(&d1) {
        cuts.extend(finder.zeros(&simplify(&g)).into_iter().filter(|x| inside(*x)));
    }
    cuts.extend(joints.iter().copied());
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() <= 1e-7 * (1.0 + b.abs()));
    let mono = merge(partition(&d1, &domain, &cuts, &mut complete), &d1);
    let extrema = turns(&fx, &mono, period.is_some())
        .into_iter()
        .map(|(s, x, y)| (s, Point { x: show(x, 1e-10), y: show(y, 1e-9) }))
        .collect();

    // Curvatura
    let mut cuts2: Vec<f64> = finder.zeros(&d2).into_iter().filter(|x| inside(*x)).collect();
    for (g, _) in branch_conditions(&d2) {
        cuts2.extend(finder.zeros(&simplify(&g)).into_iter().filter(|x| inside(*x)));
    }
    cuts2.extend(joints.iter().copied());
    cuts2.sort_by(f64::total_cmp);
    cuts2.dedup_by(|a, b| (*a - *b).abs() <= 1e-7 * (1.0 + b.abs()));
    let curv = merge(partition(&d2, &domain, &cuts2, &mut complete), &d2);
    let inflections = turns(&fx, &curv, period.is_some()).into_iter().filter(|t| !corner(&d1, t.1)).map(|(_, x, y)| Point { x: show(x, 1e-10), y: show(y, 1e-9) }).collect();

    // Simetría
    let mirrored = domain.iter().all(|p| domain.iter().any(|q| (q.a + p.b).abs() < 1e-7 || (q.a == -INF && p.b == INF)));
    let parity = |s: f64| {
        (mirrored || period.is_some())
            && [0.13, 0.57, 1.3, 2.9, 4.1, 7.7, 0.91, 1.77].iter().all(|x| {
                let (a, b) = (eval(&fx, -x), eval(&fx, *x));
                (a.is_nan() && b.is_nan()) || (a - s * b).abs() <= 1e-9 * (1.0 + b.abs())
            })
    };
    let symmetry = if parity(1.0) { 1 } else if parity(-1.0) { -1 } else { 0 };

    complete &= finder.complete;
    Ok(Study {
        f: fx,
        d1,
        d2,
        domain,
        period,
        window_only,
        symmetry,
        zeros,
        zero_pieces,
        ycut,
        sign,
        vertical,
        holes,
        ends,
        horizontal,
        oblique,
        at_inf,
        mono,
        extrema,
        curv,
        inflections,
        complete,
    })
}

/// Une dos trozos si el corte entre ellos no era un punto crítico: h existe allí y conserva el signo.
fn merge(s: Vec<Stretch>, h: &E) -> Vec<Stretch> {
    let mut out: Vec<Stretch> = Vec::new();
    for t in s {
        let v = eval(h, t.a);
        let same = v.is_finite() && if t.sign == 0 { v == 0.0 } else { v.abs() > 1e-7 && sign_of(v) == t.sign };
        match out.last_mut() {
            Some(p) if p.sign == t.sign && (p.b - t.a).abs() < 1e-12 && same => p.b = t.b,
            _ => out.push(t),
        }
    }
    out
}

/// Límite en el infinito de una función que oscila: en tramos [X, 2X] cada vez más lejanos, la mayor distancia
/// al candidato tiene que ir encogiendo hasta ser pequeña. `None`: no hay límite o no se puede asegurar.
fn settle(f: &E, side: i8) -> Option<f64> {
    let band = |x0: f64| -> Vec<f64> {
        // Puntos sin paso fijo, para no caer siempre en la misma fase
        (1..=600).map(|i| eval(f, side as f64 * x0 * (1.0 + (i as f64 * 0.618_033_988_749_895).fract()))).collect()
    };
    let bands: Vec<Vec<f64>> = [1e2, 1e3, 1e4, 1e5, 1e6].into_iter().map(band).collect();
    if bands.iter().flatten().any(|y| !y.is_finite()) {
        return None;
    }
    let last = bands.last()?;
    let mean = last.iter().sum::<f64>() / last.len() as f64;
    let far = |l: f64, b: &Vec<f64>| b.iter().fold(0.0f64, |d, y| d.max((y - l).abs()));
    // Un número sencillo tan cerca como llega la oscilación final es el límite (si no lo es, no encoge)
    let tol = far(mean, last) * 4.0 + 1e-9;
    let l = (1..=64).map(|q| (mean * q as f64).round() / q as f64).find(|r| (r - mean).abs() <= tol).unwrap_or(mean);
    let d: Vec<f64> = bands.iter().map(|b| far(l, b)).collect();
    let shrinks = d.windows(2).all(|w| w[1] <= w[0] * 0.8 || w[1] <= 1e-9);
    (shrinks && d[d.len() - 1] < 0.02).then_some(l)
}

/// Asíntota oblicua y = mx + n. `Err`: no se ha podido decidir.
fn slant(f: &E, side: i8) -> Result<Option<Asym>, ()> {
    if let Some((num, den)) = to_ratio(f) {
        if num.len() != den.len() + 1 {
            return Ok(None);
        }
        let exact = || {
            let (top, low) = (*num.last()?, *den.last()?);
            let m = top.div(low)?;
            let next_d = if den.len() >= 2 { den[den.len() - 2] } else { R::int(0) };
            let n = num[num.len() - 2].sub(m.mul(next_d)?)?.div(low)?;
            Some(Asym { side, m: show(m.to_f64(), 1e-12), n: show(n.to_f64(), 1e-12) })
        };
        return exact().map(Some).ok_or(());
    }
    let at = side as f64 * INF;
    let m = match limit(&mul(vec![f.clone(), pow(E::X, int(-1))]), at, side) {
        Lim::Value(m) => m,
        Lim::Inf(_) => return Ok(None),
        Lim::None => return Err(()),
    };
    if m.abs() < 1e-6 {
        return Ok(None);
    }
    let m = show(m, 1e-7);
    let q = as_rat(m.v).ok_or(())?;
    match limit(&add(vec![f.clone(), mul(vec![int(-1), E::N(q), E::X])]), at, side) {
        Lim::Value(n) => Ok(Some(Asym { side, m, n: show(n, 1e-6) })),
        Lim::Inf(_) => Ok(None),
        Lim::None => Err(()),
    }
}

fn as_rat(v: f64) -> Option<R> {
    (1..=64).find_map(|d| {
        let n = (v * d as f64).round();
        ((n / d as f64 - v).abs() < 1e-6).then(|| R::new(n as i128, d))?
    })
}
