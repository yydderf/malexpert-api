pub mod events;

use once_cell::sync::Lazy;

// runtime adjustable
pub static BASE_URL: Lazy<String> = Lazy::new(|| {
    std::env::var("MALEXP_BASE_URL")
        .unwrap_or_else(|_| "http://10.0.1.3:12344".to_string())
});

pub const RUN: &'static str = "/run";
pub const JOBS: &'static str = "/jobs";
// pub const EVENTS: &'static str = "/events";
pub const RESULTS: &'static str = "/results";
pub const CATALOG: &'static str = "/catalog";
pub const TEMP_GRAPH: &'static str = "/graph";
