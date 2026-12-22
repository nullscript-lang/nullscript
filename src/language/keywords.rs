use super::hashing::WordMap;
use super::legacy::LEGACY_KEYWORDS;
use serde::Serialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Category {
    #[serde(rename = "Control Flow")]
    ControlFlow,
    #[serde(rename = "Variables & Declarations")]
    Variables,
    #[serde(rename = "Functions & Methods")]
    Functions,
    #[serde(rename = "Operators")]
    Operators,
    #[serde(rename = "Console Methods")]
    Console,
    #[serde(rename = "Global Objects")]
    GlobalObjects,
    #[serde(rename = "Global Functions")]
    GlobalFunctions,
    #[serde(rename = "Timing Functions")]
    Timing,
    #[serde(rename = "Boolean Values")]
    Values,
    #[serde(rename = "Modules & Imports")]
    Modules,
    #[serde(rename = "Error Handling")]
    ErrorHandling,
    #[serde(rename = "Object-Oriented")]
    ObjectOriented,
    #[serde(rename = "Async/Await")]
    Async,
    #[serde(rename = "Utility")]
    Utility,
}

impl Category {
    pub const ALL: [Category; 14] = [
        Category::ControlFlow,
        Category::Variables,
        Category::Functions,
        Category::Operators,
        Category::Console,
        Category::GlobalObjects,
        Category::GlobalFunctions,
        Category::Timing,
        Category::Values,
        Category::Modules,
        Category::ErrorHandling,
        Category::ObjectOriented,
        Category::Async,
        Category::Utility,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::ControlFlow => "Control Flow",
            Category::Variables => "Variables & Declarations",
            Category::Functions => "Functions & Methods",
            Category::Operators => "Operators",
            Category::Console => "Console Methods",
            Category::GlobalObjects => "Global Objects",
            Category::GlobalFunctions => "Global Functions",
            Category::Timing => "Timing Functions",
            Category::Values => "Boolean Values",
            Category::Modules => "Modules & Imports",
            Category::ErrorHandling => "Error Handling",
            Category::ObjectOriented => "Object-Oriented",
            Category::Async => "Async/Await",
            Category::Utility => "Utility",
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.label().eq_ignore_ascii_case(label.trim()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    Reserved,
    Contextual,
    Global,
    Console,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Keyword {
    pub nullscript: &'static str,
    pub javascript: &'static str,
    pub category: Category,
    pub scope: Scope,
    #[serde(skip)]
    pub is_positional: bool,
}

pub(super) const fn keyword(
    nullscript: &'static str,
    javascript: &'static str,
    category: Category,
    scope: Scope,
) -> Keyword {
    Keyword {
        nullscript,
        javascript,
        category,
        scope,
        is_positional: false,
    }
}

pub(super) const fn positional(
    nullscript: &'static str,
    javascript: &'static str,
    category: Category,
) -> Keyword {
    Keyword {
        nullscript,
        javascript,
        category,
        scope: Scope::Contextual,
        is_positional: true,
    }
}

pub static KEYWORDS: &[Keyword] = &[
    keyword("incase", "if", Category::ControlFlow, Scope::Reserved),
    keyword("orelse", "else", Category::ControlFlow, Scope::Reserved),
    keyword("foreach", "for", Category::ControlFlow, Scope::Reserved),
    keyword("whilst", "while", Category::ControlFlow, Scope::Reserved),
    keyword("do", "do", Category::ControlFlow, Scope::Reserved),
    keyword("switchon", "switch", Category::ControlFlow, Scope::Reserved),
    keyword("case", "case", Category::ControlFlow, Scope::Reserved),
    keyword(
        "bydefault",
        "default",
        Category::ControlFlow,
        Scope::Reserved,
    ),
    keyword("breakout", "break", Category::ControlFlow, Scope::Reserved),
    keyword(
        "continueon",
        "continue",
        Category::ControlFlow,
        Scope::Reserved,
    ),
    keyword("return", "return", Category::ControlFlow, Scope::Reserved),
    keyword("let", "let", Category::Variables, Scope::Reserved),
    keyword("constant", "const", Category::Variables, Scope::Reserved),
    keyword("var", "var", Category::Variables, Scope::Reserved),
    positional("func", "function", Category::Functions),
    keyword("trythis", "try", Category::ErrorHandling, Scope::Reserved),
    keyword("catchit", "catch", Category::ErrorHandling, Scope::Reserved),
    keyword(
        "finallydo",
        "finally",
        Category::ErrorHandling,
        Scope::Reserved,
    ),
    keyword(
        "throwout",
        "throw",
        Category::ErrorHandling,
        Scope::Reserved,
    ),
    keyword(
        "classdef",
        "class",
        Category::ObjectOriented,
        Scope::Reserved,
    ),
    keyword(
        "extending",
        "extends",
        Category::ObjectOriented,
        Scope::Reserved,
    ),
    keyword("anew", "new", Category::ObjectOriented, Scope::Reserved),
    keyword("thisone", "this", Category::ObjectOriented, Scope::Reserved),
    keyword(
        "superior",
        "super",
        Category::ObjectOriented,
        Scope::Reserved,
    ),
    keyword(
        "statically",
        "static",
        Category::ObjectOriented,
        Scope::Reserved,
    ),
    keyword(
        "deleting",
        "delete",
        Category::ObjectOriented,
        Scope::Reserved,
    ),
    positional("construct", "constructor", Category::ObjectOriented),
    positional("getter", "get", Category::ObjectOriented),
    positional("setter", "set", Category::ObjectOriented),
    keyword("asyncly", "async", Category::Async, Scope::Reserved),
    keyword("awaiting", "await", Category::Async, Scope::Reserved),
    keyword("importing", "import", Category::Modules, Scope::Reserved),
    keyword("exporting", "export", Category::Modules, Scope::Reserved),
    keyword("truthy", "true", Category::Values, Scope::Reserved),
    keyword("falsy", "false", Category::Values, Scope::Reserved),
    keyword("null", "null", Category::Values, Scope::Reserved),
    keyword(
        "undefined",
        "undefined",
        Category::Values,
        Scope::Contextual,
    ),
    keyword("and", "&&", Category::Operators, Scope::Reserved),
    keyword("or", "||", Category::Operators, Scope::Reserved),
    keyword("not", "!", Category::Operators, Scope::Reserved),
    positional("equals", "===", Category::Operators),
    positional("notequals", "!==", Category::Operators),
    positional("above", ">", Category::Operators),
    positional("below", "<", Category::Operators),
    positional("atleast", ">=", Category::Operators),
    positional("atmost", "<=", Category::Operators),
    positional("typename", "typeof", Category::Operators),
    positional("isinstance", "instanceof", Category::Operators),
    positional("within", "in", Category::Operators),
    positional("outof", "of", Category::Operators),
    keyword("yielding", "yield", Category::Utility, Scope::Reserved),
    keyword("voiding", "void", Category::Utility, Scope::Reserved),
    keyword("debugnow", "debugger", Category::Utility, Scope::Reserved),
    keyword("withscope", "with", Category::Utility, Scope::Reserved),
    keyword("terminal", "console", Category::Console, Scope::Global),
];

static JAVASCRIPT_KEYWORDS: &[&str] = &[
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "get",
    "if",
    "import",
    "in",
    "instanceof",
    "let",
    "new",
    "null",
    "of",
    "return",
    "set",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
];

struct Initials([u32; 16]);

impl Initials {
    fn of(words: impl Iterator<Item = &'static str>) -> Self {
        let mut initials = [0; 16];
        for word in words {
            initials[word.len()] |= Self::bit(word);
        }
        Self(initials)
    }

    fn bit(word: &str) -> u32 {
        1 << (word.as_bytes()[0] & 31)
    }

    fn may_contain(&self, word: &str) -> bool {
        (1..16).contains(&word.len()) && self.0[word.len()] & Self::bit(word) != 0
    }
}

pub struct Vocabulary {
    initials: Initials,
    by_nullscript: WordMap<&'static str, &'static Keyword>,
    syntax_by_javascript: WordMap<&'static str, &'static Keyword>,
    globals_by_javascript: WordMap<&'static str, &'static Keyword>,
}

impl Vocabulary {
    fn new(keywords: &'static [Keyword]) -> Self {
        let by_javascript = |accepts: fn(Scope) -> bool| {
            keywords
                .iter()
                .filter(|entry| accepts(entry.scope))
                .map(|entry| (entry.javascript, entry))
                .collect()
        };
        Self {
            initials: Initials::of(keywords.iter().map(|entry| entry.nullscript)),
            by_nullscript: keywords
                .iter()
                .map(|entry| (entry.nullscript, entry))
                .collect(),
            syntax_by_javascript: by_javascript(|scope| {
                matches!(scope, Scope::Reserved | Scope::Contextual)
            }),
            globals_by_javascript: by_javascript(|scope| scope == Scope::Global),
        }
    }

    pub fn current() -> &'static Self {
        static CURRENT: OnceLock<Vocabulary> = OnceLock::new();
        CURRENT.get_or_init(|| Self::new(KEYWORDS))
    }

    pub fn legacy() -> &'static Self {
        static LEGACY: OnceLock<Vocabulary> = OnceLock::new();
        LEGACY.get_or_init(|| Self::new(LEGACY_KEYWORDS))
    }

    pub fn find(&self, word: &str) -> Option<&'static Keyword> {
        if !self.initials.may_contain(word) {
            return None;
        }
        self.by_nullscript.get(word).copied()
    }

    fn find_in(&self, word: &str, accepts: fn(Scope) -> bool) -> Option<&'static str> {
        self.find(word)
            .filter(|entry| accepts(entry.scope))
            .map(|entry| entry.javascript)
    }

    pub fn syntax(&self, word: &str) -> Option<&'static str> {
        self.find_in(word, |scope| {
            matches!(scope, Scope::Reserved | Scope::Contextual)
        })
    }

    pub fn global(&self, word: &str) -> Option<&'static str> {
        self.find_in(word, |scope| scope == Scope::Global)
    }

    pub fn console(&self, word: &str) -> Option<&'static str> {
        self.find_in(word, |scope| scope == Scope::Console)
    }

    pub fn is_reserved(&self, word: &str) -> bool {
        self.find(word)
            .is_some_and(|entry| entry.scope == Scope::Reserved)
    }

    pub fn is_positional(&self, word: &str) -> bool {
        self.find(word).is_some_and(|entry| entry.is_positional)
    }

    pub fn for_syntax(&self, javascript: &str) -> Option<&'static str> {
        self.syntax_by_javascript
            .get(javascript)
            .map(|entry| entry.nullscript)
    }

    pub fn for_global(&self, javascript: &str) -> Option<&'static str> {
        self.globals_by_javascript
            .get(javascript)
            .map(|entry| entry.nullscript)
    }
}

pub fn javascript_keyword(word: &str) -> Option<&'static str> {
    static INITIALS: OnceLock<Initials> = OnceLock::new();
    let initials = INITIALS.get_or_init(|| Initials::of(JAVASCRIPT_KEYWORDS.iter().copied()));
    if !initials.may_contain(word) {
        return None;
    }
    JAVASCRIPT_KEYWORDS
        .binary_search(&word)
        .ok()
        .map(|index| JAVASCRIPT_KEYWORDS[index])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_nullscript_word_is_unique() {
        let words: HashSet<_> = KEYWORDS.iter().map(|entry| entry.nullscript).collect();
        assert_eq!(words.len(), KEYWORDS.len());
    }

    #[test]
    fn every_javascript_word_has_one_translation() {
        let targets: HashSet<_> = KEYWORDS.iter().map(|entry| entry.javascript).collect();
        assert_eq!(targets.len(), KEYWORDS.len());
    }

    #[test]
    fn javascript_keywords_are_sorted() {
        assert!(JAVASCRIPT_KEYWORDS.is_sorted());
        assert_eq!(javascript_keyword("while"), Some("while"));
        assert_eq!(javascript_keyword("whilst"), None);
    }

    #[test]
    fn every_word_resembles_its_javascript_word() {
        for entry in KEYWORDS {
            let is_symbol = !entry.javascript.starts_with(char::is_alphabetic);
            let is_exception = matches!(entry.nullscript, "incase" | "terminal");
            assert!(
                is_symbol || is_exception || entry.nullscript.contains(&entry.javascript[..2]),
                "{}",
                entry.nullscript
            );
        }
    }

    #[test]
    fn category_labels_round_trip() {
        for category in Category::ALL {
            assert_eq!(Category::from_label(category.label()), Some(category));
        }
        assert_eq!(
            Category::from_label("control flow"),
            Some(Category::ControlFlow)
        );
        assert_eq!(Category::from_label("missing"), None);
    }
}
