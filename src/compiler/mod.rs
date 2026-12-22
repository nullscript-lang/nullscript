mod convert;
mod diagnostic;
mod emit;
mod layout;
mod reader;
mod scope;
mod source_map;
mod token;

pub use convert::convert;
pub use diagnostic::Diagnostic;
pub use emit::Statement;
pub use layout::indent;
pub use source_map::{inline as inline_source_map, render as render_source_map, Segment};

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

pub fn compile(source: &str) -> Result<Compiled, Vec<Diagnostic>> {
    compile_with(source, &|specifier| {
        let is_relative = specifier.starts_with("./") || specifier.starts_with("../");
        is_relative
            .then(|| specifier.strip_suffix(".ns"))
            .flatten()
            .map(|stem| format!("{stem}.js"))
    })
}

pub fn compile_with(
    source: &str,
    rewrite_specifier: &dyn Fn(&str) -> Option<String>,
) -> Result<Compiled, Vec<Diagnostic>> {
    let (tokens, is_module) = analyze(source)?;
    let emitted = JavaScriptEmitter {
        source,
        tokens: &tokens,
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
    Ok(Compiled {
        code: emitted.code,
        segments: emitted.segments,
        is_module,
        imports,
        statements: emitted.statements,
        decision_points,
    })
}

fn is_decision(source: &str, token: &Token) -> bool {
    match token.role {
        Role::Keyword("if" | "for" | "while" | "case" | "catch" | "&&" | "||") => true,
        Role::Plain => matches!(&source[token.start..token.end], "&&" | "||" | "??" | "?"),
        _ => false,
    }
}

pub fn check(source: &str) -> Vec<Diagnostic> {
    analyze(source).err().unwrap_or_default()
}

pub fn keyword_usage(source: &str) -> Vec<&str> {
    let (mut tokens, _) = read(source, Dialect::NullScript);
    scope::resolve(source, &mut tokens, Dialect::NullScript);
    tokens
        .iter()
        .filter(|token| is_keyword_use(source, token))
        .map(|token| &source[token.start..token.end])
        .collect()
}

fn is_keyword_use(source: &str, token: &Token) -> bool {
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
        | Role::ConsoleMember => crate::language::keywords::find(word).is_some(),
        Role::Reference | Role::Shorthand => scope::is_soft_alias(word),
        Role::MemberName => word == "__init__",
        _ => false,
    }
}

fn analyze(source: &str) -> Result<(Vec<Token>, bool), Vec<Diagnostic>> {
    let (mut tokens, problems) = read(source, Dialect::NullScript);
    let is_incomplete = problems.iter().any(|problem| {
        !problem.code.starts_with("typescript") && problem.code != "misplaced-forever"
    });
    let resolution =
        (!is_incomplete).then(|| scope::resolve(source, &mut tokens, Dialect::NullScript));
    let is_module = resolution
        .as_ref()
        .is_some_and(|resolution| resolution.is_module);
    let mut problems = problems;
    problems.extend(
        resolution
            .into_iter()
            .flat_map(|resolution| resolution.problems),
    );
    if problems.is_empty() {
        Ok((tokens, is_module))
    } else {
        Err(LineIndex::new(source).diagnostics(problems))
    }
}

#[cfg(test)]
mod tests;
