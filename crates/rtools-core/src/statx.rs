//! statx — RNG statistical battery: chi-square, runs, autocorrelation, KS.
//! Used by the casino/gaming category (cx-*).

/// Chi-square statistic against uniform expectation.
pub fn chi_square_uniform(observed: &[u64]) -> f64 {
    let n: u64 = observed.iter().sum();
    if n == 0 || observed.is_empty() { return 0.0; }
    let e = n as f64 / observed.len() as f64;
    observed.iter().map(|&o| { let d = o as f64 - e; d * d / e }).sum()
}

/// Chi-square against an expected vector.
pub fn chi_square(observed: &[u64], expected: &[f64]) -> f64 {
    observed.iter().zip(expected.iter())
        .filter(|(_, e)| **e > 0.0)
        .map(|(&o, e)| { let d = o as f64 - e; d * d / e }).sum()
}

/// Wald–Wolfowitz runs test on a ±1 sequence; returns (runs, z-score).
pub fn runs_test(seq: &[i8]) -> (usize, f64) {
    let n = seq.len();
    if n < 2 { return (0, 0.0); }
    let n1 = seq.iter().filter(|&&x| x > 0).count();
    let n2 = n - n1;
    if n1 == 0 || n2 == 0 { return (1, 0.0); }
    let mut runs = 1usize;
    for i in 1..n {
        if seq[i] != seq[i - 1] { runs += 1; }
    }
    let er = 2.0 * n1 as f64 * n2 as f64 / n as f64 + 1.0;
    let vr = 2.0 * n1 as f64 * n2 as f64 * (2.0 * n1 as f64 * n2 as f64 - n as f64)
        / ((n * n) as f64 * (n - 1) as f64);
    let z = if vr > 0.0 { (runs as f64 - er) / vr.sqrt() } else { 0.0 };
    (runs, z)
}

/// Lag-1..k autocorrelation coefficients.
pub fn autocorr(xs: &[f64], max_lag: usize) -> Vec<f64> {
    let n = xs.len();
    if n < 2 { return vec![]; }
    let mean = xs.iter().sum::<f64>() / n as f64;
    let var: f64 = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;
    if var <= 0.0 { return vec![0.0; max_lag]; }
    (1..=max_lag)
        .map(|lag| {
            if lag >= n { return 0.0; }
            let cov: f64 = xs[lag..].iter().zip(xs[..n - lag].iter())
                .map(|(a, b)| (a - mean) * (b - mean)).sum::<f64>() / n as f64;
            cov / var
        })
        .collect()
}

/// Kolmogorov–Smirnov D against Uniform(0,1).
pub fn ks_uniform(xs: &[f64]) -> f64 {
    let n = xs.len();
    if n == 0 { return 0.0; }
    let mut sorted = xs.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut d = 0.0f64;
    for (i, x) in sorted.iter().enumerate() {
        let cdf_hi = (i + 1) as f64 / n as f64;
        let cdf_lo = i as f64 / n as f64;
        d = d.max((cdf_hi - x).abs()).max((x - cdf_lo).abs());
    }
    d
}

/// Approximate chi-square p-value via Wilson–Hilferty transform.
pub fn chi2_pvalue(chi2: f64, df: usize) -> f64 {
    if df == 0 { return 0.0; }
    let d = df as f64;
    let z = ((chi2 / d).powf(1.0 / 3.0) - (1.0 - 2.0 / (9.0 * d))) / (2.0 / (9.0 * d)).sqrt();
    // two-sided normal approximation
    0.5 * erfc_approx(z / std::f64::consts::SQRT_2)
}

fn erfc_approx(x: f64) -> f64 {
    // Abramowitz–Stegun 7.1.26
    let t = 1.0 / (1.0 + 0.5 * x.abs());
    let poly = t * (-x * x - 1.26551223
        + t * (1.00002368
        + t * (0.37409196
        + t * (0.09678418
        + t * (-0.18628806
        + t * (0.27886807
        + t * (-1.13520398
        + t * (1.48851587
        + t * (-0.82215223
        + t * 0.17087277)))))))));
    let y = poly;
    if x >= 0.0 { y.clamp(0.0, 1.0) } else { 1.0 - y.clamp(0.0, 1.0) }
}

/// Bucketize f64 values in [0,1) into k bins.
pub fn bucketize(xs: &[f64], k: usize) -> Vec<u64> {
    let mut bins = vec![0u64; k];
    for &x in xs {
        let b = ((x.clamp(0.0, 0.999_999) * k as f64) as usize).min(k - 1);
        bins[b] += 1;
    }
    bins
}

/// Extract a numeric outcome stream from raw lines ("1.23", "0.42x", JSON numbers).
pub fn parse_outcomes(lines: &[&str]) -> Vec<f64> {
    let mut out = Vec::new();
    for l in lines {
        for tok in l.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')) {
            if tok.is_empty() { continue; }
            if let Ok(v) = tok.parse::<f64>() {
                if v.is_finite() { out.push(v); }
            }
        }
    }
    out
}
