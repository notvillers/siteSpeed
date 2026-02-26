use once_cell::sync::Lazy;
use prometheus::{Encoder, Histogram, TextEncoder};

pub static FIRST_BYTE_HISTOGRAM: Lazy<Histogram> = Lazy::new(|| {
    Histogram::with_opts(
        prometheus::HistogramOpts::new(
            "first_byte_seconds",
            "Time to first byte",
        )
    ).unwrap()
});

pub fn metrics_handler() -> String {
    let encoder = TextEncoder::new();
    let metric_families = prometheus::gather();
    let mut buffer = vec![];
    encoder.encode(&metric_families, &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}