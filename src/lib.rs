//! autoplot: de una fórmula al estudio completo y la curva, como JSON.

pub mod cases;
pub mod exact;
pub mod expr;
pub mod multi;
pub mod num;
pub mod plot;
pub mod rat;
pub mod study;
pub mod zeros;

use exact::{show, Num};
use expr::to_typ;
use study::{Lim, Stretch, Study};

#[cfg(target_arch = "wasm32")]
wasm_minimal_protocol::initiate_protocol!();

/// Las gráficas de una o varias funciones (separadas por \u{1}). `mode`: palabras «estudio», «areas», «x:a:b» e
/// «y:a:b» (ventana fijada a mano), «point» (decimales con punto), «sin» (en vez de «sen»), «p:x:y» (puntos añadidos que la ventana debe abarcar) y «exacto».
#[cfg_attr(target_arch = "wasm32", wasm_minimal_protocol::wasm_func)]
pub fn plot_all(formulas: &[u8], mode: &[u8]) -> Result<Vec<u8>, String> {
    let text = std::str::from_utf8(formulas).map_err(|_| "invalid text")?;
    let mode = std::str::from_utf8(mode).unwrap_or("");
    exact::QUICK.store(!mode.contains("estudio") && !mode.contains("exacto"), std::sync::atomic::Ordering::Relaxed);
    let word = |w: &str| mode.split_whitespace().any(|t| t == w);
    exact::POINT.store(word("point"), std::sync::atomic::Ordering::Relaxed);
    exact::SIN.store(word("sin"), std::sync::atomic::Ordering::Relaxed);
    let mut all = Vec::new();
    for one in text.split('\u{1}') {
        let raw = expr::parse(one)?;
        let pieces = cases::without_abs(&raw);
        let s = study::study(pieces.as_ref().unwrap_or(&raw))?;
        let short = to_typ(&raw);
        let shown = match &pieces {
            Some(p) => format!("{short} = {}", to_typ(p)),
            None => short.clone(),
        };
        all.push((short, shown, s));
    }
    if all.len() > 4 {
        return Err("at most four functions at a time".into());
    }

    let numbers = |key: &str| -> Vec<(f64, f64)> {
        mode.split_whitespace()
            .filter_map(|t| t.strip_prefix(key))
            .filter_map(|t| t.split_once(':'))
            .filter_map(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?)))
            .filter(|p| p.0.is_finite() && p.1.is_finite())
            .collect()
    };
    let (fixed_x, fixed_y) = (numbers("x:").pop(), numbers("y:").pop());
    if fixed_x.is_some_and(|r| r.0 >= r.1) || fixed_y.is_some_and(|r| r.0 >= r.1) {
        return Err("the window goes from low to high: (from, to)".into());
    }
    let added = numbers("p:");

    // Puntos de corte y ventana común
    let windows: Vec<plot::Window> = all.iter().map(|a| plot::window(&a.2)).collect();
    let both = multi::union(&windows, &[]);
    let trig = all.iter().any(|a| a.2.period.is_some() || a.2.window_only.is_some());
    let mut complete = all.iter().all(|a| a.2.complete);
    let mut pairs = Vec::new();
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            let range = fixed_x.unwrap_or(if trig { both.x } else { (-200.0, 200.0) });
            pairs.push((i, j, multi::crossings(&all[i].2, &all[j].2, range, &mut complete)));
        }
    }
    let mut points: Vec<(f64, f64)> =
        pairs.iter().flat_map(|p| p.2.iter().map(|x| (*x, num::eval(&all[p.0].2.f, *x)))).collect();
    // Con muchísimos cortes (trigonométricas) no se agranda la ventana para verlos todos
    let mut wanted = added;
    if points.len() <= 8 {
        wanted.extend(&points);
    }
    let mut w = multi::union(&windows, &wanted);
    if let Some(x) = fixed_x {
        // Las alturas que tocan a la anchura pedida
        let hs: Vec<(f64, f64)> = all.iter().map(|a| plot::heights(&a.2, x.0, x.1, x.1 - x.0)).collect();
        let lo = hs.iter().fold(f64::INFINITY, |m, h| m.min(h.0));
        let hi = hs.iter().fold(f64::NEG_INFINITY, |m, h| m.max(h.1));
        w = plot::Window { x, y: (lo, hi) };
    }
    if let Some(y) = fixed_y {
        w.y = y;
    }
    points.retain(|p| p.0 >= w.x.0 && p.0 <= w.x.1);
    points.sort_by(|a, b| a.0.total_cmp(&b.0));

    let areas: Vec<Vec<f64>> = if mode.contains("areas") {
        pairs.iter().flat_map(|p| multi::areas(&all[p.0].2, &all[p.1].2, &p.2, &w)).collect()
    } else {
        Vec::new()
    };

    let funcs = list(&all, |a| json(&a.0, &a.1, &a.2, &w));
    // Las coordenadas de los cortes se enseñan siempre, así que se buscan sus formas exactas
    exact::QUICK.store(false, std::sync::atomic::Ordering::Relaxed);
    let crosses = list(&points, |p| format!("{{\"x\":{},\"y\":{}}}", num(&show(p.0, 1e-9)), num(&show(p.1, 1e-8))));
    let (xticks, yticks) = ticks(&w, trig);
    Ok(format!(
        "{{\"funcs\":{funcs},\"crosses\":{crosses},\"areas\":{},\"complete\":{complete},\"xrange\":[{},{}],\"yrange\":[{},{}],\"xticks\":{xticks},\"yticks\":{yticks}}}",
        list(&areas, |p| list(p, |t| format!("{:.5}", t))),
        n(w.x.0),
        n(w.x.1),
        n(w.y.0),
        n(w.y.1)
    )
    .into_bytes())
}

fn q(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
fn list<T>(v: impl IntoIterator<Item = T>, f: impl Fn(T) -> String) -> String {
    format!("[{}]", v.into_iter().map(f).collect::<Vec<_>>().join(","))
}
fn n(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".into()
    }
}

/// Un extremo de intervalo, que puede ser infinito.
fn end(v: f64) -> Num {
    if v.is_finite() {
        show(v, 1e-10)
    } else {
        Num { v, s: if v > 0.0 { "+oo".into() } else { "-oo".into() }, exact: true }
    }
}

fn num(x: &Num) -> String {
    format!("{{\"s\":{},\"v\":{},\"exact\":{}}}", q(&x.s), n(x.v), x.exact)
}

/// Lo que vale la derivada `h` en un punto crítico: "0", "+", "-" o "no" si no existe.
fn at(h: &expr::E, x: f64) -> String {
    if !x.is_finite() {
        return "null".into();
    }
    let v = num::eval(h, x);
    q(if !v.is_finite() { "no" } else if v.abs() < 1e-6 { "0" } else if v > 0.0 { "+" } else { "-" })
}

fn stretch(s: &Stretch, h: &expr::E) -> String {
    format!(
        "{{\"a\":{},\"b\":{},\"sign\":{},\"at_a\":{},\"at_b\":{}}}",
        num(&end(s.a)), num(&end(s.b)), s.sign, at(h, s.a), at(h, s.b)
    )
}

fn lim(l: &Lim) -> String {
    match l {
        Lim::Inf(s) => q(if *s > 0 { "+oo" } else { "-oo" }),
        Lim::Value(v) => q(&show(*v, 1e-7).s),
        Lim::None => "null".into(),
    }
}

fn ticks(w: &plot::Window, trig: bool) -> (String, String) {
    let xspan = w.x.1 - w.x.0;
    let yspan = w.y.1 - w.y.0;
    let pi = std::f64::consts::PI;
    let ticks = |lo: f64, hi: f64, step: f64, in_pi: bool| {
        let first = (lo / step).ceil() as i64;
        let last = (hi / step).floor() as i64;
        list((first..=last).filter(|k| *k != 0).take(40), |k| {
            let v = k as f64 * step;
            let label = if in_pi { show(v, 1e-9).s } else { show((v * 1e9).round() / 1e9, 1e-10).s };
            let label = if !in_pi && step < 1.0 { exact::decimal(v) } else { label };
            format!("[{},{}]", n(v), q(&label))
        })
    };
    let xticks = if trig {
        let step = [pi / 4.0, pi / 2.0, pi, 2.0 * pi, 4.0 * pi].into_iter().find(|t| xspan / t <= 9.0).unwrap_or(8.0 * pi);
        ticks(w.x.0, w.x.1, step, true)
    } else {
        ticks(w.x.0, w.x.1, plot::tick(xspan, 10.0), false)
    };
    let yticks = ticks(w.y.0, w.y.1, plot::tick(yspan, 7.0), false);

    (xticks, yticks)
}

fn json(short: &str, shown: &str, s: &Study, w: &plot::Window) -> String {
    let mut out: Vec<(&str, String)> = vec![
        ("formula", q(shown)),
        ("short", q(short)),
        ("d1", q(&to_typ(zeros::cancel(&s.d1).as_ref().unwrap_or(&s.d1)))),
        ("d2", q(&to_typ(zeros::cancel(&s.d2).as_ref().unwrap_or(&s.d2)))),
        (
            "domain",
            list(&s.domain, |p| format!("{{\"a\":{},\"b\":{},\"ina\":{},\"inb\":{}}}", num(&end(p.a)), num(&end(p.b)), p.ina, p.inb)),
        ),
        ("period", s.period.map_or("null".into(), |t| q(&show(t, 1e-8).s))),
        ("period_v", s.period.map_or("null".into(), n)),
        ("window_only", s.window_only.map_or("null".into(), |w| format!("[{},{}]", q(&show(w.0, 1e-9).s), q(&show(w.1, 1e-9).s)))),
        ("symmetry", s.symmetry.to_string()),
        ("zeros", list(s.zeros.iter().filter(|x| !s.zero_pieces.iter().any(|p| **x >= p.0 && **x <= p.1)), |x| num(&show(*x, 1e-10)))),
        ("zero_pieces", list(&s.zero_pieces, |p| format!("{{\"a\":{},\"b\":{}}}", num(&end(p.0)), num(&end(p.1))))),
        ("ycut", s.ycut.map_or("null".into(), |v| num(&show(v, 1e-10)))),
        ("sign", list(&s.sign, |t| stretch(t, &s.f))),
        (
            "vertical",
            list(&s.vertical, |v| format!("{{\"x\":{},\"left\":{},\"right\":{}}}", num(&show(v.0, 1e-10)), lim(&v.1), lim(&v.2))),
        ),
        ("holes", list(&s.holes, |h| format!("{{\"x\":{},\"y\":{}}}", num(&show(h.0, 1e-10)), num(&show(h.1, 1e-7))))),
        ("ends", list(&s.ends, |h| format!("{{\"x\":{},\"y\":{},\"closed\":{}}}", num(&show(h.0, 1e-10)), num(&show(h.1, 1e-7)), h.2))),
        ("horizontal", list(&s.horizontal, |a| format!("{{\"side\":{},\"y\":{}}}", a.side, num(&a.n)))),
        ("oblique", list(&s.oblique, |a| format!("{{\"side\":{},\"m\":{},\"n\":{}}}", a.side, num(&a.m), num(&a.n)))),
        ("at_inf", list(&s.at_inf, |a| format!("{{\"side\":{},\"lim\":{}}}", a.0, lim(&a.1)))),
        ("mono", list(&s.mono, |t| stretch(t, &s.d1))),
        ("extrema", list(&s.extrema, |e| format!("{{\"kind\":{},\"x\":{},\"y\":{}}}", e.0, num(&e.1.x), num(&e.1.y)))),
        ("curv", list(&s.curv, |t| stretch(t, &s.d2))),
        ("inflections", list(&s.inflections, |p| format!("{{\"x\":{},\"y\":{}}}", num(&p.x), num(&p.y)))),
        ("complete", s.complete.to_string()),
        ("curves", list(plot::curves(s, w), |p| list(p, |t| format!("{:.5}", t)))),
    ];
    let body = out.drain(..).map(|(k, v)| format!("\"{k}\":{v}")).collect::<Vec<_>>().join(",");
    format!("{{{body}}}")
}
