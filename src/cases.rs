//! Funciones a trozos: lectura de las condiciones, derivada y valores absolutos.

use crate::expr::*;
use crate::num::eval;
use crate::zeros::Finder;

const INF: f64 = f64::INFINITY;

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Branch {
    pub a: f64,
    pub b: f64,
    pub ina: bool,
    pub inb: bool,
    pub e: E,
}

impl Branch {
    pub fn has(&self, x: f64) -> bool {
        (x > self.a && x < self.b) || (self.ina && x == self.a) || (self.inb && x == self.b)
    }
}

pub fn branch(v: &[Branch], x: f64) -> Option<&Branch> {
    v.iter().find(|t| t.has(x))
}

pub fn breakpoints(f: &E) -> Vec<f64> {
    let mut out = Vec::new();
    if let E::Cases(v) = f {
        out.extend(v.iter().flat_map(|t| [t.a, t.b]).filter(|x| x.is_finite()));
        out.sort_by(f64::total_cmp);
        out.dedup();
    }
    out
}

fn constant(s: &str) -> Result<f64, String> {
    let s = s.trim().replace("infinity", "∞").replace("oo", "∞");
    match s.as_str() {
        "∞" | "+∞" | "+ ∞" => return Ok(INF),
        "-∞" | "−∞" | "- ∞" | "− ∞" => return Ok(-INF),
        _ => {}
    }
    let e = parse(&s)?;
    let v = eval(&e, 0.0);
    if e.has_x() || !v.is_finite() {
        return Err(format!("en una condición, «{s}» tiene que ser un número"));
    }
    Ok(v)
}

/// Los intervalos que describe una condición: «x<1», «0≤x≤1», «x∈(0,e]», «x≠2», «x=1».
fn condition(c: &str) -> Result<Vec<(f64, f64, bool, bool)>, String> {
    let c = c.replace("<=", "≤").replace(">=", "≥").replace("!=", "≠").replace('⩽', "≤").replace('⩾', "≥");
    let mut c = c.trim().trim_matches(',').trim();
    c = c.strip_prefix("si ").or_else(|| c.strip_prefix("si")).unwrap_or(c).trim();
    let bad = || format!("no entiendo la condición «{c}»");
    if let Some((left, set)) = c.split_once('∈') {
        let set = set.trim();
        if left.trim() != "x" || set.len() < 2 {
            return Err(bad());
        }
        let ina = set.starts_with('[');
        let inb = set.ends_with(']');
        let inner = &set[1..set.len() - 1];
        let (a, b) = inner.split_once(';').or_else(|| inner.split_once(", ")).or_else(|| inner.split_once(',')).ok_or_else(bad)?;
        return Ok(vec![(constant(a)?, constant(b)?, ina, inb)]);
    }
    let mut parts = vec![String::new()];
    let mut ops = Vec::new();
    for ch in c.chars() {
        if "<>≤≥≠=".contains(ch) {
            ops.push(ch);
            parts.push(String::new());
        } else {
            parts.last_mut().unwrap().push(ch);
        }
    }
    let (mut a, mut b, mut ina, mut inb) = (-INF, INF, false, false);
    for (i, op) in ops.iter().enumerate() {
        let (l, r) = (parts[i].trim(), parts[i + 1].trim());
        let (val, op) = if l == "x" {
            (constant(r)?, *op)
        } else if r == "x" {
            let flip = match op {
                '<' => '>',
                '>' => '<',
                '≤' => '≥',
                '≥' => '≤',
                o => *o,
            };
            (constant(l)?, flip)
        } else {
            return Err(bad());
        };
        match op {
            '<' | '≤' => (b, inb) = (val, op == '≤'),
            '>' | '≥' => (a, ina) = (val, op == '≥'),
            '=' => return Ok(vec![(val, val, true, true)]),
            _ => return Ok(vec![(-INF, val, false, false), (val, INF, false, false)]),
        }
    }
    if ops.is_empty() {
        return Err(bad());
    }
    Ok(vec![(a, b, ina, inb)])
}

/// «cases: expresión @ condición # expresión @ condición»
pub fn parse_cases(s: &str) -> Result<E, String> {
    let mut out: Vec<Branch> = Vec::new();
    let mut rest: Option<E> = None;
    for item in s.split('#').filter(|t| !t.trim().is_empty()) {
        let (e, c) = item.split_once('@').ok_or("cada trozo necesita su condición: cases(x^2 & \"si\" x<1, …)")?;
        let e = parse(e.trim().trim_end_matches(','))?;
        let low = c.to_lowercase();
        if low.contains("resto") || low.contains("otro caso") || low.contains("si no") {
            rest = Some(e);
            continue;
        }
        for (a, b, ina, inb) in condition(c)? {
            if a > b || (a == b && !(ina && inb)) {
                return Err(format!("la condición «{}» no la cumple ningún número", c.trim()));
            }
            out.push(Branch { a, b, ina, inb, e: e.clone() });
        }
    }
    out.sort_by(|p, q| p.a.total_cmp(&q.a).then(p.b.total_cmp(&q.b)));
    for w in out.windows(2) {
        if w[0].b > w[1].a || (w[0].b == w[1].a && w[0].inb && w[1].ina) {
            return Err("dos trozos se solapan: revisa las condiciones".into());
        }
    }
    if let Some(e) = rest {
        let mut gaps = Vec::new();
        let (mut at, mut open) = (-INF, false);
        for t in &out {
            if t.a > at || (t.a == at && open && !t.ina && at.is_finite()) {
                gaps.push(Branch { a: at, b: t.a, ina: open, inb: !t.ina, e: e.clone() });
            }
            (at, open) = (t.b, !t.inb);
        }
        if at < INF {
            gaps.push(Branch { a: at, b: INF, ina: open, inb: false, e });
        }
        out.extend(gaps);
        out.sort_by(|p, q| p.a.total_cmp(&q.a).then(p.b.total_cmp(&q.b)));
    }
    if out.is_empty() {
        return Err("no hay ningún trozo".into());
    }
    Ok(E::Cases(out))
}

/// Derivada: cada trozo por separado; en una unión existe si f es continua y las derivadas laterales coinciden.
pub fn diff_cases(v: &[Branch]) -> E {
    let open: Vec<&Branch> = v.iter().filter(|t| t.a < t.b).collect();
    let mut out: Vec<Branch> =
        open.iter().map(|t| Branch { a: t.a, b: t.b, ina: false, inb: false, e: together(&diff(&t.e)) }).collect();
    for i in 1..out.len() {
        let c = out[i].a;
        if out[i - 1].b != c {
            continue;
        }
        let Some(at) = branch(v, c) else { continue };
        let fc = eval(&at.e, c);
        let same = |p: f64, q: f64| p.is_finite() && q.is_finite() && (p - q).abs() <= 1e-9 * (1.0 + p.abs());
        if same(eval(&open[i - 1].e, c), fc) && same(eval(&open[i].e, c), fc) && same(eval(&out[i - 1].e, c), eval(&out[i].e, c)) {
            out[i].ina = true;
        }
    }
    E::Cases(out)
}

fn replace_abs(e: &E, x: f64) -> E {
    match e {
        E::F(Fun::Abs, g) => {
            let g = replace_abs(g, x);
            if eval(&g, x) < 0.0 {
                expand(&mul(vec![int(-1), simplify(&g)]))
            } else {
                g
            }
        }
        E::Add(v) => E::Add(v.iter().map(|t| replace_abs(t, x)).collect()),
        E::Mul(v) => E::Mul(v.iter().map(|t| replace_abs(t, x)).collect()),
        E::Pow(a, b) => raw_pow(replace_abs(a, x), replace_abs(b, x)),
        E::F(g, a) => f(*g, replace_abs(a, x)),
        o => o.clone(),
    }
}

/// Un valor absoluto, escrito a trozos como en clase. `None` si no se puede (infinitos cambios de signo).
pub fn without_abs(raw: &E) -> Option<E> {
    let mut args = Vec::new();
    let mut periodic = false;
    raw.walk(&mut |t| match t {
        E::F(Fun::Abs, g) if g.has_x() => args.push(simplify(g)),
        E::F(Fun::Sin | Fun::Cos | Fun::Tan, _) => periodic = true,
        _ => {}
    });
    if args.is_empty() || periodic {
        return None;
    }
    let mut finder = Finder::new((-200.0, 200.0));
    let mut cuts: Vec<f64> = args.iter().flat_map(|g| finder.zeros(g)).collect();
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-8);
    if cuts.is_empty() || cuts.len() > 8 || !finder.complete {
        return None;
    }
    let mut ends = vec![-INF];
    ends.extend(cuts);
    ends.push(INF);
    let out = ends
        .windows(2)
        .map(|w| {
            let x = crate::study::samples(w[0], w[1])[0];
            Branch { a: w[0], b: w[1], ina: w[0].is_finite(), inb: false, e: replace_abs(raw, x) }
        })
        .collect();
    Some(E::Cases(out))
}
