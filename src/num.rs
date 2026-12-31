//! Evaluación real en un punto y sobre intervalos. Con intervalos se sabe dónde NO puede haber ceros.

use crate::cases::branch;
use crate::expr::{Fun, E};

/// Valor de f(x); NaN si no existe.
pub fn eval(e: &E, x: f64) -> f64 {
    match e {
        E::N(r) => r.to_f64(),
        E::Pi => std::f64::consts::PI,
        E::Euler => std::f64::consts::E,
        E::X => x,
        E::Cases(v) => branch(v, x).map_or(f64::NAN, |t| eval(&t.e, x)),
        E::Add(v) => v.iter().map(|t| eval(t, x)).sum(),
        E::Mul(v) => v.iter().map(|t| eval(t, x)).product(),
        E::Pow(a, b) => {
            let a_v = eval(a, x);
            if let Some(k) = b.num() {
                if a_v.is_nan() || (a_v == 0.0 && k.n < 0) {
                    return f64::NAN;
                }
                if k.d == 1 {
                    return a_v.powi(k.n.clamp(-1000, 1000) as i32);
                }
                if a_v < 0.0 {
                    if k.d % 2 == 0 {
                        return f64::NAN;
                    }
                    let m = (-a_v).powf(k.to_f64());
                    return if k.n % 2 == 0 { m } else { -m };
                }
                return a_v.powf(k.to_f64());
            }
            let b_v = eval(b, x);
            if **a == E::Euler {
                return b_v.exp();
            }
            if a_v < 0.0 || a_v.is_nan() || b_v.is_nan() || (a_v == 0.0 && b_v <= 0.0) {
                f64::NAN
            } else {
                a_v.powf(b_v)
            }
        }
        E::F(g, a) => {
            let v = eval(a, x);
            match g {
                Fun::Ln => if v > 0.0 { v.ln() } else { f64::NAN },
                Fun::Log(b) => if v > 0.0 { v.ln() / (*b as f64).ln() } else { f64::NAN },
                Fun::Sin => v.sin(),
                Fun::Cos => v.cos(),
                Fun::Tan => v.tan(),
                Fun::Asin => v.asin(),
                Fun::Acos => v.acos(),
                Fun::Atan => v.atan(),
                Fun::Abs => v.abs(),
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Iv {
    pub lo: f64,
    pub hi: f64,
}

impl Iv {
    fn p(v: f64) -> Iv {
        Iv { lo: v, hi: v }
    }
    fn all() -> Iv {
        Iv { lo: f64::NEG_INFINITY, hi: f64::INFINITY }
    }
    /// Margen para el redondeo de cada operación.
    fn wide(lo: f64, hi: f64) -> Iv {
        if lo.is_nan() || hi.is_nan() {
            return Iv::all();
        }
        Iv { lo: lo - lo.abs() * 4e-16, hi: hi + hi.abs() * 4e-16 }
    }
    fn hull(v: &[f64]) -> Iv {
        if v.iter().any(|x| x.is_nan()) {
            return Iv::all();
        }
        Iv::wide(v.iter().cloned().fold(f64::INFINITY, f64::min), v.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
    }
    fn mul(self, o: Iv) -> Iv {
        let m = |a: f64, b: f64| if a == 0.0 || b == 0.0 { 0.0 } else { a * b };
        Iv::hull(&[m(self.lo, o.lo), m(self.lo, o.hi), m(self.hi, o.lo), m(self.hi, o.hi)])
    }
    fn recip(self) -> Option<Iv> {
        if self.lo > 0.0 || self.hi < 0.0 {
            Some(Iv::wide(1.0 / self.hi, 1.0 / self.lo))
        } else if self.lo == 0.0 && self.hi == 0.0 {
            None
        } else if self.lo == 0.0 {
            Some(Iv { lo: 1.0 / self.hi, hi: f64::INFINITY })
        } else if self.hi == 0.0 {
            Some(Iv { lo: f64::NEG_INFINITY, hi: 1.0 / self.lo })
        } else {
            Some(Iv::all())
        }
    }
    fn mono(self, f: impl Fn(f64) -> f64) -> Iv {
        Iv::wide(f(self.lo), f(self.hi))
    }
}

fn trig(a: Iv, shift: f64) -> Iv {
    use std::f64::consts::PI;
    // sen(t + shift)
    let (lo, hi) = (a.lo + shift, a.hi + shift);
    if !(hi - lo).is_finite() || hi - lo >= 2.0 * PI || lo.abs() > 1e12 {
        return Iv { lo: -1.0, hi: 1.0 };
    }
    let hit = |c: f64| ((lo - c) / (2.0 * PI)).ceil() * 2.0 * PI + c <= hi;
    let (s, t) = (lo.sin(), hi.sin());
    let top = if hit(PI / 2.0) { 1.0 } else { s.max(t) };
    let bot = if hit(-PI / 2.0) { -1.0 } else { s.min(t) };
    Iv { lo: bot - 4e-16, hi: top + 4e-16 }
}

/// Contiene todos los valores de e en [x.lo, x.hi]; `None` si no existe en ningún punto.
pub fn range(e: &E, x: Iv) -> Option<Iv> {
    Some(match e {
        E::N(r) => {
            if r.d == 1 {
                Iv::p(r.to_f64())
            } else {
                Iv::wide(r.to_f64(), r.to_f64())
            }
        }
        E::Pi => Iv::wide(std::f64::consts::PI, std::f64::consts::PI),
        E::Euler => Iv::wide(std::f64::consts::E, std::f64::consts::E),
        E::X => x,
        E::Cases(v) => {
            let mut out: Option<Iv> = None;
            for t in v.iter().filter(|t| t.a <= x.hi && t.b >= x.lo) {
                if let Some(r) = range(&t.e, Iv { lo: x.lo.max(t.a), hi: x.hi.min(t.b) }) {
                    out = Some(out.map_or(r, |o| Iv { lo: o.lo.min(r.lo), hi: o.hi.max(r.hi) }));
                }
            }
            return out;
        }
        E::Add(v) => {
            let mut a = Iv::p(0.0);
            for t in v {
                let b = range(t, x)?;
                a = Iv::wide(a.lo + b.lo, a.hi + b.hi);
            }
            a
        }
        E::Mul(v) => {
            let mut a = Iv::p(1.0);
            for t in v {
                a = a.mul(range(t, x)?);
            }
            a
        }
        E::Pow(a, b) => {
            let av = range(a, x)?;
            if let Some(k) = b.num() {
                let p = k.to_f64();
                if k.d == 1 {
                    let n = k.n.clamp(-1000, 1000) as i32;
                    let m = n.unsigned_abs() as i32;
                    let r = if m % 2 == 1 {
                        av.mono(|t| t.powi(m))
                    } else {
                        let lo = if av.lo <= 0.0 && av.hi >= 0.0 { 0.0 } else { av.lo.abs().min(av.hi.abs()) };
                        Iv::wide(lo.powi(m), av.lo.abs().max(av.hi.abs()).powi(m))
                    };
                    return if n < 0 { r.recip() } else { Some(r) };
                }
                let m = p.abs();
                let r = if k.d % 2 == 0 {
                    if av.hi < 0.0 {
                        return None;
                    }
                    Iv::wide(av.lo.max(0.0).powf(m), av.hi.powf(m))
                } else {
                    let odd = |t: f64| {
                        let v = t.abs().powf(m);
                        if t < 0.0 && k.n % 2 != 0 { -v } else { v }
                    };
                    let mut pts = vec![odd(av.lo), odd(av.hi)];
                    if av.lo < 0.0 && av.hi > 0.0 {
                        pts.push(0.0);
                    }
                    Iv::hull(&pts)
                };
                return if p < 0.0 { r.recip() } else { Some(r) };
            }
            let bv = range(b, x)?;
            if **a == E::Euler {
                bv.mono(f64::exp)
            } else {
                if av.hi < 0.0 {
                    return None;
                }
                let l = Iv::wide(av.lo.max(0.0).ln(), av.hi.ln());
                bv.mul(l).mono(f64::exp)
            }
        }
        E::F(g, a) => {
            let v = range(a, x)?;
            match g {
                Fun::Ln | Fun::Log(_) => {
                    if v.hi <= 0.0 {
                        return None;
                    }
                    let k = if let Fun::Log(b) = g { (*b as f64).ln() } else { 1.0 };
                    Iv::wide(v.lo.max(0.0).ln() / k, v.hi.ln() / k)
                }
                Fun::Sin => trig(v, 0.0),
                Fun::Cos => trig(v, std::f64::consts::FRAC_PI_2),
                Fun::Tan => {
                    let s = trig(v, 0.0);
                    match trig(v, std::f64::consts::FRAC_PI_2).recip() {
                        Some(c) => s.mul(c),
                        None => return None,
                    }
                }
                Fun::Asin | Fun::Acos => {
                    if v.hi < -1.0 || v.lo > 1.0 {
                        return None;
                    }
                    let (l, h) = (v.lo.max(-1.0), v.hi.min(1.0));
                    if *g == Fun::Asin {
                        Iv::wide(l.asin(), h.asin())
                    } else {
                        Iv::wide(h.acos(), l.acos())
                    }
                }
                Fun::Atan => v.mono(f64::atan),
                Fun::Abs => {
                    let lo = if v.lo <= 0.0 && v.hi >= 0.0 { 0.0 } else { v.lo.abs().min(v.hi.abs()) };
                    Iv { lo, hi: v.lo.abs().max(v.hi.abs()) }
                }
            }
        }
    })
}
