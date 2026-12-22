use serde::Serialize;
use std::collections::HashMap;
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias_of: Option<&'static str>,
}

const fn keyword(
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
        alias_of: None,
    }
}

const fn alias(
    nullscript: &'static str,
    alias_of: &'static str,
    javascript: &'static str,
    category: Category,
) -> Keyword {
    Keyword {
        nullscript,
        javascript,
        category,
        scope: Scope::Contextual,
        alias_of: Some(alias_of),
    }
}

pub static KEYWORDS: &[Keyword] = &[
    keyword("run", "function", Category::Functions, Scope::Reserved),
    keyword("return", "return", Category::ControlFlow, Scope::Reserved),
    keyword("let", "let", Category::Variables, Scope::Reserved),
    keyword("fixed", "const", Category::Variables, Scope::Reserved),
    keyword("var", "var", Category::Variables, Scope::Reserved),
    keyword("share", "export", Category::Modules, Scope::Reserved),
    keyword("use", "import", Category::Modules, Scope::Reserved),
    keyword("whatever", "if", Category::ControlFlow, Scope::Reserved),
    keyword("otherwise", "else", Category::ControlFlow, Scope::Reserved),
    keyword("since", "for", Category::ControlFlow, Scope::Reserved),
    keyword("when", "while", Category::ControlFlow, Scope::Reserved),
    keyword("switch", "switch", Category::ControlFlow, Scope::Reserved),
    keyword("case", "case", Category::ControlFlow, Scope::Reserved),
    keyword("done", "default", Category::ControlFlow, Scope::Contextual),
    keyword("stop", "break", Category::ControlFlow, Scope::Contextual),
    keyword(
        "keepgoing",
        "continue",
        Category::ControlFlow,
        Scope::Contextual,
    ),
    keyword("test", "try", Category::ErrorHandling, Scope::Contextual),
    keyword("grab", "catch", Category::ErrorHandling, Scope::Contextual),
    keyword(
        "atLast",
        "finally",
        Category::ErrorHandling,
        Scope::Contextual,
    ),
    keyword("fresh", "new", Category::ObjectOriented, Scope::Reserved),
    keyword("self", "this", Category::ObjectOriented, Scope::Contextual),
    keyword(
        "parent",
        "super",
        Category::ObjectOriented,
        Scope::Contextual,
    ),
    keyword("model", "class", Category::ObjectOriented, Scope::Reserved),
    keyword(
        "remove",
        "delete",
        Category::ObjectOriented,
        Scope::Contextual,
    ),
    keyword("null", "null", Category::Values, Scope::Reserved),
    keyword("yes", "true", Category::Values, Scope::Reserved),
    keyword("no", "false", Category::Values, Scope::Reserved),
    keyword(
        "undefined",
        "undefined",
        Category::Values,
        Scope::Contextual,
    ),
    keyword("is", "===", Category::Operators, Scope::Reserved),
    keyword("isnt", "!==", Category::Operators, Scope::Reserved),
    keyword("more", ">", Category::Operators, Scope::Reserved),
    keyword("less", "<", Category::Operators, Scope::Reserved),
    keyword("moreeq", ">=", Category::Operators, Scope::Reserved),
    keyword("lesseq", "<=", Category::Operators, Scope::Reserved),
    keyword("and", "&&", Category::Operators, Scope::Reserved),
    keyword("or", "||", Category::Operators, Scope::Reserved),
    keyword("not", "!", Category::Operators, Scope::Reserved),
    keyword("trigger", "throw", Category::ErrorHandling, Scope::Reserved),
    keyword(
        "inherits",
        "extends",
        Category::ObjectOriented,
        Scope::Reserved,
    ),
    keyword(
        "__init__",
        "constructor",
        Category::ObjectOriented,
        Scope::Contextual,
    ),
    keyword(
        "forever",
        "static",
        Category::ObjectOriented,
        Scope::Contextual,
    ),
    keyword("later", "async", Category::Async, Scope::Contextual),
    keyword("hold", "await", Category::Async, Scope::Reserved),
    keyword("what", "typeof", Category::Operators, Scope::Reserved),
    keyword("kind", "instanceof", Category::Operators, Scope::Reserved),
    keyword("inside", "in", Category::Operators, Scope::Reserved),
    keyword("part", "of", Category::Operators, Scope::Contextual),
    keyword("nothing", "void", Category::Utility, Scope::Reserved),
    keyword("using", "with", Category::Utility, Scope::Contextual),
    keyword("freeze", "debugger", Category::Utility, Scope::Contextual),
    keyword("pause", "yield", Category::Utility, Scope::Contextual),
    keyword("getter", "get", Category::ObjectOriented, Scope::Contextual),
    keyword("setter", "set", Category::ObjectOriented, Scope::Contextual),
    keyword("speak", "console", Category::Console, Scope::Global),
    keyword("say", "log", Category::Console, Scope::Console),
    keyword("yell", "warn", Category::Console, Scope::Console),
    keyword("scream", "error", Category::Console, Scope::Console),
    keyword("whisper", "info", Category::Console, Scope::Console),
    keyword("peek", "debug", Category::Console, Scope::Console),
    keyword("check", "assert", Category::Console, Scope::Console),
    keyword("wipe", "clear", Category::Console, Scope::Console),
    keyword("tally", "count", Category::Console, Scope::Console),
    keyword(
        "resetcount",
        "countReset",
        Category::Console,
        Scope::Console,
    ),
    keyword("dir", "dir", Category::Console, Scope::Console),
    keyword("deepdir", "dirxml", Category::Console, Scope::Console),
    keyword("group", "group", Category::Console, Scope::Console),
    keyword("fold", "groupCollapsed", Category::Console, Scope::Console),
    keyword("ungroup", "groupEnd", Category::Console, Scope::Console),
    keyword("show", "table", Category::Console, Scope::Console),
    keyword("time", "time", Category::Console, Scope::Console),
    keyword("stoptimer", "timeEnd", Category::Console, Scope::Console),
    keyword("logtimer", "timeLog", Category::Console, Scope::Console),
    keyword("backtrace", "trace", Category::Console, Scope::Console),
    keyword("thing", "Object", Category::GlobalObjects, Scope::Global),
    keyword("list", "Array", Category::GlobalObjects, Scope::Global),
    keyword("text", "String", Category::GlobalObjects, Scope::Global),
    keyword("num", "Number", Category::GlobalObjects, Scope::Global),
    keyword("bool", "Boolean", Category::GlobalObjects, Scope::Global),
    keyword("clock", "Date", Category::GlobalObjects, Scope::Global),
    keyword("maths", "Math", Category::GlobalObjects, Scope::Global),
    keyword("json", "JSON", Category::GlobalObjects, Scope::Global),
    keyword("pattern", "RegExp", Category::GlobalObjects, Scope::Global),
    keyword("fail", "Error", Category::GlobalObjects, Scope::Global),
    keyword("promise", "Promise", Category::GlobalObjects, Scope::Global),
    keyword("dict", "Map", Category::GlobalObjects, Scope::Global),
    keyword("unique", "Set", Category::GlobalObjects, Scope::Global),
    keyword(
        "weakdict",
        "WeakMap",
        Category::GlobalObjects,
        Scope::Global,
    ),
    keyword(
        "weakunique",
        "WeakSet",
        Category::GlobalObjects,
        Scope::Global,
    ),
    keyword("symbol", "Symbol", Category::GlobalObjects, Scope::Global),
    keyword("proxy", "Proxy", Category::GlobalObjects, Scope::Global),
    keyword("reflect", "Reflect", Category::GlobalObjects, Scope::Global),
    keyword("intl", "Intl", Category::GlobalObjects, Scope::Global),
    keyword(
        "wasm",
        "WebAssembly",
        Category::GlobalObjects,
        Scope::Global,
    ),
    keyword(
        "toint",
        "parseInt",
        Category::GlobalFunctions,
        Scope::Global,
    ),
    keyword(
        "tofloat",
        "parseFloat",
        Category::GlobalFunctions,
        Scope::Global,
    ),
    keyword("isnan", "isNaN", Category::GlobalFunctions, Scope::Global),
    keyword(
        "isfinite",
        "isFinite",
        Category::GlobalFunctions,
        Scope::Global,
    ),
    keyword(
        "encodeurl",
        "encodeURI",
        Category::GlobalFunctions,
        Scope::Global,
    ),
    keyword(
        "encodeurlpart",
        "encodeURIComponent",
        Category::GlobalFunctions,
        Scope::Global,
    ),
    keyword(
        "decodeurl",
        "decodeURI",
        Category::GlobalFunctions,
        Scope::Global,
    ),
    keyword(
        "decodeurlpart",
        "decodeURIComponent",
        Category::GlobalFunctions,
        Scope::Global,
    ),
    keyword("esc", "escape", Category::GlobalFunctions, Scope::Global),
    keyword(
        "unesc",
        "unescape",
        Category::GlobalFunctions,
        Scope::Global,
    ),
    keyword("runcode", "eval", Category::GlobalFunctions, Scope::Global),
    keyword("delay", "setTimeout", Category::Timing, Scope::Global),
    keyword("repeat", "setInterval", Category::Timing, Scope::Global),
    keyword("stopdelay", "clearTimeout", Category::Timing, Scope::Global),
    keyword(
        "stoprepeat",
        "clearInterval",
        Category::Timing,
        Scope::Global,
    ),
    keyword("pull", "fetch", Category::GlobalFunctions, Scope::Global),
    keyword("need", "require", Category::GlobalFunctions, Scope::Global),
    alias("each", "since", "for", Category::ControlFlow),
    alias("during", "when", "while", Category::ControlFlow),
    alias("fallback", "done", "default", Category::ControlFlow),
    alias("attempt", "test", "try", Category::ErrorHandling),
    alias("atlast", "atLast", "finally", Category::ErrorHandling),
    alias("above", "more", ">", Category::Operators),
    alias("below", "less", "<", Category::Operators),
    alias("atleast", "moreeq", ">=", Category::Operators),
    alias("atmost", "lesseq", "<=", Category::Operators),
    alias("kindof", "what", "typeof", Category::Operators),
    alias("isa", "kind", "instanceof", Category::Operators),
    alias("among", "part", "of", Category::Operators),
    alias("shared", "forever", "static", Category::ObjectOriented),
    alias("within", "using", "with", Category::Utility),
    alias("breakpoint", "freeze", "debugger", Category::Utility),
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

struct Tables {
    by_nullscript: HashMap<&'static str, &'static Keyword>,
    syntax_by_javascript: HashMap<&'static str, &'static Keyword>,
    global_by_javascript: HashMap<&'static str, &'static Keyword>,
    console_by_javascript: HashMap<&'static str, &'static Keyword>,
    javascript: HashMap<&'static str, &'static str>,
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let with_scope = |wanted: fn(Scope) -> bool| {
            KEYWORDS
                .iter()
                .filter(|entry| wanted(entry.scope) && entry.alias_of.is_none())
                .map(|entry| (entry.javascript, entry))
                .collect::<HashMap<_, _>>()
        };
        Tables {
            by_nullscript: KEYWORDS
                .iter()
                .map(|entry| (entry.nullscript, entry))
                .collect(),
            syntax_by_javascript: with_scope(|scope| {
                matches!(scope, Scope::Reserved | Scope::Contextual)
            }),
            global_by_javascript: with_scope(|scope| scope == Scope::Global),
            console_by_javascript: with_scope(|scope| scope == Scope::Console),
            javascript: JAVASCRIPT_KEYWORDS
                .iter()
                .map(|word| (*word, *word))
                .collect(),
        }
    })
}

pub fn find(word: &str) -> Option<&'static Keyword> {
    tables().by_nullscript.get(word).copied()
}

pub fn is_alias(word: &str) -> bool {
    find(word).is_some_and(|entry| entry.alias_of.is_some())
}

pub fn is_reserved(word: &str) -> bool {
    find(word).is_some_and(|entry| entry.scope == Scope::Reserved)
}

pub fn global_alias(word: &str) -> Option<&'static str> {
    find(word)
        .filter(|entry| entry.scope == Scope::Global)
        .map(|entry| entry.javascript)
}

pub fn console_alias(word: &str) -> Option<&'static str> {
    find(word)
        .filter(|entry| entry.scope == Scope::Console)
        .map(|entry| entry.javascript)
}

pub fn syntax_alias(word: &str) -> Option<&'static str> {
    find(word)
        .filter(|entry| matches!(entry.scope, Scope::Reserved | Scope::Contextual))
        .map(|entry| entry.javascript)
}

pub fn javascript_keyword(word: &str) -> Option<&'static str> {
    tables().javascript.get(word).copied()
}

pub fn nullscript_for_syntax(javascript: &str) -> Option<&'static str> {
    tables()
        .syntax_by_javascript
        .get(javascript)
        .map(|entry| entry.nullscript)
}

pub fn nullscript_for_global(javascript: &str) -> Option<&'static str> {
    tables()
        .global_by_javascript
        .get(javascript)
        .map(|entry| entry.nullscript)
}

pub fn nullscript_for_console(javascript: &str) -> Option<&'static str> {
    tables()
        .console_by_javascript
        .get(javascript)
        .map(|entry| entry.nullscript)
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
    fn every_javascript_target_is_unique_within_its_scope() {
        let targets: HashSet<_> = KEYWORDS
            .iter()
            .filter(|entry| entry.alias_of.is_none())
            .map(|entry| (entry.javascript, entry.scope == Scope::Console))
            .collect();
        let primary = KEYWORDS.iter().filter(|entry| entry.alias_of.is_none());
        assert_eq!(targets.len(), primary.count());
    }

    #[test]
    fn aliases_match_their_primary_keyword() {
        for entry in KEYWORDS {
            let Some(primary) = entry.alias_of else {
                continue;
            };
            assert_eq!(find(primary).unwrap().javascript, entry.javascript);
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
