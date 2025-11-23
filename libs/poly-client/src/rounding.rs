
pub fn round_down(x: f64, sig_digits: i32) -> f64 {
    let factor = 10f64.powi(sig_digits);
    (x * factor).floor() / factor
}

pub fn round_normal(x: f64, sig_digits: i32) -> f64 {
    let factor = 10f64.powi(sig_digits);
    (x * factor).round() / factor
}

pub fn round_up(x: f64, sig_digits: i32) -> f64 {
    let factor = 10f64.powi(sig_digits);
    (x * factor).ceil() / factor
}

pub fn to_token_decimals(x: f64) -> u64 {
    let mut f = (10f64.powi(6)) * x;
    if decimal_places(f) > 0 {
        f = round_normal(f, 0);
    }
    f as u64
}

pub fn decimal_places(x: f64) -> i32 {
    let s = x.to_string();
    if !s.contains('.') {
        return 0;
    }
    s.split('.').last().unwrap_or("").len() as i32
}
