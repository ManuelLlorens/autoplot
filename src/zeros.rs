//! Dónde se anula una expresión. Polinomios: todas sus raíces. Lo demás: bisección guiada por intervalos.

use crate::expr::{add, diff, f, int, mul, pow, simplify, together, Fun, E};
use crate::num::{eval, range, Iv};
use crate::rat::R;

/// Cociente de polinomios (coeficientes de menor a mayor grado).
pub type Poly = Vec<R>;

fn p_trim(mut p: Poly) -> Poly {
    while p.len() > 1 && p.last().unwrap().n == 0 {
        p.pop();
    }
    p
}
fn p_add(a: &[R], b: &[R]) -> Option<Poly> {
    (0..a.len().max(b.len()))
        .map(|i| a.get(i).copied().unwrap_or(R::int(0)).add(b.get(i).copied().unwrap_or(R::int(0))))
        .collect::<Option<Vec<_>>>()
        .map(p_trim)
}
fn p_mul(a: &[R], b: &[R]) -> Option<Poly> {
    if a.len() + b.len() > 20 {
        return None;
    }
    let mut out = vec![R::int(0); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = out[i + j].add(x.mul(*y)?)?;
        }
    }
    Some(p_trim(out))
}

pub fn to_ratio(e: &E) -> Option<(Poly, Poly)> {
    let one = vec![R::int(1)];
    Some(match e {
        E::N(r) => (vec![*r], one),
        E::X => (vec![R::int(0), R::int(1)], one),
        E::Add(v) => {
            let mut acc = (vec![R::int(0)], one);
            for t in v {
                let (n, d) = to_ratio(t)?;
                acc = if d == acc.1 {
                    (p_add(&acc.0, &n)?, d)
                } else {
                    (p_add(&p_mul(&acc.0, &d)?, &p_mul(&n, &acc.1)?)?, p_mul(&acc.1, &d)?)
                };
            }
            acc
        }
        E::Mul(v) => {
            let mut acc = (one.clone(), one);
            for t in v {
                let (n, d) = to_ratio(t)?;
                acc = (p_mul(&acc.0, &n)?, p_mul(&acc.1, &d)?);
            }
            acc
        }
        E::Pow(a, b) => {
            let k = b.num().filter(|k| k.is_int() && k.n.abs() <= 8)?;
            let (mut n, mut d) = to_ratio(a)?;
            if k.n < 0 {
                std::mem::swap(&mut n, &mut d);
            }
            let mut acc = (one.clone(), one);
            for _ in 0..k.n.abs() {
                acc = (p_mul(&acc.0, &n)?, p_mul(&acc.1, &d)?);
            }
            if acc.1.len() == 1 && acc.1[0].n == 0 {
                return None;
            }
            acc
        }
        _ => return None,
    })
}

fn horner(p: &[f64], x: f64) -> f64 {
    p.iter().rev().fold(0.0, |a, c| a * x + c)
}

/// Todas las raíces reales: entre dos raíces seguidas de p' hay como mucho una de p.
pub fn poly_roots(p: &[f64]) -> Vec<f64> {
    let n = p.len().saturating_sub(1);
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![-p[0] / p[1]];
    }
    let d: Vec<f64> = (1..=n).map(|i| p[i] * i as f64).collect();
    let bound = 1.0 + p[..n].iter().map(|c| (c / p[n]).abs()).fold(0.0, f64::max);
    let mut cuts = vec![-bound];
    cuts.extend(poly_roots(&d));
    cuts.push(bound);
    let zero = |x: f64| {
        let scale: f64 = p.iter().enumerate().map(|(i, c)| (c * x.powi(i as i32)).abs()).sum();
        horner(p, x).abs() <= 1e-12 * scale
    };
    let mut out: Vec<f64> = Vec::new();
    for c in &cuts[1..cuts.len() - 1] {
        if zero(*c) {
            out.push(*c);
        }
    }
    for w in cuts.windows(2) {
        let (mut a, mut b) = (w[0], w[1]);
        if zero(a) || zero(b) || horner(p, a) * horner(p, b) >= 0.0 {
            continue;
        }
        let sa = horner(p, a) > 0.0;
        for _ in 0..200 {
            let m = 0.5 * (a + b);
            if m <= a || m >= b {
                break;
            }
            if (horner(p, m) > 0.0) == sa {
                a = m;
            } else {
                b = m;
            }
        }
        out.push(0.5 * (a + b));
    }
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() <= 1e-9 * (1.0 + b.abs()));
    out
}

fn without_tan(e: &E) -> E {
    match e {
        E::F(Fun::Tan, a) => {
            let a = without_tan(a);
            mul(vec![f(Fun::Sin, a.clone()), pow(f(Fun::Cos, a), int(-1))])
        }
        E::F(g, a) => f(*g, without_tan(a)),
        E::Add(v) => add(v.iter().map(without_tan).collect()),
        E::Mul(v) => mul(v.iter().map(without_tan).collect()),
        E::Pow(a, b) => pow(without_tan(a), without_tan(b)),
        E::Cases(v) => E::Cases(v.iter().map(|t| crate::cases::Branch { e: without_tan(&t.e), ..t.clone() }).collect()),
        o => o.clone(),
    }
}

pub struct Finder {
    pub window: (f64, f64),
    /// Falso si alguna búsqueda no ha podido asegurar que están todas.
    pub complete: bool,
    budget: usize,
}

impl Finder {
    pub fn new(window: (f64, f64)) -> Finder {
        Finder { window, complete: true, budget: 60_000 }
    }

    pub fn zeros(&mut self, e: &E) -> Vec<f64> {
        let mut tan = false;
        e.walk(&mut |t| tan |= matches!(t, E::F(Fun::Tan, _)));
        let mut out = if tan { self.raw(&together(&without_tan(e))) } else { self.raw(e) };
        out.sort_by(f64::total_cmp);
        out.dedup_by(|a, b| (*a - *b).abs() <= 1e-7 * (1.0 + b.abs()));
        out
    }

    fn raw(&mut self, e: &E) -> Vec<f64> {
        if !e.has_x() {
            return Vec::new();
        }
        match e {
            E::Cases(v) => {
                let mut out = Vec::new();
                for t in v {
                    if t.a == t.b {
                        if eval(&t.e, t.a).abs() < 1e-12 {
                            out.push(t.a);
                        }
                        continue;
                    }
                    out.extend(self.raw(&t.e).into_iter().filter(|x| t.has(*x)));
                }
                return out;
            }
            E::Mul(v) => return v.iter().flat_map(|t| self.raw(t)).collect(),
            E::Pow(a, b) => {
                if **a == E::Euler {
                    return Vec::new();
                }
                // Con el exponente variable, la potencia de una base positiva no se anula
                return match b.num() {
                    Some(k) if k.n > 0 => self.raw(a),
                    _ => Vec::new(),
                };
            }
            E::F(Fun::Ln | Fun::Log(_), g) => {
                let h = simplify(&add(vec![(**g).clone(), int(-1)]));
                return self.raw(&h);
            }
            E::F(Fun::Abs | Fun::Atan, g) => return self.raw(g),
            _ => {}
        }
        if let Some((n, _)) = to_ratio(e) {
            let p: Vec<f64> = n.iter().map(|c| c.to_f64()).collect();
            return poly_roots(&p);
        }
        self.numeric(e)
    }

    fn numeric(&mut self, e: &E) -> Vec<f64> {
        let (lo, hi) = self.window;
        let mut stack: Vec<(f64, f64)> = (0..64)
            .rev()
            .map(|i| (lo + (hi - lo) * i as f64 / 64.0, lo + (hi - lo) * (i + 1) as f64 / 64.0))
            .collect();
        let mut leaves: Vec<(f64, f64)> = Vec::new();
        let slope = diff(e);
        while let Some((a, b)) = stack.pop() {
            if self.budget == 0 {
                self.complete = false;
                break;
            }
            self.budget -= 1;
            let Some(v) = range(e, Iv { lo: a, hi: b }) else { continue };
            if v.lo > 0.0 || v.hi < 0.0 || (v.lo.abs() < 1e-290 && v.hi.abs() < 1e-290) {
                continue;
            }
            // Si aquí la función solo sube o solo baja, hay un cero si cambia de signo y ninguno si no
            let monotone = range(&slope, Iv { lo: a, hi: b }).map_or(false, |d| d.lo > 0.0 || d.hi < 0.0);
            if monotone {
                let (fa, fb) = (eval(e, a), eval(e, b));
                if fa * fb > 0.0 {
                    continue;
                }
                if fa * fb <= 0.0 {
                    match leaves.last_mut() {
                        Some(l) if a - l.1 <= 1e-12 * (1.0 + a.abs()) => l.1 = b,
                        _ => leaves.push((a, b)),
                    }
                    continue;
                }
            }
            if b - a <= 1e-6 * (1.0 + a.abs()) {
                match leaves.last_mut() {
                    Some(l) if a - l.1 <= 1e-12 * (1.0 + a.abs()) => l.1 = b,
                    _ => leaves.push((a, b)),
                }
                if leaves.len() > 200 {
                    self.complete = false;
                    break;
                }
                continue;
            }
            let m = 0.5 * (a + b);
            stack.push((m, b));
            stack.push((a, m));
        }
        leaves.into_iter().filter_map(|(a, b)| refine(e, a, b)).collect()
    }
}

/// El cero que hay en un intervalo sospechoso, si de verdad lo hay (un polo también cambia de signo).
fn refine(e: &E, a: f64, b: f64) -> Option<f64> {
    let pad = 1e-9 * (1.0 + a.abs()) + (b - a) * 0.01;
    let (mut a, mut b) = (a - pad, b + pad);
    let (fa, fb) = (eval(e, a), eval(e, b));
    let r = if fa * fb < 0.0 {
        for _ in 0..100 {
            let m = 0.5 * (a + b);
            let fm = eval(e, m);
            if m <= a || m >= b || fm == 0.0 {
                a = m;
                b = m;
                break;
            }
            if (fm > 0.0) == (fa > 0.0) {
                a = m;
            } else {
                b = m;
            }
        }
        0.5 * (a + b)
    } else {
        // Raíz doble o borde de una zona sin valores: se busca el menor |f|
        let abs = |x: f64| {
            let v = eval(e, x).abs();
            if v.is_nan() { f64::INFINITY } else { v }
        };
        for _ in 0..100 {
            let (p, q) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
            if abs(p) <= abs(q) {
                b = q;
            } else {
                a = p;
            }
        }
        0.5 * (a + b)
    };
    // Un número «redondo» pegado es el bueno
    let round = (r * 1e6).round() / 1e6;
    if (round - r).abs() < 1e-6 && eval(e, round) == 0.0 {
        return Some(round);
    }
    (eval(e, r).abs() < 1e-7).then_some(r)
}

fn p_divrem(a: &[R], b: &[R]) -> Option<(Poly, Poly)> {
    let mut r = a.to_vec();
    let mut q = vec![R::int(0); a.len().saturating_sub(b.len()) + 1];
    let lead = *b.last()?;
    while r.len() >= b.len() && r.iter().any(|c| c.n != 0) {
        let k = r.len() - b.len();
        let c = r.last()?.div(lead)?;
        q[k] = c;
        for (i, bi) in b.iter().enumerate() {
            r[k + i] = r[k + i].sub(c.mul(*bi)?)?;
        }
        r.pop();
    }
    if r.is_empty() {
        r.push(R::int(0));
    }
    Some((p_trim(q), p_trim(r)))
}

fn p_gcd(a: &[R], b: &[R]) -> Option<Poly> {
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    while b.iter().any(|c| c.n != 0) {
        let r = p_divrem(&a, &b)?.1;
        a = std::mem::replace(&mut b, r);
    }
    let lead = *a.last()?;
    a.iter().map(|c| c.div(lead)).collect()
}

fn p_expr(p: &[R]) -> E {
    add(p.iter().enumerate().rev().filter(|(_, c)| c.n != 0).map(|(i, c)| mul(vec![E::N(*c), pow(E::X, int(i as i64))])).collect())
}

/// El cociente sin sus factores comunes, solo para escribirlo: el dominio se estudia aparte.
pub fn cancel(e: &E) -> Option<E> {
    let (n, d) = to_ratio(e)?;
    let g = p_gcd(&n, &d)?;
    if g.len() < 2 {
        return None;
    }
    let (n, d) = (p_divrem(&n, &g)?.0, p_divrem(&d, &g)?.0);
    // Un denominador que es una potencia de un binomio se deja como potencia
    let dd: Poly = d.iter().enumerate().skip(1).map(|(i, c)| c.mul(R::int(i as i128))).collect::<Option<_>>().filter(|v: &Poly| !v.is_empty()).unwrap_or(vec![R::int(0)]);
    let base = p_divrem(&d, &p_gcd(&d, &dd)?)?.0;
    let den = if d.len() > 2 && base.len() == 2 {
        let c = d.last()?.div(base.last()?.powi(d.len() as i32 - 1)?)?;
        mul(vec![E::N(c), pow(p_expr(&base), int(d.len() as i64 - 1))])
    } else {
        p_expr(&d)
    };
    Some(mul(vec![p_expr(&n), pow(den, int(-1))]))
}
