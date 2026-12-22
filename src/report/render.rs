use super::metrics::BuildReport;
use crate::errors::NullScriptError;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

pub const FILE_PREFIX: &str = "performance-report-";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Html,
    Json,
    Markdown,
    Text,
}

impl Format {
    pub const EXTENSIONS: [&'static str; 4] = ["html", "json", "md", "txt"];

    pub fn from_config(name: &str) -> Self {
        match name {
            "json" => Format::Json,
            "text" => Format::Text,
            _ => Format::Html,
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Format::Html => "html",
            Format::Json => "json",
            Format::Markdown => "md",
            Format::Text => "txt",
        }
    }
}

pub fn save(
    report: &BuildReport,
    directory: &Path,
    format: Format,
) -> Result<PathBuf, NullScriptError> {
    fs::create_dir_all(directory).map_err(|error| NullScriptError::writing(directory, error))?;
    let name = format!("{FILE_PREFIX}{}.{}", report.timestamp, format.extension());
    let path = directory.join(name);
    fs::write(&path, render(report, format)?)
        .map_err(|error| NullScriptError::writing(&path, error))?;
    Ok(path)
}

pub fn render(report: &BuildReport, format: Format) -> Result<String, NullScriptError> {
    match format {
        Format::Html => Ok(html(report)),
        Format::Markdown => Ok(markdown(report)),
        Format::Text => Ok(text(report)),
        Format::Json => serde_json::to_string_pretty(report)
            .map_err(|error| NullScriptError::message(error.to_string())),
    }
}

fn milliseconds(microseconds: u64) -> String {
    format!("{:.2}ms", microseconds as f64 / 1000.0)
}

fn format_timestamp(timestamp: u64) -> String {
    let (days, seconds) = (timestamp / 86_400, timestamp % 86_400);
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        seconds / 3_600,
        seconds / 60 % 60,
        seconds % 60
    )
}

fn summary(report: &BuildReport) -> [(&'static str, String); 5] {
    [
        (
            "Generated",
            format!(
                "{} by NullScript {}",
                format_timestamp(report.timestamp),
                report.nullscript_version
            ),
        ),
        ("Compile time", milliseconds(report.total_build_time_us)),
        ("Input", format!("{} bytes", report.total_input_size)),
        ("Output", format!("{} bytes", report.total_output_size)),
        ("Files", report.files.len().to_string()),
    ]
}

const COLUMNS: [&str; 6] = [
    "File",
    "Lines",
    "Input bytes",
    "Output bytes",
    "Compile time",
    "Decision points",
];

fn rows(report: &BuildReport) -> impl Iterator<Item = [String; 6]> + '_ {
    report.files.iter().map(|file| {
        [
            file.file_path.display().to_string(),
            file.line_count.to_string(),
            file.input_size_bytes.to_string(),
            file.output_size_bytes.to_string(),
            milliseconds(file.transpile_time_us),
            file.decision_points.to_string(),
        ]
    })
}

fn duplicate_lines(report: &BuildReport) -> impl Iterator<Item = String> + '_ {
    report.duplicates.iter().map(|duplicate| {
        let files: Vec<_> = duplicate
            .files
            .iter()
            .map(|file| file.display().to_string())
            .collect();
        format!("{} ({} bytes each)", files.join(", "), duplicate.size_bytes)
    })
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn html(report: &BuildReport) -> String {
    let facts: String = summary(report)
        .iter()
        .map(|(label, value)| format!("<dt>{label}</dt><dd>{}</dd>\n", escape_html(value)))
        .collect();
    let headers: String = COLUMNS
        .iter()
        .map(|column| format!("<th>{column}</th>"))
        .collect();
    let rows: String = rows(report)
        .map(|cells| {
            let cells: String = cells
                .iter()
                .map(|cell| format!("<td>{}</td>", escape_html(cell)))
                .collect();
            format!("<tr>{cells}</tr>\n")
        })
        .collect();
    let duplicates: String = duplicate_lines(report)
        .map(|line| format!("<li>{}</li>\n", escape_html(&line)))
        .collect();
    let duplicates = if duplicates.is_empty() {
        duplicates
    } else {
        format!("<h2>Identical files</h2>\n<ul>\n{duplicates}</ul>\n")
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>NullScript Performance Report</title>
<style>
body {{ font-family: system-ui, sans-serif; max-width: 60rem; margin: 2rem auto; padding: 0 1rem; color: #222; }}
dl {{ display: grid; grid-template-columns: max-content 1fr; gap: 0.25rem 1rem; }}
dt {{ font-weight: 600; }}
dd {{ margin: 0; }}
table {{ width: 100%; border-collapse: collapse; }}
th, td {{ padding: 0.5rem; text-align: left; border-bottom: 1px solid #ddd; }}
</style>
</head>
<body>
<h1>NullScript Performance Report</h1>
<dl>
{facts}</dl>
<h2>Files</h2>
<table>
<tr>{headers}</tr>
{rows}</table>
{duplicates}</body>
</html>
"#
    )
}

fn markdown(report: &BuildReport) -> String {
    let mut output = String::from("# NullScript Performance Report\n\n");
    for (label, value) in summary(report) {
        let _ = writeln!(output, "- **{label}:** {value}");
    }
    let _ = writeln!(
        output,
        "\n| {} |\n|{}",
        COLUMNS.join(" | "),
        " --- |".repeat(COLUMNS.len())
    );
    for cells in rows(report) {
        let _ = writeln!(
            output,
            "| {} |",
            cells.map(|cell| cell.replace('|', "\\|")).join(" | ")
        );
    }
    if !report.duplicates.is_empty() {
        output.push_str("\n## Identical files\n\n");
        for line in duplicate_lines(report) {
            let _ = writeln!(output, "- {line}");
        }
    }
    output
}

fn text(report: &BuildReport) -> String {
    let mut output =
        String::from("NullScript Performance Report\n=============================\n\n");
    for (label, value) in summary(report) {
        let _ = writeln!(output, "{label}: {value}");
    }
    output.push('\n');
    for [file, lines, input, produced, time, decisions] in rows(report) {
        let _ = writeln!(
            output,
            "{file}: {lines} lines, {input} bytes → {produced} bytes, {time}, {decisions} decision points"
        );
    }
    if !report.duplicates.is_empty() {
        output.push_str("\nIdentical files:\n");
        for line in duplicate_lines(report) {
            let _ = writeln!(output, "  {line}");
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::super::Recorder;
    use super::*;
    use crate::compiler::compile;
    use std::time::Duration;

    fn sample() -> BuildReport {
        let mut recorder = Recorder::default();
        for name in ["<img src=x onerror=alert(1)>.ns", "b.ns"] {
            let source = "whatever (a and b) c();";
            recorder.record(
                Path::new(name),
                source,
                compile(source).unwrap(),
                Duration::from_micros(1500),
            );
        }
        recorder.finish()
    }

    #[test]
    fn escapes_file_names() {
        let output = render(&sample(), Format::Html).unwrap();
        assert!(!output.contains("<img"));
        assert!(output.contains("&lt;img"));
    }

    #[test]
    fn formats_timestamps() {
        assert_eq!(format_timestamp(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(format_timestamp(951_827_696), "2000-02-29 12:34:56 UTC");
        assert_eq!(format_timestamp(1_798_761_599), "2026-12-31 23:59:59 UTC");
    }

    #[test]
    fn finds_identical_files() {
        let report = sample();
        assert_eq!(report.duplicates.len(), 1);
        assert_eq!(report.files[0].decision_points, 2);
        assert_eq!(report.total_build_time_us, 3000);
    }
}
