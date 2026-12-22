use serde::Serialize;

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    pub generated_line: usize,
    pub generated_column: usize,
    pub source_line: usize,
    pub source_column: usize,
    pub source_length: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SourceMap<'a> {
    version: u8,
    file: &'a str,
    sources: [&'a str; 1],
    sources_content: [&'a str; 1],
    names: [&'a str; 0],
    mappings: String,
}

pub fn render(file: &str, source_path: &str, source: &str, segments: &[Segment]) -> String {
    let map = SourceMap {
        version: 3,
        file,
        sources: [source_path],
        sources_content: [source],
        names: [],
        mappings: encode_mappings(segments),
    };
    serde_json::to_string(&map).expect("a source map contains only strings and numbers")
}

pub fn inline(file: &str, source_path: &str, source: &str, segments: &[Segment]) -> String {
    format!(
        "data:application/json;charset=utf-8;base64,{}",
        encode_base64(render(file, source_path, source, segments).as_bytes())
    )
}

fn encode_mappings(segments: &[Segment]) -> String {
    let mut mappings = String::with_capacity(segments.len() * 6);
    let mut line = 0;
    let mut previous = Segment {
        generated_line: 0,
        generated_column: 0,
        source_line: 0,
        source_column: 0,
        source_length: 0,
    };
    let mut is_first_in_line = true;
    for segment in segments {
        while line < segment.generated_line {
            mappings.push(';');
            line += 1;
            previous.generated_column = 0;
            is_first_in_line = true;
        }
        if !is_first_in_line {
            mappings.push(',');
        }
        is_first_in_line = false;
        encode_number(
            &mut mappings,
            segment.generated_column,
            previous.generated_column,
        );
        encode_number(&mut mappings, 0, 0);
        encode_number(&mut mappings, segment.source_line, previous.source_line);
        encode_number(&mut mappings, segment.source_column, previous.source_column);
        previous = *segment;
    }
    mappings
}

fn encode_number(output: &mut String, current: usize, previous: usize) {
    let delta = current as i64 - previous as i64;
    let mut value = (delta.unsigned_abs() << 1) | u64::from(delta < 0);
    loop {
        let mut digit = (value & 31) as usize;
        value >>= 5;
        if value > 0 {
            digit |= 32;
        }
        output.push(DIGITS[digit] as char);
        if value == 0 {
            break;
        }
    }
}

fn encode_base64(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = (u32::from(chunk[0]) << 16)
            | (u32::from(chunk.get(1).copied().unwrap_or(0)) << 8)
            | u32::from(chunk.get(2).copied().unwrap_or(0));
        for position in 0..4 {
            if position <= chunk.len() {
                let digit = (group >> (18 - position * 6)) & 63;
                output.push(DIGITS[digit as usize] as char);
            } else {
                output.push('=');
            }
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_base64_with_padding() {
        assert_eq!(encode_base64(b"Man"), "TWFu");
        assert_eq!(encode_base64(b"Ma"), "TWE=");
        assert_eq!(encode_base64(b"M"), "TQ==");
    }

    #[test]
    fn encodes_relative_positions() {
        let segment = |generated_line, generated_column, source_line, source_column| Segment {
            generated_line,
            generated_column,
            source_line,
            source_column,
            source_length: 0,
        };
        let segments = [
            segment(0, 0, 0, 0),
            segment(0, 9, 0, 4),
            segment(2, 4, 2, 4),
        ];
        assert_eq!(encode_mappings(&segments), "AAAA,SAAI;;IAEA");
    }
}
