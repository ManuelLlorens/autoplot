//! Ventana automática y la curva como tramos de Bézier.

use crate::expr::E;
use crate::num::eval;
use crate::study::{Lim, Study};

pub struct Window {
    pub x: (f64, f64),
    pub y: (f64, f64),
}

pub fn window(s: &Study) -> Window {
    let mut keys: Vec<f64> = vec![0.0];
    if let Some(t) = s.period {
        keys.extend([-t, t]);
    } else if let Some(w) = s.window_only {
        keys.extend([w.0 * 0.75, w.1 * 0.75]);
    } else {
        keys.extend(s.zeros.iter().copied());
        keys.extend(s.extrema.iter().map(|e| e.1.x.v));
        keys.extend(s.inflections.iter().map(|p| p.x.v));
        keys.extend(s.vertical.iter().map(|v| v.0));
        keys.extend(s.holes.iter().map(|h| h.0));
        keys.extend(crate::cases::breakpoints(&s.f));
        keys.extend(s.domain.iter().flat_map(|p| [p.a, p.b]).filter(|v| v.is_finite()));
    }
    keys.retain(|v| v.is_finite() && v.abs() < 1e4);
    let lo = keys.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = keys.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let span = (hi - lo).max(2.0);
    let pad = if s.period.is_some() || s.window_only.is_some() { span * 0.05 } else { (span * 0.45).max(2.0) };
    let (mut a, mut b) = (lo - pad, hi + pad);
    // No tiene sentido enseñar mucha zona sin función
    let first = s.domain.first().map_or(a, |p| p.a);
    let last = s.domain.last().map_or(b, |p| p.b);
    a = a.max(first - span * 0.15 - 0.5);
    b = b.min(last + span * 0.15 + 0.5);
    let base = b - a;
    let (y0, y1) = heights(s, a, b, base);

    // Si hay asíntota por un lado, se ensancha por ahí hasta que se vea cómo la curva se acerca
    let near = (y1 - y0) * 0.035;
    let reach = |start: f64, side: i8| {
        let lines = s.horizontal.iter().chain(&s.oblique).filter(|l| l.side == side);
        let mut edge = start;
        for l in lines {
            while (edge - start).abs() < base * 2.5 && (eval(&s.f, edge) - (l.m.v * edge + l.n.v)).abs() > near {
                edge += side as f64 * base * 0.05;
            }
        }
        edge
    };
    // Si oscila solo se ha estudiado la ventana: no se ensancha
    let (mut wa, mut wb) = if s.window_only.is_some() { (a, b) } else { (reach(a, -1), reach(b, 1)) };
    // Sin que lo interesante quede aplastado (salvo en hipérbolas, que se ven igual a cualquier escala)
    if s.vertical.is_empty() || !s.extrema.is_empty() || !s.inflections.is_empty() {
        let most = (base * 1.3).max((hi - lo) * 4.0).max(8.0);
        let (left, right) = (a - wa, wb - b);
        if wb - wa > most && left + right > 0.0 {
            let k = ((most - base) / (left + right)).clamp(0.0, 1.0);
            (wa, wb) = (a - left * k, b + right * k);
        }
    }
    let (a, b) = (wa, wb);
    // Con asíntotas oblicuas, la altura acompaña a la anchura para que se vean las rectas
    let base = if !s.oblique.is_empty() && s.vertical.is_empty() { b - a } else { base };
    let (y0, y1) = heights(s, a, b, base);
    Window { x: (a, b), y: (y0, y1) }
}

/// Alturas para la ventana [a, b]; `base` es su anchura antes de ensancharla.
pub fn heights(s: &Study, a: f64, b: f64, base: f64) -> (f64, f64) {
    let width = b - a;

    // Alturas que hay que ver
    let mut must: Vec<f64> = vec![0.0];
    must.extend(s.extrema.iter().map(|e| e.1.y.v));
    must.extend(s.inflections.iter().map(|p| p.y.v));
    must.extend(s.holes.iter().map(|h| h.1));
    must.extend(s.ends.iter().map(|h| h.1));
    must.extend(s.horizontal.iter().map(|h| h.n.v));
    must.extend(s.ycut);
    must.retain(|v| v.is_finite() && v.abs() < 1e6);
    let mlo = must.iter().cloned().fold(f64::INFINITY, f64::min);
    let mhi = must.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mut ys: Vec<f64> = (0..401).map(|i| eval(&s.f, a + width * (i as f64 + 0.5) / 401.0)).filter(|v| v.is_finite()).collect();
    ys.sort_by(f64::total_cmp);
    let q = |t: f64| if ys.is_empty() { 0.0 } else { ys[((ys.len() - 1) as f64 * t) as usize] };
    // Lo que se deja crecer a la curva por encima y por debajo de sus puntos notables
    let room = (mhi - mlo).max(base * 0.45).max(1.0);
    let mut y0 = mlo.min(q(0.04).max(mlo - room * 0.8));
    let mut y1 = mhi.max(q(0.96).min(mhi + room * 0.8));
    // Funciones acotadas y pequeñas: que no queden aplastadas
    if y1 - y0 < 1e-9 {
        y0 -= 1.0;
        y1 += 1.0;
    }
    let m = (y1 - y0) * 0.12;
    (y0 - m, y1 + m)
}

pub fn tick(span: f64, most: f64) -> f64 {
    let raw = span / most;
    let mag = 10f64.powf(raw.log10().floor());
    let r = raw / mag;
    mag * if r <= 1.0 { 1.0 } else if r <= 2.0 { 2.0 } else if r <= 5.0 { 5.0 } else { 10.0 }
}

/// Un trazo continuo: punto inicial y, por cada tramo, dos controles y el final (en fracciones de la ventana).
pub type Path = Vec<f64>;

struct Draw<'a> {
    f: &'a E,
    w: &'a Window,
    /// Tamaño supuesto del dibujo en cm, para medir el error.
    size: (f64, f64),
    out: Vec<Path>,
    cur: Path,
    budget: usize,
}

impl Draw<'_> {
    fn u(&self, x: f64) -> f64 {
        (x - self.w.x.0) / (self.w.x.1 - self.w.x.0)
    }
    fn v(&self, y: f64) -> f64 {
        (y - self.w.y.0) / (self.w.y.1 - self.w.y.0)
    }
    fn close(&mut self) {
        let p = std::mem::take(&mut self.cur);
        if p.len() > 2 {
            self.out.push(p);
        }
    }
    fn seg(&mut self, a: f64, ya: f64, b: f64, yb: f64, depth: u32) {
        let h = b - a;
        let wcm = h / (self.w.x.1 - self.w.x.0) * self.size.0;
        let (va, vb) = (self.v(ya), self.v(yb));
        // Todo fuera por el mismo lado
        let mid = self.v(eval(self.f, a + h * 0.5));
        if (va > 1.3 && vb > 1.3 && mid > 1.3) || (va < -0.3 && vb < -0.3 && mid < -0.3) {
            self.close();
            return;
        }
        if self.budget > 0 {
            self.budget -= 1;
        }
        let e = h * 1e-5;
        let chord = (yb - ya) / h;
        let slope = |y0: f64, x: f64, s: f64| {
            let d = (eval(self.f, x + s * e) - y0) / (s * e);
            if d.is_finite() { d } else { chord }
        };
        let (mut da, mut db) = (slope(ya, a, 1.0), slope(yb, b, -1.0));
        // Tangente casi vertical: se limita para que el control no se salga
        let cap = chord.abs() * 3.0 + (self.w.y.1 - self.w.y.0) / (self.w.x.1 - self.w.x.0) * 0.5;
        da = da.clamp(-cap, cap);
        db = db.clamp(-cap, cap);
        let (c1, c2) = (ya + da * h / 3.0, yb - db * h / 3.0);
        let fits = [0.2, 0.5, 0.8].iter().all(|&t: &f64| {
            let s = 1.0 - t;
            let bez = s * s * s * ya + 3.0 * s * s * t * c1 + 3.0 * s * t * t * c2 + t * t * t * yb;
            let y = eval(self.f, a + h * t);
            let k = self.size.1 / (self.w.y.1 - self.w.y.0);
            let slope_cm = chord * k * (self.w.x.1 - self.w.x.0) / self.size.0;
            (bez - y).abs() * k / slope_cm.hypot(1.0) < 0.008
        });
        if (fits && wcm <= 1.0) || depth >= 18 || wcm < 0.002 || self.budget == 0 {
            if !fits && (vb - va).abs() > 0.5 {
                // Salto o polo entre dos puntos
                self.close();
                return;
            }
            if self.cur.is_empty() {
                self.cur.extend([self.u(a), va]);
            }
            let seg = [self.u(a + h / 3.0), self.v(c1), self.u(b - h / 3.0), self.v(c2), self.u(b), vb];
            self.cur.extend(seg.iter().map(|t| t.clamp(-3.0, 4.0)));
            return;
        }
        let m = a + h * 0.5;
        let ym = eval(self.f, m);
        if !ym.is_finite() {
            self.close();
            return;
        }
        self.seg(a, ya, m, ym, depth + 1);
        self.seg(m, ym, b, yb, depth + 1);
    }
}

pub fn curves(s: &Study, w: &Window) -> Vec<Path> {
    let mut d = Draw { f: &s.f, w, size: (12.0, 7.0), out: Vec::new(), cur: Vec::new(), budget: 6000 };
    let width = w.x.1 - w.x.0;
    // En las periódicas el dominio estudiado es un periodo: se repite hasta llenar la ventana
    let mut pieces: Vec<(f64, f64, bool, bool)> = Vec::new();
    let shifts: Vec<f64> = match s.period {
        Some(t) => (-4..=4).map(|k| k as f64 * t).collect(),
        None => vec![0.0],
    };
    // En coma flotante tan(π/2) es finita: las asíntotas se reconocen por el estudio, no por el valor
    let pole = |x: f64| {
        s.period.is_some_and(|t| s.vertical.iter().any(|v| ((x - v.0) / t - ((x - v.0) / t).round()).abs() * t < 1e-6))
    };
    for k in shifts {
        for p in &s.domain {
            let item = (p.a + k, p.b + k, p.ina, p.inb);
            match pieces.last_mut() {
                // Trozos que se tocan en el borde del periodo sin ser un corte real
                Some(q) if s.period.is_some() && (q.1 - item.0).abs() < 1e-9 && eval(&s.f, item.0).is_finite() && !pole(item.0) => {
                    q.1 = item.1;
                    q.3 = item.3;
                }
                _ => pieces.push(item),
            }
        }
    }
    // La curva se corta en las uniones de una función a trozos
    for c in crate::cases::breakpoints(&s.f) {
        pieces = pieces
            .into_iter()
            .flat_map(|p| if c > p.0 && c < p.1 { vec![(p.0, c, p.2, false), (c, p.1, false, p.3)] } else { vec![p] })
            .collect();
    }
    for (a, b, ina, inb) in pieces {
        let (mut lo, mut hi) = (a.max(w.x.0), b.min(w.x.1));
        if hi - lo <= width * 1e-9 {
            continue;
        }
        // En un borde abierto se empieza muy cerca, no justo encima
        if lo == a && !(ina && eval(&s.f, a).is_finite()) {
            lo = a + width * 1e-7;
        }
        if hi == b && !(inb && eval(&s.f, b).is_finite()) {
            hi = b - width * 1e-7;
        }
        let mut xs = vec![lo];
        let n = 40;
        xs.extend((1..n).map(|i| lo + (hi - lo) * (i as f64 + 0.0137) / n as f64));
        xs.push(hi);
        // Los puntos notables son nudos de la curva: máximos y cortes salen exactos
        xs.extend(s.extrema.iter().map(|e| e.1.x.v).chain(s.zeros.iter().copied()).filter(|x| *x > lo && *x < hi));
        xs.sort_by(f64::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < width * 1e-9);
        for p in xs.windows(2) {
            let (ya, yb) = (eval(&s.f, p[0]), eval(&s.f, p[1]));
            if ya.is_finite() && yb.is_finite() {
                d.seg(p[0], ya, p[1], yb, 0);
            } else {
                d.close();
            }
        }
        d.close();
    }
    d.out
}

/// Ningún dato se usa si el límite es infinito: solo para marcar la asíntota.
pub fn is_inf(l: &Lim) -> bool {
    matches!(l, Lim::Inf(_))
}
