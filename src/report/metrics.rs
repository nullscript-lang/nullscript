use crate::compiler::Compiled;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize)]
pub struct FileMetrics {
    pub file_path: PathBuf,
    pub input_size_bytes: usize,
    pub output_size_bytes: usize,
    pub transpile_time_us: u64,
    pub line_count: usize,
    pub decision_points: usize,
    pub imports: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DuplicateFiles {
    pub files: Vec<PathBuf>,
    pub size_bytes: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuildReport {
    pub timestamp: u64,
    pub nullscript_version: &'static str,
    pub total_build_time_us: u64,
    pub total_input_size: usize,
    pub total_output_size: usize,
    pub files: Vec<FileMetrics>,
    pub duplicates: Vec<DuplicateFiles>,
}

#[derive(Default)]
pub struct Recorder {
    files: Vec<FileMetrics>,
    contents: BTreeMap<String, Vec<PathBuf>>,
}

impl Recorder {
    pub fn record(&mut self, path: &Path, source: &str, compiled: Compiled, elapsed: Duration) {
        self.files.push(FileMetrics {
            file_path: path.to_path_buf(),
            input_size_bytes: source.len(),
            output_size_bytes: compiled.code.len(),
            transpile_time_us: u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX),
            line_count: source.lines().count(),
            decision_points: compiled.decision_points,
            imports: compiled.imports,
        });
        if !compiled.code.trim().is_empty() {
            self.contents
                .entry(compiled.code)
                .or_default()
                .push(path.to_path_buf());
        }
    }

    pub fn finish(mut self) -> BuildReport {
        self.files
            .sort_by_key(|file| Reverse(file.output_size_bytes));
        let duplicates = self
            .contents
            .into_iter()
            .filter(|(_, files)| files.len() > 1)
            .map(|(code, files)| DuplicateFiles {
                files,
                size_bytes: code.len(),
            })
            .collect();
        BuildReport {
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs()),
            nullscript_version: env!("CARGO_PKG_VERSION"),
            total_build_time_us: self.files.iter().map(|file| file.transpile_time_us).sum(),
            total_input_size: self.files.iter().map(|file| file.input_size_bytes).sum(),
            total_output_size: self.files.iter().map(|file| file.output_size_bytes).sum(),
            files: self.files,
            duplicates,
        }
    }
}
