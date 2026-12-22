mod metrics;
mod render;

pub use metrics::{BuildReport, DuplicateFiles, FileMetrics, Recorder};
pub use render::{render, save, Format, FILE_PREFIX};
