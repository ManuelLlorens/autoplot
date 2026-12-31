//! Expresiones en una variable: lectura, simplificación, derivada y escritura en Typst.

use crate::cases::{parse_cases, Branch};
use crate::rat::R;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Fun {
    Ln,
    Log(u32),
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Abs,
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum E {
    N(R),
    Pi,
    Euler,
    X,
    Add(Vec<E>),
    Mul(Vec<E>),
    Pow(Box<E>, Box<E>),
    F(Fun, Box<E>),
    /// A trozos; solo en la raíz de la expresión.
    Cases(Vec<Branch>),
}

pub fn int(n: i64) -> E {
    E::N(R::int(n as i128))
}
pub fn raw_pow(a: E, b: E) -> E {
    E::Pow(Box::new(a), Box::new(b))
}
pub fn f(fun: Fun, a: E) -> E {
    E::F(fun, Box::new(a))
}

impl E {
    pub fn num(&self) -> Option<R> {
        match self {
            E::N(r) => Some(*r),
            _ => None,
        }
    }
    pub fn has_x(&self) -> bool {
        match self {
            E::X | E::Cases(_) => true,
            E::N(_) | E::Pi | E::Euler => false,
            E::Add(v) | E::Mul(v) => v.iter().any(E::has_x),
            E::Pow(a, b) => a.has_x() || b.has_x(),
            E::F(_, a) => a.has_x(),
        }
    }
    /// Recorre la expresión y todas sus partes.
    pub fn walk(&self, visit: &mut dyn FnMut(&E)) {
        visit(self);
        match self {
            E::Add(v) | E::Mul(v) => v.iter().for_each(|t| t.walk(visit)),
            E::Pow(a, b) => {
                a.walk(visit);
                b.walk(visit);
            }
            E::F(_, a) => a.walk(visit),
            E::Cases(v) => v.iter().for_each(|t| t.e.walk(visit)),
            _ => {}
        }
    }
    /// Sustituye x por otra expresión.
    pub fn subst(&self, by: &E) -> E {
        match self {
            E::X => by.clone(),
            E::Add(v) => E::Add(v.iter().map(|t| t.subst(by)).collect()),
            E::Mul(v) => E::Mul(v.iter().map(|t| t.subst(by)).collect()),
            E::Pow(a, b) => raw_pow(a.subst(by), b.subst(by)),
            E::F(g, a) => f(*g, a.subst(by)),
            other => other.clone(),
        }
    }
}

// ───────────── Lectura ─────────────

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(R),
    Name(String),
    Op(char),
}

fn lex(s: &str) -> Result<Vec<Tok>, String> {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch.is_ascii_digit() {
            let mut n: i128 = 0;
            let mut d: i128 = 1;
            let mut dec = false;
            while i < c.len() {
                if let Some(v) = c[i].to_digit(10) {
                    n = n.checked_mul(10).and_then(|n| n.checked_add(v as i128)).ok_or("number too long")?;
                    if dec {
                        d = d.checked_mul(10).ok_or("too many decimal places")?;
                    }
                } else if (c[i] == '.' || c[i] == ',') && !dec && i + 1 < c.len() && c[i + 1].is_ascii_digit() {
                    dec = true;
                } else {
                    break;
                }
                i += 1;
            }
            out.push(Tok::Num(R::new(n, d).ok_or("invalid number")?));
        } else if ch == 'π' {
            out.push(Tok::Name("pi".into()));
            i += 1;
        } else if ch.is_alphabetic() {
            let mut w = String::new();
            while i < c.len() && c[i].is_alphabetic() && c[i] != 'π' {
                w.push(c[i]);
                i += 1;
            }
            // «xsin» o «ex» se parten en nombres conocidos
            let mut rest = w.as_str();
            const NAMES: [&str; 19] = [
                "arcsin", "arccos", "arctan", "sqrt", "root", "asin", "acos", "atan", "abs", "sen", "sin", "cos", "tan",
                "log", "exp", "ln", "pi", "tg", "x",
            ];
            while !rest.is_empty() {
                if let Some(n) = NAMES.iter().find(|n| rest.starts_with(**n)) {
                    out.push(Tok::Name((*n).into()));
                    rest = &rest[n.len()..];
                } else if rest.starts_with('e') {
                    out.push(Tok::Name("e".into()));
                    rest = &rest[1..];
                } else {
                    return Err(format!("cannot read '{w}' (the variable must be x)"));
                }
            }
        } else {
            let op = match ch {
                '−' => '-',
                '·' | '⋅' | '×' | '∗' => '*',
                '÷' => '/',
                '[' | '{' => '(',
                ']' | '}' => ')',
                o => o,
            };
            if !"+-*/^()|_,".contains(op) {
                return Err(format!("unknown symbol: '{ch}'"));
            }
            out.push(Tok::Op(op));
            i += 1;
        }
    }
    Ok(out)
}

struct P {
    t: Vec<Tok>,
    i: usize,
    bars: usize,
}

impl P {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(&Tok::Op(c)) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn need(&mut self, c: char) -> Result<(), String> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(format!("missing '{c}'"))
        }
    }
    fn sum(&mut self) -> Result<E, String> {
        let mut terms = Vec::new();
        let mut neg = false;
        loop {
            if self.eat('-') {
                neg = !neg;
                continue;
            }
            if self.eat('+') {
                continue;
            }
            let t = self.product()?;
            terms.push(if neg { E::Mul(vec![int(-1), t]) } else { t });
            if self.eat('+') {
                neg = false;
            } else if self.eat('-') {
                neg = true;
            } else {
                break;
            }
        }
        Ok(if terms.len() == 1 { terms.pop().unwrap() } else { E::Add(terms) })
    }
    fn starts_atom(&self) -> bool {
        match self.peek() {
            Some(Tok::Num(_)) | Some(Tok::Name(_)) | Some(Tok::Op('(')) => true,
            Some(Tok::Op('|')) => self.bars == 0,
            _ => false,
        }
    }
    fn product(&mut self) -> Result<E, String> {
        let mut factors = vec![self.unary()?];
        loop {
            if self.eat('*') {
                factors.push(self.unary()?);
            } else if self.eat('/') {
                let d = self.unary()?;
                factors.push(raw_pow(d, int(-1)));
            } else if self.starts_atom() {
                factors.push(self.power()?);
            } else {
                break;
            }
        }
        Ok(if factors.len() == 1 { factors.pop().unwrap() } else { E::Mul(factors) })
    }
    fn unary(&mut self) -> Result<E, String> {
        if self.eat('-') {
            Ok(E::Mul(vec![int(-1), self.unary()?]))
        } else {
            self.eat('+');
            self.power()
        }
    }
    fn power(&mut self) -> Result<E, String> {
        let base = self.atom()?;
        if self.eat('^') {
            let ex = self.unary()?;
            Ok(if base == E::Euler { raw_pow(E::Euler, ex) } else { raw_pow(base, ex) })
        } else {
            Ok(base)
        }
    }
    fn paren(&mut self) -> Result<E, String> {
        self.need('(')?;
        let e = self.sum()?;
        self.need(')')?;
        Ok(e)
    }
    fn atom(&mut self) -> Result<E, String> {
        let tok = self.peek().cloned().ok_or("the formula is incomplete")?;
        self.i += 1;
        match tok {
            Tok::Num(r) => Ok(E::N(r)),
            Tok::Op('(') => {
                let saved = std::mem::replace(&mut self.bars, 0);
                let e = self.sum()?;
                self.bars = saved;
                self.need(')')?;
                Ok(e)
            }
            Tok::Op('|') => {
                self.bars += 1;
                let e = self.sum()?;
                self.bars -= 1;
                self.need('|')?;
                Ok(f(Fun::Abs, e))
            }
            Tok::Name(n) => self.named(&n),
            Tok::Op(o) => Err(format!("unexpected '{o}'")),
        }
    }
    fn named(&mut self, n: &str) -> Result<E, String> {
        let fun = match n {
            "x" => return Ok(E::X),
            "e" => return Ok(E::Euler),
            "pi" => return Ok(E::Pi),
            "sqrt" => {
                let a = self.paren()?;
                return Ok(raw_pow(a, E::N(R::new(1, 2).unwrap())));
            }
            "exp" => {
                let a = self.paren()?;
                return Ok(raw_pow(E::Euler, a));
            }
            "root" => {
                self.need('(')?;
                let n = self.sum()?;
                self.need(',')?;
                let a = self.sum()?;
                self.need(')')?;
                let n = simplify(&n).num().filter(|r| r.is_int() && r.n > 1).ok_or("the root index must be a natural number")?;
                return Ok(raw_pow(a, E::N(R::new(1, n.n).unwrap())));
            }
            "ln" => Fun::Ln,
            "log" => {
                let mut base = 10;
                if self.eat('_') {
                    match self.atom()? {
                        E::N(r) if r.is_int() && r.n > 1 && r.n < 1000 => base = r.n as u32,
                        E::Euler => base = 0,
                        _ => return Err("unsupported logarithm base".into()),
                    }
                }
                if base == 0 {
                    Fun::Ln
                } else {
                    Fun::Log(base)
                }
            }
            "sin" | "sen" => Fun::Sin,
            "cos" => Fun::Cos,
            "tan" | "tg" => Fun::Tan,
            "asin" | "arcsin" => Fun::Asin,
            "acos" | "arccos" => Fun::Acos,
            "atan" | "arctan" => Fun::Atan,
            "abs" => Fun::Abs,
            _ => return Err(format!("unknown name: {n}")),
        };
        // sen^2(x), ln x, sen 2x
        let exp = if self.eat('^') { Some(self.atom()?) } else { None };
        let arg = if self.peek() == Some(&Tok::Op('(')) {
            self.paren()?
        } else {
            let mut v = vec![self.power()?];
            while matches!(self.peek(), Some(Tok::Num(_))) || matches!(self.peek(), Some(Tok::Name(n)) if n == "x" || n == "pi") {
                v.push(self.power()?);
            }
            if v.len() == 1 {
                v.pop().unwrap()
            } else {
                E::Mul(v)
            }
        };
        let r = f(fun, arg);
        Ok(match exp {
            Some(k) => raw_pow(r, k),
            None => r,
        })
    }
}

/// Lee la fórmula tal cual, sin simplificar (de ahí sale el dominio).
pub fn parse(s: &str) -> Result<E, String> {
    if let Some(i) = s.find("cases:") {
        return parse_cases(&s[i + 6..]);
    }
    let mut t = lex(s)?;
    // «f(x) =», «y =»
    if let Some(p) = s.rfind('=') {
        t = lex(&s[p + 1..])?;
    }
    if t.len() > 200 {
        return Err("formula too long".into());
    }
    let mut p = P { t, i: 0, bars: 0 };
    let e = p.sum()?;
    if p.i < p.t.len() {
        return Err("unexpected input at the end of the formula".into());
    }
    Ok(e)
}

// ───────────── Simplificación ─────────────

pub fn add(terms: Vec<E>) -> E {
    let mut flat = Vec::new();
    for t in terms {
        match t {
            E::Add(v) => flat.extend(v),
            o => flat.push(o),
        }
    }
    let mut k = R::int(0);
    let mut parts: Vec<(E, R)> = Vec::new();
    for t in flat {
        if let E::N(r) = t {
            match k.add(r) {
                Some(s) => k = s,
                None => parts.push((E::N(r), R::int(1))),
            }
            continue;
        }
        let (c, core) = split_coef(&t);
        match parts.iter_mut().find(|p| p.0 == core) {
            Some(p) => match p.1.add(c) {
                Some(s) => p.1 = s,
                None => parts.push((core, c)),
            },
            None => parts.push((core, c)),
        }
    }
    let mut out: Vec<E> = parts
        .into_iter()
        .filter(|p| p.1.n != 0)
        .map(|(core, c)| if c == R::int(1) { core } else { mul(vec![E::N(c), core]) })
        .collect();
    if k.n != 0 {
        out.push(E::N(k));
    }
    match out.len() {
        0 => int(0),
        1 => out.pop().unwrap(),
        _ => E::Add(out),
    }
}

/// Separa el coeficiente numérico de un producto.
pub fn split_coef(t: &E) -> (R, E) {
    if let E::Mul(v) = t {
        if let Some(c) = v[0].num() {
            let rest = v[1..].to_vec();
            let core = if rest.len() == 1 { rest[0].clone() } else { E::Mul(rest) };
            return (c, core);
        }
    }
    (R::int(1), t.clone())
}

pub fn base_exp(t: &E) -> (E, E) {
    match t {
        E::Pow(a, b) => ((**a).clone(), (**b).clone()),
        o => (o.clone(), int(1)),
    }
}

pub fn mul(factors: Vec<E>) -> E {
    let mut flat = Vec::new();
    for t in factors {
        match t {
            E::Mul(v) => flat.extend(v),
            o => flat.push(o),
        }
    }
    let mut k = R::int(1);
    let mut parts: Vec<(E, Vec<E>)> = Vec::new();
    for t in flat {
        if let E::N(r) = t {
            if let Some(s) = k.mul(r) {
                k = s;
                continue;
            }
        }
        let (b, e) = base_exp(&t);
        match parts.iter_mut().find(|p| p.0 == b) {
            Some(p) => p.1.push(e),
            None => parts.push((b, vec![e])),
        }
    }
    if k.n == 0 {
        return int(0);
    }
    let mut out = Vec::new();
    for (b, es) in parts {
        let p = pow(b, add(es));
        match p {
            E::N(r) => match k.mul(r) {
                Some(s) => k = s,
                None => out.push(E::N(r)),
            },
            E::Mul(v) => out.extend(v),
            o => out.push(o),
        }
    }
    out.sort_by(|a, b| rank(a).cmp(&rank(b)));
    if k != R::int(1) || out.is_empty() {
        out.insert(0, E::N(k));
    }
    if out.len() == 1 {
        out.pop().unwrap()
    } else {
        E::Mul(out)
    }
}

/// Orden de escritura de los factores.
fn rank(e: &E) -> u8 {
    match base_exp(e).0 {
        E::N(_) => 0,
        E::Pi => 1,
        E::X => 2,
        E::Add(_) => 3,
        E::F(..) => 4,
        E::Euler => 5,
        _ => 3,
    }
}

pub fn pow(a: E, b: E) -> E {
    if let Some(e) = b.num() {
        if e.n == 0 {
            return int(1);
        }
        if e == R::int(1) {
            return a;
        }
        if let Some(r) = a.num() {
            if e.is_int() && e.n.abs() <= 12 && !(r.n == 0 && e.n < 0) {
                if let Some(v) = r.powi(e.n as i32) {
                    return E::N(v);
                }
            }
            if e.d == 2 && r.n >= 0 {
                if let (Some(n), Some(d)) = (R::isqrt(r.n), R::isqrt(r.d)) {
                    return pow(E::N(R::new(n, d).unwrap()), E::N(R::int(e.n)));
                }
            }
        }
        if e.is_int() {
            match &a {
                E::Pow(x, y) => return pow((**x).clone(), mul(vec![(**y).clone(), b])),
                E::Mul(v) => return mul(v.iter().map(|t| pow(t.clone(), b.clone())).collect()),
                _ => {}
            }
        }
    }
    if a == E::Euler {
        if let E::F(Fun::Ln, g) = &b {
            return (**g).clone();
        }
    }
    if a.num() == Some(R::int(1)) {
        return int(1);
    }
    raw_pow(a, b)
}

pub fn simplify(e: &E) -> E {
    match e {
        E::Add(v) => add(v.iter().map(simplify).collect()),
        E::Mul(v) => mul(v.iter().map(simplify).collect()),
        E::Pow(a, b) => pow(simplify(a), simplify(b)),
        E::F(g, a) => {
            let a = simplify(a);
            match (g, &a) {
                (Fun::Ln, E::Euler) => int(1),
                (Fun::Ln, E::Pow(b, x)) if **b == E::Euler => (**x).clone(),
                (Fun::Ln, E::N(r)) if *r == R::int(1) => int(0),
                (Fun::Abs, E::N(r)) => E::N(if r.n < 0 { r.neg() } else { *r }),
                _ => f(*g, a),
            }
        }
        E::Cases(v) => E::Cases(v.iter().map(|t| Branch { e: simplify(&t.e), ..t.clone() }).collect()),
        other => other.clone(),
    }
}

// ───────────── Derivada ─────────────

fn neg1(a: E) -> E {
    pow(a, int(-1))
}

pub fn diff(e: &E) -> E {
    if !e.has_x() {
        return int(0);
    }
    match e {
        E::X => int(1),
        E::Cases(v) => crate::cases::diff_cases(v),
        E::Add(v) => add(v.iter().map(diff).collect()),
        E::Mul(v) => add((0..v.len())
            .map(|i| mul(v.iter().enumerate().map(|(j, t)| if i == j { diff(t) } else { t.clone() }).collect()))
            .collect()),
        E::Pow(a, b) => {
            let (a, b) = ((**a).clone(), (**b).clone());
            if !b.has_x() {
                mul(vec![b.clone(), pow(a.clone(), add(vec![b, int(-1)])), diff(&a)])
            } else if !a.has_x() {
                let ln = if a == E::Euler { int(1) } else { f(Fun::Ln, a.clone()) };
                mul(vec![e.clone(), ln, diff(&b)])
            } else {
                let d = add(vec![mul(vec![diff(&b), f(Fun::Ln, a.clone())]), mul(vec![b, diff(&a), neg1(a)])]);
                mul(vec![e.clone(), d])
            }
        }
        E::F(g, a) => {
            let a = (**a).clone();
            let half = E::N(R::new(-1, 2).unwrap());
            let one_minus = |a: &E| add(vec![int(1), mul(vec![int(-1), pow(a.clone(), int(2))])]);
            let outer = match g {
                Fun::Ln => neg1(a.clone()),
                Fun::Log(b) => neg1(mul(vec![a.clone(), f(Fun::Ln, int(*b as i64))])),
                Fun::Sin => f(Fun::Cos, a.clone()),
                Fun::Cos => mul(vec![int(-1), f(Fun::Sin, a.clone())]),
                Fun::Tan => pow(f(Fun::Cos, a.clone()), int(-2)),
                Fun::Asin => pow(one_minus(&a), half),
                Fun::Acos => mul(vec![int(-1), pow(one_minus(&a), half)]),
                Fun::Atan => neg1(add(vec![int(1), pow(a.clone(), int(2))])),
                Fun::Abs => mul(vec![f(Fun::Abs, a.clone()), neg1(a.clone())]),
            };
            mul(vec![outer, diff(&a)])
        }
        _ => int(0),
    }
}

// ───────────── Un solo cociente ─────────────

/// Reescribe como producto de potencias, sacando factor común en las sumas: así se ven los ceros.
pub fn together(e: &E) -> E {
    match e {
        E::Mul(v) => mul(v.iter().map(together).collect()),
        E::Pow(a, b) => pow(together(a), (**b).clone()),
        E::F(g, a) => f(*g, together(a)),
        E::Add(v) => {
            let terms: Vec<(R, Vec<(E, E)>)> = v
                .iter()
                .map(|t| {
                    let t = together(t);
                    let (c, core) = split_coef(&t);
                    let fs = match core {
                        E::Mul(v) => v,
                        E::N(r) => return (c.mul(r).unwrap_or(c), Vec::new()),
                        o => vec![o],
                    };
                    // x^(x − 1) cuenta como x^x · x^(−1)
                    let split = |t: &E| -> Vec<(E, E)> {
                        let (b, x) = base_exp(t);
                        if let E::Add(v) = &x {
                            if let Some(k) = v.last().and_then(E::num).filter(|_| x.has_x()) {
                                return vec![(b.clone(), add(v[..v.len() - 1].to_vec())), (b, E::N(k))];
                            }
                        }
                        vec![(b, x)]
                    };
                    (c, fs.iter().flat_map(split).collect())
                })
                .collect();
            // Factor común: cada base con su exponente menor (los negativos forman el denominador)
            let mut bases: Vec<E> = Vec::new();
            for t in &terms {
                for (b, x) in &t.1 {
                    if x.num().is_some() && !bases.contains(b) {
                        bases.push(b.clone());
                    }
                }
            }
            let mut common: Vec<(E, R)> = Vec::new();
            for b in bases {
                let mut min: Option<R> = None;
                for t in &terms {
                    let x = t.1.iter().find(|p| p.0 == b).and_then(|p| p.1.num()).unwrap_or(R::int(0));
                    if min.map_or(true, |m| x.to_f64() < m.to_f64()) {
                        min = Some(x);
                    }
                }
                let m = min.unwrap_or(R::int(0));
                if m.n != 0 {
                    common.push((b, m));
                }
            }
            // Potencias con x en el exponente (e^x, x^x) comunes a todos los términos
            let shared: Vec<(E, E)> = terms[0]
                .1
                .iter()
                .filter(|p| p.1.has_x() && terms.iter().all(|t| t.1.contains(p)))
                .cloned()
                .collect();
            let rest = add(terms
                .iter()
                .map(|(c, fs)| {
                    let mut out = vec![E::N(*c)];
                    for (b, x) in fs {
                        if !shared.iter().any(|p| p.0 == *b && p.1 == *x) && !common.iter().any(|p| p.0 == *b) {
                            out.push(pow(b.clone(), x.clone()));
                        }
                    }
                    for (b, m) in &common {
                        let x = fs.iter().find(|p| p.0 == *b).map(|p| p.1.clone()).unwrap_or(int(0));
                        out.push(pow(b.clone(), add(vec![x, E::N(m.neg())])));
                    }
                    expand(&mul(out))
                })
                .collect());
            let mut out = vec![rest];
            for (b, m) in common {
                out.push(pow(b, E::N(m)));
            }
            for (b, x) in shared {
                out.push(pow(b, x));
            }
            mul(out)
        }
        E::Cases(v) => E::Cases(v.iter().map(|t| Branch { e: together(&t.e), ..t.clone() }).collect()),
        o => o.clone(),
    }
}

/// Desarrolla productos de sumas (solo potencias enteras pequeñas).
pub fn expand(e: &E) -> E {
    match e {
        E::Add(v) => add(v.iter().map(expand).collect()),
        E::Mul(v) => {
            let mut acc = vec![int(1)];
            for t in v {
                let t = expand(t);
                let parts = match t {
                    E::Add(p) => p,
                    o => vec![o],
                };
                if acc.len() * parts.len() > 64 {
                    return e.clone();
                }
                acc = acc.iter().flat_map(|a| parts.iter().map(move |p| mul(vec![a.clone(), p.clone()]))).collect();
            }
            add(acc)
        }
        E::Pow(a, b) => match b.num() {
            Some(k) if k.is_int() && k.n >= 2 && k.n <= 4 && matches!(**a, E::Add(_)) => {
                expand(&E::Mul(vec![(**a).clone(); k.n as usize]))
            }
            _ => e.clone(),
        },
        o => o.clone(),
    }
}

// ───────────── Escritura en Typst ─────────────

fn rat_typ(r: R) -> String {
    if r.d == 1 {
        format!("{}", r.n)
    } else if r.n < 0 {
        format!("-frac({}, {})", -r.n, r.d)
    } else {
        format!("frac({}, {})", r.n, r.d)
    }
}

fn group(e: &E) -> String {
    match e {
        E::Add(_) => format!("({})", to_typ(e)),
        _ => to_typ(e),
    }
}

fn product(v: &[E]) -> String {
    let mut s = String::new();
    for (i, t) in v.iter().enumerate() {
        let mut p = if v.len() > 1 { group(t) } else { to_typ(t) };
        if i > 0 {
            if p.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
                s.push_str(" dot ");
                if p.starts_with('-') {
                    p = format!("({p})");
                }
            } else {
                s.push(' ');
            }
        }
        s.push_str(&p);
    }
    s
}

fn cases_typ(v: &[Branch]) -> String {
    let n = |x: f64| crate::exact::show(x, 1e-10).s;
    let mut rows: Vec<String> = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let t = &v[i];
        let next = v.get(i + 1);
        // Dos trozos iguales a los lados de un punto: «x ≠ c»
        let hole = next.map_or(false, |u| u.e == t.e && u.a == t.b && !t.inb && !u.ina && !t.a.is_finite() && !u.b.is_finite());
        let c = if hole {
            format!("x != {}", n(t.b))
        } else if t.a == t.b {
            format!("x = {}", n(t.a))
        } else if !t.a.is_finite() && !t.b.is_finite() {
            "x in RR".into()
        } else if !t.a.is_finite() {
            format!("x {} {}", if t.inb { "<=" } else { "<" }, n(t.b))
        } else if !t.b.is_finite() {
            format!("x {} {}", if t.ina { ">=" } else { ">" }, n(t.a))
        } else {
            format!("{} {} x {} {}", n(t.a), if t.ina { "<=" } else { "<" }, if t.inb { "<=" } else { "<" }, n(t.b))
        };
        rows.push(format!("{} &\"si \" {c}", to_typ(&t.e)));
        i += if hole { 2 } else { 1 };
    }
    format!("cases({})", rows.join(", "))
}

pub fn to_typ(e: &E) -> String {
    match e {
        E::Cases(v) => cases_typ(v),
        E::N(r) => rat_typ(*r),
        E::Pi => "pi".into(),
        E::Euler => "e".into(),
        E::X => "x".into(),
        E::Add(v) => {
            let mut s = String::new();
            for t in v {
                let p = to_typ(t);
                if s.is_empty() {
                    s = p;
                } else if let Some(rest) = p.strip_prefix('-') {
                    s.push_str(" - ");
                    s.push_str(rest);
                } else {
                    s.push_str(" + ");
                    s.push_str(&p);
                }
            }
            s
        }
        E::Mul(v) => {
            let mut num = Vec::new();
            let mut den = Vec::new();
            let mut sign = "";
            for t in v {
                match t {
                    E::N(r) => {
                        if r.n < 0 {
                            sign = "-";
                        }
                        if r.n.abs() != 1 {
                            num.push(E::N(R::int(r.n.abs())));
                        }
                        if r.d != 1 {
                            den.push(E::N(R::int(r.d)));
                        }
                    }
                    E::Pow(b, x) if x.num().map_or(false, |k| k.n < 0) => {
                        den.push(pow((**b).clone(), E::N(x.num().unwrap().neg())));
                    }
                    o => num.push(o.clone()),
                }
            }
            let n = if num.is_empty() { "1".to_string() } else { product(&num) };
            if den.is_empty() {
                format!("{sign}{n}")
            } else {
                format!("{sign}frac({n}, {})", product(&den))
            }
        }
        E::Pow(a, b) => {
            if let Some(k) = b.num() {
                if k.n < 0 {
                    return format!("frac(1, {})", to_typ(&pow((**a).clone(), E::N(k.neg()))));
                }
                if k.n == 1 && k.d == 2 {
                    return format!("sqrt({})", to_typ(a));
                }
                if k.n == 1 && k.d > 2 {
                    return format!("root({}, {})", k.d, to_typ(a));
                }
            }
            let base = match &**a {
                E::X | E::Euler | E::Pi => to_typ(a),
                E::N(r) if r.d == 1 && r.n >= 0 => to_typ(a),
                E::F(Fun::Abs, _) => to_typ(a),
                _ => format!("({})", to_typ(a)),
            };
            format!("{base}^({})", to_typ(b))
        }
        E::F(g, a) => {
            let name = match g {
                Fun::Ln => "ln".to_string(),
                Fun::Log(10) => "log".to_string(),
                Fun::Log(b) => format!("log_({b})"),
                Fun::Sin => sine("\"sen\"", "sin"),
                Fun::Cos => "cos".to_string(),
                Fun::Tan => "tan".to_string(),
                Fun::Asin => sine("\"arcsen\"", "arcsin"),
                Fun::Acos => "arccos".to_string(),
                Fun::Atan => "arctan".to_string(),
                Fun::Abs => return format!("abs({})", to_typ(a)),
            };
            format!("{name} ({})", to_typ(a))
        }
    }
}

fn sine(sen: &str, sin: &str) -> String {
    if crate::exact::SIN.load(std::sync::atomic::Ordering::Relaxed) { sin } else { sen }.to_string()
}
