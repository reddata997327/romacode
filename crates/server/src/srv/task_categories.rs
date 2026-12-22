//! Task categories (Roma: server/task_categories.rs): the fixed category
//! vocabulary tasks carry (recon | exploit | report | custom), a plain
//! label set — no enforcement layer.

pub const CATEGORIES: [&str; 4] = ["recon", "exploit", "report", "custom"];

pub fn is_valid(cat: &str) -> bool {
    CATEGORIES.contains(&cat)
}

pub fn normalize(cat: &str) -> String {
    let c = cat.trim().to_lowercase();
    if is_valid(&c) {
        c
    } else {
        "custom".into()
    }
}
