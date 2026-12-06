
pub fn line_total(price: f64, qty: f64) -> f64 {
    let mut q: f64 = qty;
    if (q < 0.0) {
        q = 0.0;
    }
    return (price * q);
}

pub fn apply_pct_discount(price: f64, pct: f64) -> f64 {
    let mut p: f64 = pct;
    if (p < 0.0) {
        p = 0.0;
    }
    if (p > 100.0) {
        p = 100.0;
    }
    return (price * ((100.0 - p) / 100.0));
}

pub fn subtotals_match(sum: f64, claimed: f64, tolerance: f64) -> bool {
    let mut diff: f64 = (sum - claimed);
    if (diff < 0.0) {
        diff = (0.0 - diff);
    }
    return (diff <= tolerance);
}

pub fn strain_only_mismatch(sum: f64, claimed: f64, tolerance: f64) -> bool {
    let mut ok: bool = subtotals_match(sum, claimed, tolerance);
    if ok {
        return false;
    }
    return true;
}

