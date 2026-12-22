use super::convert::convert;
use super::diagnostic::Diagnostic;
use super::reader::Dialect;
use super::source_map::Segment;
use super::{check, compile_dialect, usage};
use crate::language::keywords::{javascript_keyword, Vocabulary};

pub fn upgrade(source: &str) -> Result<String, Vec<Diagnostic>> {
    let javascript = compile_dialect(source, Dialect::Legacy, true, &|_| None)?;
    convert(&javascript.code).map_err(|diagnostics| {
        diagnostics
            .into_iter()
            .map(|diagnostic| relocate(diagnostic, &javascript.segments))
            .collect()
    })
}

pub fn is_legacy(source: &str) -> bool {
    let uses_only = |dialect, other: &Vocabulary| {
        usage(source, dialect)
            .iter()
            .any(|word| other.find(word).is_none() && javascript_keyword(word).is_none())
    };
    let is_current =
        uses_only(Dialect::NullScript, Vocabulary::legacy()) && check(source).is_empty();
    !is_current && uses_only(Dialect::Legacy, Vocabulary::current())
}

fn relocate(mut diagnostic: Diagnostic, segments: &[Segment]) -> Diagnostic {
    let position = (diagnostic.line - 1, diagnostic.column - 1);
    let index = segments
        .partition_point(|segment| (segment.generated_line, segment.generated_column) <= position);
    if let Some(segment) = index.checked_sub(1).and_then(|index| segments.get(index)) {
        diagnostic.line = segment.source_line + 1;
        diagnostic.column = segment.source_column + 1;
    }
    diagnostic
}
