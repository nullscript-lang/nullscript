use super::Finding;
use crate::compiler::{Diagnostic, Segment};

pub struct Locator<'a> {
    code: &'a str,
    line_starts: Vec<usize>,
    segments: &'a [Segment],
}

impl<'a> Locator<'a> {
    pub fn new(code: &'a str, segments: &'a [Segment]) -> Self {
        let line_starts = std::iter::once(0)
            .chain(code.match_indices('\n').map(|(index, _)| index + 1))
            .collect();
        Self {
            code,
            line_starts,
            segments,
        }
    }

    fn position(&self, offset: u32) -> (usize, usize) {
        let mut offset = (offset as usize).min(self.code.len());
        while !self.code.is_char_boundary(offset) {
            offset -= 1;
        }
        let line = self.line_starts.partition_point(|start| *start <= offset) - 1;
        let column = self.code[self.line_starts[line]..offset]
            .encode_utf16()
            .count();
        (line, column)
    }

    fn segment_before(&self, position: (usize, usize)) -> Option<&Segment> {
        let index = self.segments.partition_point(|segment| {
            (segment.generated_line, segment.generated_column) <= position
        });
        index
            .checked_sub(1)
            .and_then(|index| self.segments.get(index))
    }

    pub fn diagnostic(&self, finding: &Finding) -> Diagnostic {
        let start = self.position(finding.start);
        let last = self.position(finding.end.max(finding.start + 1) - 1);
        let first_segment = self.segment_before(start);
        let (line, column, minimum) = first_segment.map_or((start.0, start.1, 1), |segment| {
            (
                segment.source_line,
                segment.source_column,
                segment.source_length,
            )
        });
        let end_column = self
            .segment_before(last)
            .filter(|segment| segment.source_line == line)
            .map_or(column + minimum, |segment| {
                segment.source_column + segment.source_length
            });
        Diagnostic {
            severity: finding.severity,
            line: line + 1,
            column: column + 1,
            length: end_column.saturating_sub(column).max(1),
            code: finding.code,
            message: finding.message.clone(),
            help: finding.help.clone(),
        }
    }
}
