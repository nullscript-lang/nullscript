use crate::language::keywords::KEYWORDS;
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

const TERMINAL_METHODS: &[(&str, &str)] = &[
    ("log", "Print a message"),
    ("info", "Print information"),
    ("warn", "Print a warning"),
    ("error", "Print an error"),
    ("debug", "Print debug output"),
    ("table", "Print rows as a table"),
    ("assert", "Print an error when a condition is false"),
    ("count", "Count how often this call runs"),
    ("dir", "Print the properties of an object"),
    ("group", "Indent the following output"),
    ("groupEnd", "End the current group"),
    ("time", "Start a timer"),
    ("timeEnd", "Stop a timer and print the elapsed time"),
    ("trace", "Print a stack trace"),
    ("clear", "Clear the output"),
];

const SNIPPETS: &[(&str, &str, &str)] = &[
    (
        "function",
        "Create a function",
        "func ${1:functionName}(${2:params}) {\n    $0\n}",
    ),
    (
        "class",
        "Create a class",
        "classdef ${1:ClassName} {\n    construct(${2:params}) {\n        $0\n    }\n}",
    ),
    ("if", "If statement", "incase (${1:condition}) {\n    $0\n}"),
    (
        "for",
        "For loop",
        "foreach (constant ${1:item} outof ${2:items}) {\n    $0\n}",
    ),
    (
        "while",
        "While loop",
        "whilst (${1:condition}) {\n    $0\n}",
    ),
    (
        "try",
        "Try-catch block",
        "trythis {\n    $0\n} catchit (${1:error}) {\n    terminal.error(${1:error});\n}",
    ),
    (
        "import",
        "Import statement",
        "importing { ${1:names} } from \"${2:module}\";",
    ),
    ("export", "Export statement", "exporting { ${1:names} };"),
    (
        "async",
        "Async function",
        "asyncly func ${1:functionName}(${2:params}) {\n    $0\n}",
    ),
    (
        "promise",
        "Promise",
        "anew Promise((resolve, reject) => {\n    $0\n})",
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
    if name != "terminal" {
        return Vec::new();
    }
    TERMINAL_METHODS
        .iter()
        .map(|(name, description)| CompletionItem {
            label: name.to_string(),
            kind: CompletionKind::Method,
            detail: format!("terminal.{name} → console.{name}"),
            documentation: description.to_string(),
            insert_text: format!("{name}(${{1}})"),
            sort_text: format!("1_{name}"),
            snippet: true,
        })
        .collect()
}

fn top_level_completions() -> Vec<CompletionItem> {
    let keywords = KEYWORDS.iter().map(|keyword| CompletionItem {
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
        assert_eq!(labels("héé terminal.err"), ["error"]);
        assert!(labels("terminal.").contains(&"table".to_string()));
        assert!(labels("other.").is_empty());
        assert!(labels("my.terminal.").is_empty());
    }

    #[test]
    fn completes_keywords() {
        assert!(labels("inca").contains(&"incase".to_string()));
        assert!(!labels("").contains(&"table".to_string()));
    }
}
