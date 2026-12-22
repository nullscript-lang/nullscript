use crate::language::keywords::{Scope, KEYWORDS};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CompletionKind {
    Keyword,
    Method,
    Snippet,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionKind,
    pub detail: String,
    pub documentation: String,
    pub insert_text: String,
    pub sort_text: String,
    pub snippet: bool,
}

const MATHS_METHODS: &[(&str, &str)] = &[
    ("abs", "Absolute value"),
    ("ceil", "Round up to integer"),
    ("floor", "Round down to integer"),
    ("round", "Round to nearest integer"),
    ("max", "Maximum value"),
    ("min", "Minimum value"),
    ("pow", "Power/exponentiation"),
    ("sqrt", "Square root"),
    ("random", "Random number 0-1"),
    ("sin", "Sine function"),
    ("cos", "Cosine function"),
    ("tan", "Tangent function"),
];

const THING_METHODS: &[(&str, &str)] = &[
    ("keys", "Get object keys"),
    ("values", "Get object values"),
    ("entries", "Get key-value pairs"),
    ("assign", "Copy properties"),
    ("create", "Create object with prototype"),
    ("defineProperty", "Define property"),
    ("freeze", "Freeze object"),
    ("seal", "Seal object"),
];

const SNIPPETS: &[(&str, &str, &str)] = &[
    (
        "function",
        "Create a function",
        "run ${1:functionName}(${2:params}) {\n    $0\n}",
    ),
    (
        "class",
        "Create a class",
        "model ${1:ClassName} {\n    run __init__(${2:params}) {\n        $0\n    }\n}",
    ),
    (
        "if",
        "If statement",
        "whatever (${1:condition}) {\n    $0\n}",
    ),
    (
        "for",
        "For loop",
        "since (let ${1:i} = 0; ${1:i} less ${2:length}; ${1:i}++) {\n    $0\n}",
    ),
    ("while", "While loop", "when (${1:condition}) {\n    $0\n}"),
    (
        "try",
        "Try-catch block",
        "test {\n    $0\n} grab (${1:error}) {\n    speak.scream(${1:error});\n}",
    ),
    (
        "import",
        "Import statement",
        "use { ${1:imports} } from '${2:module}';",
    ),
    ("export", "Export statement", "share { ${1:exports} };"),
    (
        "async",
        "Async function",
        "run later ${1:functionName}(${2:params}) {\n    $0\n}",
    ),
    (
        "promise",
        "Promise",
        "fresh promise((resolve, reject) => {\n    $0\n})",
    ),
];

pub fn complete(text_before_cursor: &str) -> Vec<CompletionItem> {
    let word_start = text_before_cursor
        .rfind(|character: char| {
            !(character.is_alphanumeric() || character == '_' || character == '$')
        })
        .map_or(0, |index| {
            index
                + text_before_cursor[index..]
                    .chars()
                    .next()
                    .map_or(1, char::len_utf8)
        });
    let (context, word) = text_before_cursor.split_at(word_start);
    let mut items = match context.trim_end().strip_suffix('.') {
        Some(object) => member_completions(object),
        None => top_level_completions(),
    };
    items.retain(|item| matches_word(&item.label, word));
    items.sort_by(|left, right| left.sort_text.cmp(&right.sort_text));
    items
}

fn member_completions(object: &str) -> Vec<CompletionItem> {
    let name = object
        .rsplit(|character: char| !(character.is_alphanumeric() || "_$.".contains(character)))
        .next()
        .unwrap_or_default();
    match name {
        "speak" => KEYWORDS
            .iter()
            .filter(|keyword| keyword.scope == Scope::Console)
            .map(|keyword| {
                method(
                    "speak",
                    "console",
                    keyword.nullscript,
                    keyword.javascript,
                    "Console method",
                )
            })
            .collect(),
        "maths" => methods("maths", "Math", MATHS_METHODS),
        "thing" => methods("thing", "Object", THING_METHODS),
        _ => Vec::new(),
    }
}

fn methods(object: &str, target: &str, entries: &[(&str, &str)]) -> Vec<CompletionItem> {
    entries
        .iter()
        .map(|(name, description)| method(object, target, name, name, description))
        .collect()
}

fn method(
    object: &str,
    target: &str,
    name: &str,
    javascript: &str,
    description: &str,
) -> CompletionItem {
    CompletionItem {
        label: name.to_string(),
        kind: CompletionKind::Method,
        detail: format!("{object}.{name} → {target}.{javascript}"),
        documentation: description.to_string(),
        insert_text: format!("{name}(${{1}})"),
        sort_text: format!("1_{name}"),
        snippet: true,
    }
}

fn top_level_completions() -> Vec<CompletionItem> {
    let keywords = KEYWORDS
        .iter()
        .filter(|keyword| keyword.scope != Scope::Console)
        .map(|keyword| CompletionItem {
            label: keyword.nullscript.to_string(),
            kind: CompletionKind::Keyword,
            detail: format!("NullScript keyword → {}", keyword.javascript),
            documentation: format!(
                "{}: transpiles to '{}'",
                keyword.category.label(),
                keyword.javascript
            ),
            insert_text: keyword.nullscript.to_string(),
            sort_text: format!("0_{}", keyword.nullscript),
            snippet: false,
        });
    let snippets = SNIPPETS.iter().map(|(label, detail, body)| CompletionItem {
        label: label.to_string(),
        kind: CompletionKind::Snippet,
        detail: detail.to_string(),
        documentation: format!("Code snippet: {detail}"),
        insert_text: body.to_string(),
        sort_text: format!("2_{label}"),
        snippet: true,
    });
    keywords.chain(snippets).collect()
}

fn matches_word(label: &str, word: &str) -> bool {
    let mut characters = label.chars().flat_map(char::to_lowercase);
    word.chars()
        .flat_map(char::to_lowercase)
        .all(|expected| characters.any(|character| character == expected))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(text: &str) -> Vec<String> {
        complete(text).into_iter().map(|item| item.label).collect()
    }

    #[test]
    fn completes_members_while_typing() {
        assert_eq!(labels("héé speak.scr"), ["scream"]);
        assert!(labels("maths.").contains(&"abs".to_string()));
        assert!(labels("other.").is_empty());
        assert!(labels("my.speak.").is_empty());
    }

    #[test]
    fn completes_keywords() {
        assert!(labels("whatev").contains(&"whatever".to_string()));
        assert!(!labels("").contains(&"scream".to_string()));
    }
}
