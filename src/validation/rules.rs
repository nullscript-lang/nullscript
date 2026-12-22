use super::globals::{is_global, GLOBALS};
use super::suggest::closest;
use super::{Analysis, Exports, Finding, ImportedName};
use crate::compiler::Severity;
use oxc_ast::ast::*;
use oxc_ast_visit::{walk, Visit};
use oxc_semantic::{Scoping, SymbolId};
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{BinaryOperator, UnaryOperator};
use oxc_syntax::scope::ScopeFlags;
use std::collections::HashSet;

const TYPE_NAMES: &[&str] = &[
    "undefined",
    "object",
    "boolean",
    "number",
    "string",
    "function",
    "symbol",
    "bigint",
];

pub fn check<'a>(program: &Program<'a>, scoping: &Scoping, is_module: bool) -> Analysis {
    let mut checker = Checker {
        source: program.source_text,
        comments: program
            .comments
            .iter()
            .map(|comment| comment.span)
            .collect(),
        scoping,
        is_module,
        functions: Vec::new(),
        waiting_functions: Vec::new(),
        async_symbols: HashSet::new(),
        forgotten_waits: Vec::new(),
        kept_ranges: Vec::new(),
        analysis: Analysis::default(),
    };
    checker.visit_program(program);
    checker.report_forgotten_waits();
    checker.report_unused();
    checker.analysis
}

struct Checker<'a, 's> {
    source: &'a str,
    comments: Vec<Span>,
    scoping: &'s Scoping,
    is_module: bool,
    functions: Vec<Span>,
    waiting_functions: Vec<bool>,
    async_symbols: HashSet<SymbolId>,
    forgotten_waits: Vec<(SymbolId, Span)>,
    kept_ranges: Vec<Span>,
    analysis: Analysis,
}

impl<'a> Checker<'a, '_> {
    fn report(
        &mut self,
        severity: Severity,
        span: Span,
        code: &'static str,
        message: impl Into<String>,
        help: impl Into<String>,
    ) {
        self.analysis.findings.push(Finding {
            severity,
            start: span.start,
            end: span.end,
            code,
            message: message.into(),
            help: help.into(),
        });
    }

    fn error(
        &mut self,
        span: Span,
        code: &'static str,
        message: impl Into<String>,
        help: impl Into<String>,
    ) {
        self.report(Severity::Error, span, code, message, help);
    }

    fn warn(
        &mut self,
        span: Span,
        code: &'static str,
        message: impl Into<String>,
        help: impl Into<String>,
    ) {
        self.report(Severity::Warning, span, code, message, help);
    }

    fn text(&self, span: Span) -> &'a str {
        self.source
            .get(span.start as usize..span.end as usize)
            .unwrap_or_default()
    }

    fn line(&self, offset: u32) -> usize {
        self.source
            .get(..offset as usize)
            .unwrap_or_default()
            .matches('\n')
            .count()
            + 1
    }

    fn has_comment(&self, span: Span) -> bool {
        let index = self
            .comments
            .partition_point(|comment| comment.start < span.start);
        self.comments
            .get(index)
            .is_some_and(|comment| comment.end <= span.end)
    }

    fn inside_function(&mut self, span: Span, is_async: bool, visit: impl FnOnce(&mut Self)) {
        self.functions.push(span);
        self.waiting_functions.push(is_async);
        visit(self);
        self.waiting_functions.pop();
        self.functions.pop();
    }

    fn check_reference(&mut self, identifier: &IdentifierReference<'a>) {
        let Some(reference_id) = identifier.reference_id.get() else {
            return;
        };
        let reference = self.scoping.get_reference(reference_id);
        let name = identifier.name.as_str();
        let Some(symbol) = reference.symbol_id() else {
            if !is_global(name) {
                self.unknown_name(name, identifier.span);
            }
            return;
        };
        let flags = self.scoping.symbol_flags(symbol);
        let declared = self.scoping.symbol_span(symbol);
        if reference.is_write() && (flags.is_const_variable() || flags.is_import()) {
            let line = self.line(declared.start);
            let (message, help) = if flags.is_import() {
                (
                    format!("You cannot change '{name}', because it is imported."),
                    format!(
                        "Copy it first, as in 'let my{} = {name};'.",
                        capitalize(name)
                    ),
                )
            } else {
                (
                    format!("You cannot change '{name}', because it is a constant."),
                    format!("If it should change, declare it with 'let' on line {line}."),
                )
            };
            self.error(identifier.span, "constant-changed", message, help);
        }
        let is_lexical = flags.is_block_scoped() && !flags.is_catch_variable();
        let shares_function = self
            .functions
            .last()
            .is_none_or(|function| function.contains_inclusive(declared));
        if is_lexical && identifier.span.start < declared.start && shares_function {
            let line = self.line(declared.start);
            self.error(
                identifier.span,
                "used-too-early",
                format!("'{name}' is used before it exists."),
                format!("It is declared on line {line}. Move that line up, or this one down."),
            );
        }
    }

    fn unknown_name(&mut self, name: &'a str, span: Span) {
        let known = self
            .scoping
            .symbol_names()
            .chain(GLOBALS.iter().copied())
            .chain(std::iter::once("terminal"));
        let help = closest(name, known).map_or_else(
            || "Declare it with 'constant' or 'let', import it, or check the spelling.".to_string(),
            |similar| {
                let similar = if similar == "console" {
                    "terminal"
                } else {
                    similar
                };
                format!("Did you mean '{similar}'?")
            },
        );
        self.warn(
            span,
            "unknown-name",
            format!("Nothing here is called '{name}'."),
            help,
        );
    }

    fn report_forgotten_waits(&mut self) {
        for (symbol, span) in std::mem::take(&mut self.forgotten_waits) {
            if self.async_symbols.contains(&symbol) {
                let name = self.scoping.symbol_name(symbol).to_string();
                self.warn(
                    span,
                    "forgotten-awaiting",
                    format!("The program does not wait for '{name}' here, and its errors are lost."),
                    "Put 'awaiting' in front. If you do not want to wait, write 'voiding' in front.",
                );
            }
        }
    }

    fn report_unused(&mut self) {
        let scoping = self.scoping;
        for symbol in scoping.symbol_ids() {
            let name = scoping.symbol_name(symbol);
            let span = scoping.symbol_span(symbol);
            let flags = scoping.symbol_flags(symbol);
            let is_top_level = scoping.symbol_scope_id(symbol) == scoping.root_scope_id();
            let is_checked =
                flags.is_variable() || flags.is_function() || flags.is_import() || flags.is_class();
            let is_kept = || {
                name.starts_with('_')
                    || flags.is_catch_variable()
                    || (is_top_level && !self.is_module)
                    || self
                        .kept_ranges
                        .iter()
                        .any(|range| range.contains_inclusive(span))
            };
            if !is_checked || !scoping.symbol_is_unused(symbol) || name == "React" || is_kept() {
                continue;
            }
            let (message, help) = if flags.is_import() {
                (
                    format!("'{name}' is imported but never used."),
                    "Remove it from the import.".to_string(),
                )
            } else {
                (
                    format!("'{name}' is never used."),
                    format!("Remove it, or name it '_{name}' to keep it on purpose."),
                )
            };
            self.warn(span, "unused-name", message, help);
        }
    }

    fn check_condition(&mut self, test: &Expression<'a>) {
        match test {
            Expression::AssignmentExpression(assignment) => self.warn(
                assignment.span,
                "assignment-in-condition",
                "This changes a value instead of comparing it.",
                "To compare, use 'equals'. If you mean it, add a second pair of parentheses.",
            ),
            Expression::BooleanLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::FunctionExpression(_)
            | Expression::ObjectExpression(_)
            | Expression::ArrayExpression(_) => self.warn(
                test.span(),
                "constant-condition",
                "This condition never changes, so the choice is always the same.",
                "Compare a variable instead, or remove the condition.",
            ),
            _ => {}
        }
    }

    fn check_comparison(&mut self, comparison: &BinaryExpression<'a>) {
        let (left, right) = (&comparison.left, &comparison.right);
        let is_equality = comparison.operator.is_equality();
        let is_nan = |side: &Expression| matches!(side, Expression::Identifier(identifier) if identifier.name == "NaN");
        if is_equality && (is_nan(left) || is_nan(right)) {
            self.warn(
                comparison.span,
                "never-equal",
                "Nothing equals 'NaN', not even 'NaN'.",
                "Use 'Number.isNaN(value)'.",
            );
            return;
        }
        let is_type_check = |side: &Expression| matches!(side, Expression::UnaryExpression(unary) if unary.operator == UnaryOperator::Typeof);
        for (side, other) in [(left, right), (right, left)] {
            if let (true, Expression::StringLiteral(name)) =
                (is_equality && is_type_check(side), other)
            {
                let name = name.value.as_str().unwrap_or_default();
                if !TYPE_NAMES.contains(&name) {
                    let help = closest(name, TYPE_NAMES.iter().copied()).map_or_else(
                        || format!("Possible types are {}.", TYPE_NAMES.join(", ")),
                        |similar| format!("Did you mean '{similar}'?"),
                    );
                    self.warn(
                        other.span(),
                        "unknown-type",
                        format!("'typename' never gives '{name}'."),
                        help,
                    );
                }
            }
        }
        let is_loose = matches!(
            comparison.operator,
            BinaryOperator::Equality | BinaryOperator::Inequality
        );
        let is_null = |side: &Expression| matches!(side, Expression::NullLiteral(_));
        if is_loose && !is_null(left) && !is_null(right) && !is_type_check(left) {
            let (symbol, strict) = if comparison.operator == BinaryOperator::Equality {
                ("==", "equals")
            } else {
                ("!=", "notequals")
            };
            self.warn(
                comparison.span,
                "loose-comparison",
                format!("'{symbol}' treats different types as the same, so '0 {symbol} \"\"' surprises people."),
                format!("Use '{strict}'."),
            );
        }
        let is_plain = matches!(left, Expression::Identifier(_));
        if is_equality && is_plain && self.text(left.span()) == self.text(right.span()) {
            self.warn(
                comparison.span,
                "compared-to-itself",
                "This compares a value with itself.",
                "One side is probably meant to be something else. To look for 'NaN', use 'Number.isNaN'.",
            );
        }
        let is_membership = matches!(
            comparison.operator,
            BinaryOperator::In | BinaryOperator::Instanceof
        );
        if let (true, Expression::UnaryExpression(unary)) = (is_membership, left) {
            if unary.operator == UnaryOperator::LogicalNot {
                let word = if comparison.operator == BinaryOperator::In {
                    "within"
                } else {
                    "isinstance"
                };
                let value = self.text(unary.argument.span());
                let target = self.text(right.span());
                self.warn(
                    comparison.span,
                    "misplaced-not",
                    format!("'not' applies to '{value}' alone, so this is always false."),
                    format!("Write 'not ({value} {word} {target})'."),
                );
            }
        }
    }

    fn check_statement(&mut self, statement: &ExpressionStatement<'a>) {
        if let Expression::BinaryExpression(comparison) = &statement.expression {
            if comparison.operator.is_equality() || comparison.operator.is_compare() {
                self.warn(
                    statement.span,
                    "unused-result",
                    "This compares two values and then forgets the answer.",
                    "To store a value, use '='. To act on the answer, put it in 'incase (...)'.",
                );
            }
        }
        let Expression::CallExpression(call) = &statement.expression else {
            return;
        };
        let Expression::Identifier(callee) = &call.callee else {
            return;
        };
        let symbol = callee
            .reference_id
            .get()
            .and_then(|id| self.scoping.get_reference(id).symbol_id());
        if let (Some(symbol), Some(true)) = (symbol, self.waiting_functions.last()) {
            self.forgotten_waits.push((symbol, call.span));
        }
    }

    fn check_reachability(&mut self, statements: &[Statement<'a>]) {
        let Some(index) = statements.iter().position(leaves) else {
            return;
        };
        let unreachable = statements[index + 1..].iter().find(|statement| {
            !matches!(
                statement,
                Statement::FunctionDeclaration(_) | Statement::EmptyStatement(_)
            ) && !matches!(statement, Statement::VariableDeclaration(declaration)
                if declaration.declarations.iter().all(|entry| entry.init.is_none()))
        });
        if let Some(statement) = unreachable {
            let line = self.line(statements[index].span().start);
            self.warn(
                statement.span(),
                "never-runs",
                "This code never runs.",
                format!("Line {line} always leaves before it. Remove one of them."),
            );
        }
    }

    fn check_branches(&mut self, choice: &SwitchStatement<'a>) {
        let mut seen: Vec<&str> = Vec::new();
        for (index, branch) in choice.cases.iter().enumerate() {
            if let Some(test) = &branch.test {
                let text = self.text(test.span());
                if test.is_literal() && seen.contains(&text) {
                    self.warn(
                        test.span(),
                        "repeated-case",
                        format!("'case {text}' appears twice, so the second never runs."),
                        "Remove it, or change its value.",
                    );
                }
                seen.push(text);
            }
            let Some(next) = choice.cases.get(index + 1) else {
                continue;
            };
            let falls_through =
                !branch.consequent.is_empty() && !branch.consequent.iter().any(leaves);
            let gap = Span::new(
                branch
                    .consequent
                    .last()
                    .map_or(branch.span.start, |last| last.span().start),
                next.span.start,
            );
            if falls_through && !self.has_comment(gap) {
                self.warn(
                    next.span.shrink_to_start_with(4),
                    "missing-breakout",
                    "The branch above continues into this one.",
                    "End it with 'breakout;'. If you mean it, add a comment there.",
                );
            }
        }
    }

    fn check_keys(&mut self, object: &ObjectExpression<'a>) {
        let mut seen: HashSet<String> = HashSet::new();
        for property in &object.properties {
            let ObjectPropertyKind::ObjectProperty(property) = property else {
                continue;
            };
            let name = match &property.key {
                PropertyKey::StaticIdentifier(name) => name.name.as_str(),
                PropertyKey::StringLiteral(name) => name.value.as_str().unwrap_or_default(),
                _ => continue,
            };
            if !seen.insert(name.to_string()) {
                self.warn(
                    property.key.span(),
                    "repeated-key",
                    format!("'{name}' appears twice in this object, and only the last one counts."),
                    "Remove one, or rename it.",
                );
            }
        }
    }

    fn check_constructor(&mut self, class: &Class<'a>) {
        let Some(heritage) = &class.heritage else {
            return;
        };
        if matches!(heritage.expression, Expression::NullLiteral(_)) {
            return;
        }
        let constructor = class.body.body.iter().find_map(|element| match element {
            ClassElement::MethodDefinition(method)
                if method.kind == MethodDefinitionKind::Constructor =>
            {
                Some(method)
            }
            _ => None,
        });
        let Some(constructor) = constructor else {
            return;
        };
        let mut finder = SuperFinder::default();
        finder.visit_method_definition(constructor);
        if !finder.is_settled {
            self.error(
                constructor.key.span(),
                "missing-superior",
                "This 'construct' never calls the parent class, so creating an object fails.",
                "Call 'superior();' first.",
            );
        }
    }
}

fn capitalize(word: &str) -> String {
    let mut characters = word.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(characters).collect()
    })
}

fn leaves(statement: &Statement) -> bool {
    match statement {
        Statement::ReturnStatement(_)
        | Statement::ThrowStatement(_)
        | Statement::BreakStatement(_)
        | Statement::ContinueStatement(_) => true,
        Statement::BlockStatement(block) => block.body.iter().any(leaves),
        Statement::IfStatement(choice) => {
            leaves(&choice.consequent) && choice.alternate.as_ref().is_some_and(leaves)
        }
        Statement::TryStatement(attempt) => {
            let finishes = attempt
                .finalizer
                .as_ref()
                .is_some_and(|block| block.body.iter().any(leaves));
            let handles = attempt
                .handler
                .as_ref()
                .is_none_or(|handler| handler.body.body.iter().any(leaves));
            finishes || (attempt.block.body.iter().any(leaves) && handles)
        }
        _ => false,
    }
}

trait FirstCharacters {
    fn shrink_to_start_with(self, length: u32) -> Span;
}

impl FirstCharacters for Span {
    fn shrink_to_start_with(self, length: u32) -> Span {
        Span::new(self.start, (self.start + length).min(self.end))
    }
}

#[derive(Default)]
struct SuperFinder {
    is_settled: bool,
}

impl<'a> Visit<'a> for SuperFinder {
    fn visit_super(&mut self, _: &Super) {
        self.is_settled = true;
    }

    fn visit_return_statement(&mut self, statement: &ReturnStatement<'a>) {
        self.is_settled |= statement.argument.is_some();
        walk::walk_return_statement(self, statement);
    }

    fn visit_throw_statement(&mut self, _: &ThrowStatement<'a>) {
        self.is_settled = true;
    }
}

impl<'a> Visit<'a> for Checker<'a, '_> {
    fn visit_identifier_reference(&mut self, identifier: &IdentifierReference<'a>) {
        self.check_reference(identifier);
    }

    fn visit_unary_expression(&mut self, unary: &UnaryExpression<'a>) {
        let probes_name = unary.operator == UnaryOperator::Typeof
            && matches!(unary.argument, Expression::Identifier(_));
        if !probes_name {
            walk::walk_unary_expression(self, unary);
        }
    }

    fn visit_function(&mut self, function: &Function<'a>, flags: ScopeFlags) {
        if function.r#async && !function.generator {
            if let Some(symbol) = function.id.as_ref().and_then(|name| name.symbol_id.get()) {
                self.async_symbols.insert(symbol);
            }
        }
        if function.is_expression() {
            if let Some(name) = &function.id {
                self.kept_ranges.push(name.span);
            }
        }
        self.kept_ranges.push(function.params.span);
        self.inside_function(function.span, function.r#async, |checker| {
            walk::walk_function(checker, function, flags);
        });
    }

    fn visit_arrow_function_expression(&mut self, arrow: &ArrowFunctionExpression<'a>) {
        self.kept_ranges.push(arrow.params.span);
        self.inside_function(arrow.span, arrow.r#async, |checker| {
            walk::walk_arrow_function_expression(checker, arrow);
        });
    }

    fn visit_variable_declarator(&mut self, declarator: &VariableDeclarator<'a>) {
        if let (Some(name), Some(Expression::ArrowFunctionExpression(arrow))) =
            (declarator.id.get_binding_identifier(), &declarator.init)
        {
            if let Some(symbol) = name.symbol_id.get().filter(|_| arrow.r#async) {
                self.async_symbols.insert(symbol);
            }
        }
        walk::walk_variable_declarator(self, declarator);
    }

    fn visit_object_pattern(&mut self, pattern: &ObjectPattern<'a>) {
        if pattern.rest.is_some() {
            self.kept_ranges.push(pattern.span);
        }
        walk::walk_object_pattern(self, pattern);
    }

    fn visit_property_definition(&mut self, property: &PropertyDefinition<'a>) {
        if property.r#static {
            walk::walk_property_definition(self, property);
        } else {
            self.inside_function(property.span, false, |checker| {
                walk::walk_property_definition(checker, property);
            });
        }
    }

    fn visit_class(&mut self, class: &Class<'a>) {
        if class.is_expression() {
            if let Some(name) = &class.id {
                self.kept_ranges.push(name.span);
            }
        }
        self.check_constructor(class);
        walk::walk_class(self, class);
    }

    fn visit_statements(&mut self, statements: &oxc_allocator::ArenaVec<'a, Statement<'a>>) {
        self.check_reachability(statements);
        walk::walk_statements(self, statements);
    }

    fn visit_expression_statement(&mut self, statement: &ExpressionStatement<'a>) {
        self.check_statement(statement);
        walk::walk_expression_statement(self, statement);
    }

    fn visit_if_statement(&mut self, choice: &IfStatement<'a>) {
        self.check_condition(&choice.test);
        walk::walk_if_statement(self, choice);
    }

    fn visit_while_statement(&mut self, repeat: &WhileStatement<'a>) {
        if matches!(repeat.test, Expression::AssignmentExpression(_)) {
            self.check_condition(&repeat.test);
        }
        walk::walk_while_statement(self, repeat);
    }

    fn visit_conditional_expression(&mut self, choice: &ConditionalExpression<'a>) {
        self.check_condition(&choice.test);
        walk::walk_conditional_expression(self, choice);
    }

    fn visit_binary_expression(&mut self, comparison: &BinaryExpression<'a>) {
        self.check_comparison(comparison);
        walk::walk_binary_expression(self, comparison);
    }

    fn visit_switch_statement(&mut self, choice: &SwitchStatement<'a>) {
        self.check_branches(choice);
        walk::walk_switch_statement(self, choice);
    }

    fn visit_object_expression(&mut self, object: &ObjectExpression<'a>) {
        self.check_keys(object);
        walk::walk_object_expression(self, object);
    }

    fn visit_catch_clause(&mut self, clause: &CatchClause<'a>) {
        if clause.body.body.is_empty() && !self.has_comment(clause.body.span) {
            self.warn(
                clause.body.span,
                "hidden-error",
                "Errors disappear here without a trace.",
                "Print the error with 'terminal.error(error);', or add a comment that says why it is safe.",
            );
        }
        walk::walk_catch_clause(self, clause);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        let runs_text =
            matches!(&call.callee, Expression::Identifier(callee) if callee.name == "eval");
        if runs_text {
            self.warn(
                call.span,
                "runs-text",
                "'eval' runs any text as code, including text from an attacker.",
                "To read data, use 'JSON.parse'.",
            );
        }
        walk::walk_call_expression(self, call);
    }

    fn visit_import_declaration(&mut self, import: &ImportDeclaration<'a>) {
        let specifier = import.source.value.as_str().unwrap_or_default().to_string();
        let mut record = |name: Option<String>, span: Span| {
            self.analysis.imports.push(ImportedName {
                specifier: specifier.clone(),
                name,
                start: span.start,
                end: span.end,
            });
        };
        record(None, import.source.span);
        for entry in import.specifiers.iter().flatten() {
            match entry {
                ImportDeclarationSpecifier::ImportSpecifier(entry) => {
                    record(
                        Some(entry.imported.name().to_string()),
                        entry.imported.span(),
                    );
                }
                ImportDeclarationSpecifier::ImportDefaultSpecifier(entry) => {
                    record(Some("default".to_string()), entry.span);
                }
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => {}
            }
        }
    }

    fn visit_export_declaration(&mut self, export: &ExportDeclaration<'a>) {
        self.kept_ranges.push(export.span);
        let names = &mut self.analysis.exports.names;
        match &export.declaration {
            Declaration::VariableDeclaration(declaration) => {
                for entry in &declaration.declarations {
                    let bound = entry.id.get_binding_identifiers();
                    names.extend(bound.iter().map(|name| name.name.to_string()));
                }
            }
            Declaration::FunctionDeclaration(function) => {
                names.extend(function.id.iter().map(|name| name.name.to_string()));
            }
            Declaration::ClassDeclaration(class) => {
                names.extend(class.id.iter().map(|name| name.name.to_string()));
            }
            _ => {}
        }
        walk::walk_export_declaration(self, export);
    }

    fn visit_export_named_declaration(&mut self, export: &ExportNamedDeclaration<'a>) {
        let names = export
            .specifiers
            .iter()
            .map(|entry| entry.exported.name().to_string());
        self.analysis.exports.names.extend(names);
        walk::walk_export_named_declaration(self, export);
    }

    fn visit_export_from_declaration(&mut self, export: &ExportFromDeclaration<'a>) {
        let specifier = export.source.value.as_str().unwrap_or_default().to_string();
        self.analysis.imports.push(ImportedName {
            specifier: specifier.clone(),
            name: None,
            start: export.source.span.start,
            end: export.source.span.end,
        });
        for entry in &export.specifiers {
            let span = entry.local.span();
            self.analysis.imports.push(ImportedName {
                specifier: specifier.clone(),
                name: Some(entry.local.name().to_string()),
                start: span.start,
                end: span.end,
            });
            self.analysis
                .exports
                .names
                .push(entry.exported.name().to_string());
        }
    }

    fn visit_export_all_declaration(&mut self, export: &ExportAllDeclaration<'a>) {
        let exports: &mut Exports = &mut self.analysis.exports;
        match &export.exported {
            Some(name) => exports.names.push(name.name().to_string()),
            None => exports.forwards_everything = true,
        }
        self.analysis.imports.push(ImportedName {
            specifier: export.source.value.as_str().unwrap_or_default().to_string(),
            name: None,
            start: export.source.span.start,
            end: export.source.span.end,
        });
    }

    fn visit_export_default_declaration(&mut self, export: &ExportDefaultDeclaration<'a>) {
        self.kept_ranges.push(export.span);
        self.analysis.exports.names.push("default".to_string());
        walk::walk_export_default_declaration(self, export);
    }
}
