use super::reader::{read, Dialect};
use super::token::{Token, NO_TOKEN};

const INDENT: &str = "    ";

pub fn indent(source: &str) -> String {
    let (tokens, problems) = read(source, Dialect::NullScript);
    if !problems.is_empty() {
        return source.to_string();
    }
    let mut output = String::with_capacity(source.len());
    let mut offset = 0;
    let mut next = 0;
    for line in source.split_inclusive('\n') {
        while tokens.get(next).is_some_and(|token| token.end <= offset) {
            next += 1;
        }
        let content = line.trim_start_matches([' ', '\t']);
        let begins = offset + line.len() - content.len();
        let token = tokens.get(next);
        let continues_token = token.is_some_and(|token| token.start < offset);
        let begins_token = token.is_some_and(|token| token.start == begins);
        let is_blank = content.trim().is_empty();
        if continues_token || (!begins_token && !is_blank && !content.starts_with("//")) {
            output.push_str(line);
        } else {
            if !is_blank {
                let depth = token.map_or(0, |_| depth(source, &tokens, next));
                output.push_str(&INDENT.repeat(depth));
            }
            output.push_str(content);
        }
        offset += line.len();
    }
    output
}

fn depth(source: &str, tokens: &[Token], index: usize) -> usize {
    let token = &tokens[index];
    let closes = token.mate != NO_TOKEN && token.mate < index;
    let mut boundary = token.start;
    let mut depth = 0;
    let mut container = token.container;
    if closes {
        boundary = tokens[token.mate].start;
        container = tokens[token.mate].container;
    }
    while container != NO_TOKEN {
        let opener = &tokens[container];
        if source[opener.start..boundary].contains('\n') {
            depth += 1;
        }
        boundary = opener.start;
        container = opener.container;
    }
    depth
}
