//! Racionales exactos. Si algo no cabe, las operaciones devuelven `None` y se sigue en coma flotante.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R {
    pub n: i128,
    pub d: i128,
}

impl PartialOrd for R {
    fn partial_cmp(&self, o: &R) -> Option<std::cmp::Ordering> {
        self.to_f64().partial_cmp(&o.to_f64())
    }
}

pub fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a as i128
}

impl R {
    pub fn new(n: i128, d: i128) -> Option<R> {
        if d == 0 || n == i128::MIN || d == i128::MIN {
            return None;
        }
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Some(R { n: s * n / g, d: s * d / g })
    }
    pub fn int(n: i128) -> R {
        R { n, d: 1 }
    }
    pub fn is_int(self) -> bool {
        self.d == 1
    }
    pub fn to_f64(self) -> f64 {
        self.n as f64 / self.d as f64
    }
    pub fn neg(self) -> R {
        R { n: -self.n, d: self.d }
    }
    pub fn add(self, o: R) -> Option<R> {
        let g = gcd(self.d, o.d);
        let n = self.n.checked_mul(o.d / g)?.checked_add(o.n.checked_mul(self.d / g)?)?;
        R::new(n, self.d.checked_mul(o.d / g)?)
    }
    pub fn sub(self, o: R) -> Option<R> {
        self.add(o.neg())
    }
    pub fn mul(self, o: R) -> Option<R> {
        let a = gcd(self.n, o.d).max(1);
        let b = gcd(o.n, self.d).max(1);
        R::new((self.n / a).checked_mul(o.n / b)?, (self.d / b).checked_mul(o.d / a)?)
    }
    pub fn div(self, o: R) -> Option<R> {
        self.mul(R::new(o.d, o.n)?)
    }
    pub fn powi(self, k: i32) -> Option<R> {
        let mut r = R::int(1);
        for _ in 0..k.unsigned_abs() {
            r = r.mul(self)?;
        }
        if k < 0 {
            R::int(1).div(r)
        } else {
            Some(r)
        }
    }
    /// Raíz cuadrada entera, solo si es exacta.
    pub fn isqrt(n: i128) -> Option<i128> {
        if n < 0 {
            return None;
        }
        let r = (n as f64).sqrt().round() as i128;
        (r.checked_mul(r)? == n).then_some(r)
    }
}
