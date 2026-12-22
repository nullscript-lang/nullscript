mod globals;
mod locate;
mod messages;
mod rules;
mod suggest;

use crate::compiler::{compile_with_problems, Compiled, Diagnostic, Severity};
use locate::Locator;
use oxc_allocator::Allocator;
use oxc_parser::{ParseOptions, Parser};
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use std::cell::RefCell;
pub use suggest::closest;

#[derive(Debug, Clone)]
pub struct Finding {
    pub severity: Severity,
    pub start: u32,
    pub end: u32,
    pub code: &'static str,
    pub message: String,
    pub help: String,
}

#[derive(Debug, Clone, Default)]
pub struct Exports {
    pub names: Vec<String>,
    pub forwards_everything: bool,
}

#[derive(Debug, Clone)]
pub struct ImportedName {
    pub specifier: String,
    pub name: Option<String>,
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Analysis {
    pub findings: Vec<Finding>,
    pub exports: Exports,
    pub imports: Vec<ImportedName>,
}

pub fn analyze(code: &str, is_module: bool) -> Analysis {
    thread_local! {
        static MEMORY: RefCell<Allocator> = RefCell::new(Allocator::default());
    }
    MEMORY.with_borrow_mut(|allocator| {
        let analysis = analyze_in(allocator, code, is_module);
        allocator.reset();
        analysis
    })
}

fn analyze_in(allocator: &Allocator, code: &str, is_module: bool) -> Analysis {
    let kind = if is_module {
        SourceType::mjs()
    } else {
        SourceType::cjs()
    };
    let parsed = Parser::new(allocator, code, kind.with_jsx(true))
        .with_options(ParseOptions {
            parse_regular_expression: true,
            ..ParseOptions::default()
        })
        .parse();
    let findings: Vec<_> = parsed
        .diagnostics
        .errors()
        .map(|problem| messages::translate(problem, code))
        .collect();
    if parsed.fatal_error || !findings.is_empty() {
        return Analysis {
            findings,
            ..Analysis::default()
        };
    }
    let checked = SemanticBuilder::new_compiler()
        .with_check_syntax_error(true)
        .build(&parsed.program);
    let mut analysis = rules::check(&parsed.program, checked.semantic.scoping(), is_module);
    analysis.findings.extend(
        checked
            .diagnostics
            .errors()
            .map(|problem| messages::translate(problem, code)),
    );
    analysis
}

pub fn locate(findings: &[Finding], compiled: &Compiled) -> Vec<Diagnostic> {
    let locator = Locator::new(&compiled.code, &compiled.segments);
    let mut diagnostics: Vec<_> = findings
        .iter()
        .map(|finding| locator.diagnostic(finding))
        .collect();
    arrange(&mut diagnostics);
    diagnostics
}

fn arrange(diagnostics: &mut Vec<Diagnostic>) {
    diagnostics.sort_by_key(|diagnostic| (diagnostic.line, diagnostic.column, diagnostic.severity));
    diagnostics.dedup_by(|next, previous| {
        (next.line, next.column) == (previous.line, previous.column)
            && (next.code == previous.code || previous.severity == Severity::Error)
    });
}

pub fn inspect(source: &str) -> (Compiled, Vec<Diagnostic>) {
    let (compiled, mut diagnostics) = compile_with_problems(source);
    let mut findings = analyze(&compiled.code, compiled.is_module).findings;
    if !diagnostics.is_empty() {
        findings.retain(|finding| finding.code != "invalid-syntax");
    }
    diagnostics.extend(locate(&findings, &compiled));
    arrange(&mut diagnostics);
    (compiled, diagnostics)
}

pub fn validate(source: &str) -> Vec<Diagnostic> {
    inspect(source).1
}

#[cfg(test)]
mod tests;
