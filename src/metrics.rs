use once_cell::sync::Lazy;
use prometheus::{Encoder, Histogram, TextEncoder, register_histogram};

// Registered with the default registry so `prometheus::gather()` includes it.
pub static FIRST_BYTE_HISTOGRAM: Lazy<Histogram> = Lazy::new(|| {
    register_histogram!("first_byte_seconds", "Time to first byte").unwrap()
});

pub fn metrics_handler() -> String {
    let encoder = TextEncoder::new();
    let metric_families = prometheus::gather();
    let mut buffer = vec![];
    encoder.encode(&metric_families, &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}