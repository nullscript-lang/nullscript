mod convert;
mod diagnostic;
mod emit;
mod layout;
mod reader;
mod scope;
mod source_map;
mod token;
mod upgrade;

pub use convert::convert;
pub use diagnostic::{Diagnostic, Severity};
pub use emit::Statement;
pub use layout::indent;
pub use source_map::{inline as inline_source_map, render as render_source_map, Segment};
pub use upgrade::{is_legacy, upgrade};

use crate::language::keywords::Vocabulary;
use diagnostic::LineIndex;
use emit::JavaScriptEmitter;
use reader::{read, Dialect};
use token::{Role, Token};

#[derive(Debug, Clone)]
pub struct Compiled {
    pub code: String,
    pub segments: Vec<Segment>,
    pub is_module: bool,
    pub imports: Vec<String>,
    pub statements: Vec<Statement>,
    pub decision_points: usize,
}

fn javascript_specifier(specifier: &str) -> Option<String> {
    let is_relative = specifier.starts_with("./") || specifier.starts_with("../");
    is_relative
        .then(|| specifier.strip_suffix(".ns"))
        .flatten()
        .map(|stem| format!("{stem}.js"))
}

pub fn compile(source: &str) -> Result<Compiled, Vec<Diagnostic>> {
    compile_with(source, &javascript_specifier)
}

pub fn compile_without_positions(source: &str) -> Result<Compiled, Vec<Diagnostic>> {
    compile_dialect(source, Dialect::NullScript, false, &javascript_specifier)
}

fn compile_code(source: &str) -> Result<Compiled, Vec<Diagnostic>> {
    compile_dialect(source, Dialect::NullScript, false, &|_| None)
}

pub fn compile_with(
    source: &str,
    rewrite_specifier: &dyn Fn(&str) -> Option<String>,
) -> Result<Compiled, Vec<Diagnostic>> {
    compile_dialect(source, Dialect::NullScript, true, rewrite_specifier)
}

fn compile_dialect(
    source: &str,
    dialect: Dialect,
    tracks_positions: bool,
    rewrite_specifier: &dyn Fn(&str) -> Option<String>,
) -> Result<Compiled, Vec<Diagnostic>> {
    let (tokens, is_module) = analyze(source, dialect)?;
    Ok(emit(
        source,
        dialect,
        &tokens,
        is_module,
        tracks_positions,
        rewrite_specifier,
    ))
}

pub fn compile_with_problems(source: &str) -> (Compiled, Vec<Diagnostic>) {
    let dialect = Dialect::NullScript;
    match analyze(source, dialect) {
        Ok((tokens, is_module)) => {
            let compiled = emit(
                source,
                dialect,
                &tokens,
                is_module,
                true,
                &javascript_specifier,
            );
            (compiled, Vec::new())
        }
        Err(diagnostics) => {
            let (mut tokens, _) = read(source, dialect);
            let is_module = scope::resolve(source, &mut tokens, dialect).is_module;
            let compiled = emit(
                source,
                dialect,
                &tokens,
                is_module,
                true,
                &javascript_specifier,
            );
            (compiled, diagnostics)
        }
    }
}

fn emit(
    source: &str,
    dialect: Dialect,
    tokens: &[Token],
    is_module: bool,
    tracks_positions: bool,
    rewrite_specifier: &dyn Fn(&str) -> Option<String>,
) -> Compiled {
    let emitted = JavaScriptEmitter {
        dialect,
        tracks_positions,
        source,
        tokens,
        rewrite_specifier,
    }
    .emit();
    let imports = tokens
        .iter()
        .filter(|token| token.role == Role::Specifier)
        .map(|token| source[token.start + 1..token.end - 1].to_string())
        .collect();
    let decision_points = tokens
        .iter()
        .filter(|token| is_decision(source, token))
        .count();
    Compiled {
        code: emitted.code,
        segments: emitted.segments,
        is_module,
        imports,
        statements: emitted.statements,
        decision_points,
    }
}

fn is_decision(source: &str, token: &Token) -> bool {
    match token.role {
        Role::Keyword("if" | "for" | "while" | "case" | "catch" | "&&" | "||") => true,
        Role::Plain => matches!(&source[token.start..token.end], "&&" | "||" | "??" | "?"),
        _ => false,
    }
}

pub fn check(source: &str) -> Vec<Diagnostic> {
    analyze(source, Dialect::NullScript)
        .err()
        .unwrap_or_default()
}

pub fn keyword_usage(source: &str) -> Vec<&str> {
    usage(source, Dialect::NullScript)
}

fn usage(source: &str, dialect: Dialect) -> Vec<&str> {
    let (mut tokens, _) = read(source, dialect);
    scope::resolve(source, &mut tokens, dialect);
    tokens
        .iter()
        .filter(|token| is_keyword_use(source, token, dialect))
        .map(|token| &source[token.start..token.end])
        .collect()
}

fn is_keyword_use(source: &str, token: &Token, dialect: Dialect) -> bool {
    let vocabulary = dialect.vocabulary().unwrap_or_else(Vocabulary::current);
    let word = &source[token.start..token.end];
    match token.role {
        Role::Keyword(_)
        | Role::Modifier(_)
        | Role::AsyncAfterFunction
        | Role::AsyncDeclaration
        | Role::FunctionInMember
        | Role::VariableInMember
        | Role::StaticAccess
        | Role::ConstructorCall
        | Role::ConsoleMember => vocabulary.find(word).is_some(),
        Role::Reference | Role::Shorthand => scope::is_replaceable_name(word, dialect),
        Role::MemberName => vocabulary.syntax(word) == Some("constructor"),
        _ => false,
    }
}

fn analyze(source: &str, dialect: Dialect) -> Result<(Vec<Token>, bool), Vec<Diagnostic>> {
    let (mut tokens, problems) = read(source, dialect);
    let is_incomplete = problems.iter().any(|problem| {
        !problem.code.starts_with("typescript") && problem.code != "misplaced-static"
    });
    let resolution = (!is_incomplete).then(|| scope::resolve(source, &mut tokens, dialect));
    let is_module = resolution
        .as_ref()
        .is_some_and(|resolution| resolution.is_module);
    let mut problems = problems;
    problems.extend(
        resolution
            .into_iter()
            .flat_map(|resolution| resolution.problems),
    );
    if problems
        .iter()
        .any(|problem| problem.code.starts_with("typescript"))
    {
        problems
            .retain(|problem| !matches!(problem.code, "unknown-keyword" | "javascript-keyword"));
    }
    if problems.is_empty() {
        Ok((tokens, is_module))
    } else {
        Err(LineIndex::new(source).diagnostics(problems))
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod upgrade_tests;
