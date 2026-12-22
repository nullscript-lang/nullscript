use super::diagnostic::Problem;
use super::reader::Dialect;
use super::token::{Group, Role, Token, TokenKind, NO_TOKEN};
use crate::language::keywords::{find, global_alias, is_reserved, nullscript_for_global};
use std::collections::HashMap;

struct FunctionRange {
    start: usize,
    end: usize,
    is_async: bool,
}

pub struct Scopes<'a> {
    source: &'a str,
    dialect: Dialect,
    shadows: HashMap<&'a str, Vec<(usize, usize)>>,
    functions: Vec<FunctionRange>,
    problems: Vec<Problem>,
    has_module_syntax: bool,
}

pub struct Resolution {
    pub is_module: bool,
    pub problems: Vec<Problem>,
}

pub fn is_soft_alias(word: &str) -> bool {
    matches!(word, "self" | "parent") || global_alias(word).is_some()
}

pub fn resolve(source: &str, tokens: &mut [Token], dialect: Dialect) -> Resolution {
    let mut scopes = Scopes {
        source,
        dialect,
        shadows: HashMap::new(),
        functions: Vec::new(),
        problems: Vec::new(),
        has_module_syntax: false,
    };
    scopes.collect(tokens);
    scopes.merge_shadows();
    scopes.resolve_references(tokens);
    scopes.check_await(tokens);
    if dialect == Dialect::NullScript {
        scopes.check_reserved_names(tokens);
        scopes.check_javascript_statements(tokens);
    }
    Resolution {
        is_module: scopes.has_module_syntax,
        problems: scopes.problems,
    }
}

impl<'a> Scopes<'a> {
    fn text(&self, token: &Token) -> &'a str {
        &self.source[token.start..token.end]
    }

    fn is(&self, tokens: &[Token], index: usize, text: &str) -> bool {
        tokens
            .get(index)
            .is_some_and(|token| token.kind == TokenKind::Punctuator && self.text(token) == text)
    }

    fn after(tokens: &[Token], index: usize) -> usize {
        match tokens.get(index) {
            Some(token) if token.mate != NO_TOKEN && token.mate > index => token.mate + 1,
            _ => index + 1,
        }
    }

    fn collect(&mut self, tokens: &mut [Token]) {
        for index in 0..tokens.len() {
            match tokens[index].role {
                Role::Keyword("let" | "const" | "var") => self.collect_variables(tokens, index),
                Role::Keyword("function") => self.collect_function_name(tokens, index),
                Role::AsyncDeclaration => {
                    let range = self.enclosing_scope(tokens, index);
                    self.declare(tokens, index + 1, range);
                }
                Role::Keyword("class") => {
                    if tokens
                        .get(index + 1)
                        .is_some_and(|token| token.role == Role::Declaration)
                    {
                        let range = self.enclosing_scope(tokens, index);
                        self.declare(tokens, index + 1, range);
                    }
                }
                Role::Keyword("import") => self.collect_imports(tokens, index),
                Role::Keyword("export") => self.has_module_syntax = true,
                _ => {}
            }
            if tokens[index].group == Group::Parameters {
                self.collect_parameters(tokens, index);
            }
            if tokens[index].group == Group::CatchParameter {
                let end = Self::closing(tokens, Self::after(tokens, index));
                self.declare_pattern(tokens, index + 1, (index, end));
            }
            if self.is(tokens, index, "=>") {
                self.collect_arrow(tokens, index);
            }
        }
    }

    fn closing(tokens: &[Token], index: usize) -> usize {
        tokens
            .get(index)
            .map(|token| token.mate)
            .filter(|mate| *mate != NO_TOKEN)
            .unwrap_or(index)
    }

    fn enclosing_scope(&self, tokens: &[Token], index: usize) -> (usize, usize) {
        let mut container = tokens[index].container;
        while container != NO_TOKEN {
            if tokens[container].group.is_scope() {
                return (container, Self::closing(tokens, container));
            }
            container = tokens[container].container;
        }
        (0, tokens.len())
    }

    fn enclosing_function(&self, tokens: &[Token], index: usize) -> (usize, usize) {
        let mut container = tokens[index].container;
        while container != NO_TOKEN {
            if matches!(tokens[container].group, Group::Function { .. }) {
                return (container, Self::closing(tokens, container));
            }
            container = tokens[container].container;
        }
        (0, tokens.len())
    }

    fn statement_end(&self, tokens: &[Token], start: usize) -> usize {
        let mut index = start;
        while let Some(token) = tokens.get(index) {
            let is_header = matches!(
                token.role,
                Role::Keyword(
                    "if" | "for"
                        | "while"
                        | "with"
                        | "switch"
                        | "catch"
                        | "else"
                        | "try"
                        | "finally"
                        | "do"
                )
            );
            if is_header {
                index += 1;
                while tokens
                    .get(index)
                    .is_some_and(|next| next.role == Role::Keyword("await"))
                {
                    index += 1;
                }
                if tokens.get(index).is_some_and(|next| {
                    matches!(
                        next.group,
                        Group::Condition | Group::ForHeader | Group::CatchParameter
                    )
                }) {
                    index = Self::after(tokens, index);
                }
                continue;
            }
            let end = if self.is(tokens, index, "{") {
                Self::closing(tokens, index)
            } else {
                let mut end = Self::after(tokens, index);
                while let Some(next) = tokens.get(end) {
                    if next.starts_statement
                        || self.is(tokens, end, ";")
                        || self.closes(tokens, end)
                    {
                        break;
                    }
                    end = Self::after(tokens, end);
                }
                end
            };
            let follows = tokens.get(end + 1).map(|next| next.role);
            if matches!(follows, Some(Role::Keyword("else" | "catch" | "finally"))) {
                index = end + 1;
                continue;
            }
            return end;
        }
        tokens.len()
    }

    fn closes(&self, tokens: &[Token], index: usize) -> bool {
        tokens[index].mate != NO_TOKEN && tokens[index].mate < index
    }

    fn collect_variables(&mut self, tokens: &mut [Token], keyword: usize) {
        let container = tokens[keyword].container;
        let is_var = tokens[keyword].role == Role::Keyword("var");
        let in_header = container != NO_TOKEN && tokens[container].group == Group::ForHeader;
        let range = if is_var {
            self.enclosing_function(tokens, keyword)
        } else if in_header {
            let body = Self::after(tokens, container);
            (container, self.statement_end(tokens, body))
        } else {
            self.enclosing_scope(tokens, keyword)
        };
        let mut index = keyword + 1;
        loop {
            index = self.declare_pattern(tokens, index, range);
            if self.is(tokens, index, ":") {
                self.type_annotation(&tokens[index]);
                return;
            }
            if self.is(tokens, index, "=") {
                index += 1;
                while let Some(token) = tokens.get(index) {
                    let ends = token.starts_statement
                        || self.is(tokens, index, ",")
                        || self.is(tokens, index, ";")
                        || self.closes(tokens, index);
                    if ends {
                        break;
                    }
                    index = Self::after(tokens, index);
                }
            }
            if !self.is(tokens, index, ",") {
                return;
            }
            index += 1;
        }
    }

    fn type_annotation(&mut self, token: &Token) {
        self.problems.push(Problem::new(
            token.start,
            token.end,
            "typescript-syntax",
            "Type annotations are TypeScript syntax and are not supported.",
        ));
    }

    fn collect_function_name(&mut self, tokens: &mut [Token], keyword: usize) {
        let mut name = keyword + 1;
        while self.is(tokens, name, "*")
            || tokens
                .get(name)
                .is_some_and(|token| token.role == Role::AsyncAfterFunction)
        {
            name += 1;
        }
        if tokens
            .get(name)
            .is_none_or(|token| token.role != Role::Declaration)
        {
            return;
        }
        let first = if keyword > 0 && tokens[keyword - 1].role == Role::Keyword("async") {
            keyword - 1
        } else {
            keyword
        };
        let is_default = first > 0 && tokens[first - 1].role == Role::Keyword("default");
        let range = if tokens[first].starts_statement || is_default {
            self.enclosing_scope(tokens, keyword)
        } else {
            let body = Self::after(tokens, name + 1);
            (keyword, Self::closing(tokens, body))
        };
        self.declare(tokens, name, range);
    }

    fn collect_imports(&mut self, tokens: &mut [Token], keyword: usize) {
        if self.is(tokens, keyword + 1, "(") {
            return;
        }
        self.has_module_syntax = true;
        if self.is(tokens, keyword + 1, ".") {
            return;
        }
        let everywhere = (0, tokens.len());
        let mut index = keyword + 1;
        while index < tokens.len()
            && tokens[index].role != Role::Specifier
            && !tokens[index].starts_statement
        {
            if tokens[index].role == Role::Declaration {
                self.declare(tokens, index, everywhere);
            } else if tokens[index].role == Role::ModuleName {
                let ends_entry = self.is(tokens, index + 1, ",") || self.is(tokens, index + 1, "}");
                if ends_entry {
                    let word = self.text(&tokens[index]);
                    if self.dialect == Dialect::NullScript && is_reserved(word) {
                        self.problems.push(Problem::new(
                            tokens[index].start,
                            tokens[index].end,
                            "reserved-keyword",
                            format!("'{word}' is a reserved keyword. Import it under another name: '{word} as {word}Import'."),
                        ));
                    }
                    self.shadow(word, everywhere);
                }
            }
            index += 1;
        }
    }

    fn collect_parameters(&mut self, tokens: &mut [Token], open: usize) {
        let close = Self::closing(tokens, open);
        let body = close + 1;
        if self.is(tokens, body, ":") {
            self.type_annotation(&tokens[body]);
        }
        let end = Self::closing(tokens, body);
        let is_async = matches!(
            tokens.get(body).map(|token| token.group),
            Some(Group::Function { is_async: true, .. })
        );
        self.functions.push(FunctionRange {
            start: open,
            end,
            is_async,
        });
        self.declare_parameters(tokens, open, (open, end));
    }

    fn declare_parameters(&mut self, tokens: &mut [Token], open: usize, range: (usize, usize)) {
        let close = Self::closing(tokens, open);
        let mut index = open + 1;
        while index < close {
            index = self.declare_pattern(tokens, index, range);
            let is_optional = self.is(tokens, index, "?");
            if self.is(tokens, index, ":") || is_optional {
                self.type_annotation(&tokens[index]);
            }
            while index < close && !self.is(tokens, index, ",") {
                index = Self::after(tokens, index);
            }
            index += 1;
        }
    }

    fn collect_arrow(&mut self, tokens: &mut [Token], arrow: usize) {
        let Some(last) = arrow.checked_sub(1) else {
            return;
        };
        let has_parentheses = self.is(tokens, last, ")");
        let start = if has_parentheses {
            tokens[last].mate
        } else {
            last
        };
        if start == NO_TOKEN {
            return;
        }
        let body = arrow + 1;
        let end = if tokens
            .get(body)
            .is_some_and(|token| matches!(token.group, Group::Function { .. }))
        {
            Self::closing(tokens, body)
        } else {
            let mut end = body;
            while let Some(token) = tokens.get(end) {
                let ends = (token.starts_statement && end > body)
                    || self.is(tokens, end, ",")
                    || self.is(tokens, end, ";")
                    || self.closes(tokens, end);
                if ends {
                    break;
                }
                end = Self::after(tokens, end);
            }
            end.saturating_sub(1)
        };
        let is_async = start > 0 && tokens[start - 1].role == Role::Keyword("async");
        self.functions.push(FunctionRange {
            start,
            end,
            is_async,
        });
        if has_parentheses {
            self.declare_parameters(tokens, start, (start, end));
        } else {
            self.declare(tokens, start, (start, end));
        }
    }

    fn declare_pattern(
        &mut self,
        tokens: &mut [Token],
        start: usize,
        range: (usize, usize),
    ) -> usize {
        let start = if self.is(tokens, start, "...") {
            start + 1
        } else {
            start
        };
        let mut pending = vec![start];
        while let Some(index) = pending.pop() {
            let Some(token) = tokens.get(index) else {
                continue;
            };
            if token.kind == TokenKind::Word {
                self.declare(tokens, index, range);
                continue;
            }
            let is_object = self.is(tokens, index, "{");
            if !is_object && !self.is(tokens, index, "[") {
                continue;
            }
            let close = Self::closing(tokens, index);
            let mut entry = index + 1;
            while entry < close {
                let mut target = if self.is(tokens, entry, "...") {
                    entry + 1
                } else {
                    entry
                };
                if is_object {
                    let after_key = Self::after(tokens, target);
                    if self.is(tokens, after_key, ":") {
                        target = after_key + 1;
                    }
                }
                if !self.is(tokens, target, ",") {
                    pending.push(target);
                }
                while entry < close && !self.is(tokens, entry, ",") {
                    entry = Self::after(tokens, entry);
                }
                entry += 1;
            }
        }
        Self::after(tokens, start)
    }

    fn declare(&mut self, tokens: &mut [Token], index: usize, range: (usize, usize)) {
        let Some(token) = tokens.get_mut(index) else {
            return;
        };
        if token.kind != TokenKind::Word {
            return;
        }
        if matches!(token.role, Role::Reference | Role::Shorthand) {
            token.role = Role::Declaration;
        }
        let word = &self.source[token.start..token.end];
        self.shadow(word, range);
    }

    fn shadow(&mut self, word: &'a str, range: (usize, usize)) {
        if self.dialect == Dialect::JavaScript || word == "kindof" || is_soft_alias(word) {
            self.shadows.entry(word).or_default().push(range);
        }
    }

    fn merge_shadows(&mut self) {
        for ranges in self.shadows.values_mut() {
            ranges.sort_unstable();
            let mut merged: Vec<(usize, usize)> = Vec::with_capacity(ranges.len());
            for (start, end) in ranges.drain(..) {
                match merged.last_mut() {
                    Some(last) if start <= last.1 => last.1 = last.1.max(end),
                    _ => merged.push((start, end)),
                }
            }
            *ranges = merged;
        }
    }

    fn is_shadowed(&self, word: &str, index: usize) -> bool {
        self.shadows.get(word).is_some_and(|ranges| {
            let position = ranges.partition_point(|(start, _)| *start <= index);
            position > 0 && ranges[position - 1].1 >= index
        })
    }

    fn inside_member(&self, tokens: &[Token], index: usize) -> bool {
        let mut container = tokens[index].container;
        while container != NO_TOKEN {
            match tokens[container].group {
                Group::Class | Group::Function { member: true, .. } => return true,
                _ => container = tokens[container].container,
            }
        }
        false
    }

    fn resolve_references(&mut self, tokens: &mut [Token]) {
        for index in 0..tokens.len() {
            let role = tokens[index].role;
            if role == Role::ConsoleMember {
                let object = self.text(&tokens[index - 2]);
                if self.is_shadowed(object, index - 2) {
                    tokens[index].role = Role::Property;
                }
                continue;
            }
            if self.dialect == Dialect::JavaScript {
                let alias = match role {
                    Role::Keyword("this") => Some("self"),
                    Role::Keyword("super") => Some("parent"),
                    Role::Reference => nullscript_for_global(self.text(&tokens[index])),
                    _ => None,
                };
                if alias.is_some_and(|alias| self.is_shadowed(alias, index)) {
                    tokens[index].role = Role::Property;
                    continue;
                }
            }
            if role == Role::Keyword("typeof") && self.is_shadowed("kindof", index) {
                if self.text(&tokens[index]) == "kindof" {
                    tokens[index].role = Role::Property;
                }
                continue;
            }
            if !matches!(role, Role::Reference | Role::Shorthand) {
                continue;
            }
            let word = self.text(&tokens[index]);
            if self.dialect == Dialect::JavaScript {
                let is_free = !self.is_shadowed(word, index);
                let clashes = is_reserved(word) || (is_free && is_soft_alias(word));
                if clashes {
                    self.problems.push(Problem::new(
                        tokens[index].start,
                        tokens[index].end,
                        "name-conflict",
                        format!("'{word}' has a special meaning in NullScript. Rename it before converting."),
                    ));
                }
                tokens[index].role = match role {
                    Role::Reference if is_free => Role::Reference,
                    Role::Shorthand => Role::Shorthand,
                    _ => Role::Property,
                };
                continue;
            }
            if !is_soft_alias(word) {
                continue;
            }
            let shadowed = self.is_shadowed(word, index);
            let is_super = word == "parent"
                && !shadowed
                && (self.is(tokens, index + 1, ".")
                    || self.is(tokens, index + 1, "(")
                    || self.is(tokens, index + 1, "["))
                && self.inside_member(tokens, index);
            if is_super {
                tokens[index].role = Role::Keyword("super");
            } else if shadowed || word == "parent" {
                tokens[index].role = Role::Property;
                if tokens
                    .get(index + 2)
                    .is_some_and(|token| token.role == Role::ConstructorCall)
                {
                    tokens[index + 2].role = Role::Property;
                }
            }
        }
        if self.dialect == Dialect::JavaScript {
            self.check_declared_names(tokens);
        }
    }

    fn check_declared_names(&mut self, tokens: &[Token]) {
        for token in tokens
            .iter()
            .filter(|token| token.role == Role::Declaration)
        {
            let word = self.text(token);
            if is_reserved(word) {
                self.problems.push(Problem::new(
                    token.start,
                    token.end,
                    "name-conflict",
                    format!(
                        "'{word}' is a reserved NullScript keyword. Rename it before converting."
                    ),
                ));
            }
        }
    }

    fn check_await(&mut self, tokens: &[Token]) {
        self.functions
            .sort_unstable_by_key(|function| function.start);
        let mut functions = std::mem::take(&mut self.functions).into_iter().peekable();
        let mut open: Vec<FunctionRange> = Vec::new();
        for (index, token) in tokens.iter().enumerate() {
            while let Some(function) = functions.next_if(|function| function.start <= index) {
                open.push(function);
            }
            while open.last().is_some_and(|function| function.end < index) {
                open.pop();
            }
            if token.role != Role::Keyword("await") {
                continue;
            }
            match open.last() {
                None => self.has_module_syntax = true,
                Some(function) if !function.is_async && self.dialect == Dialect::NullScript => {
                    let word = self.text(token);
                    self.problems.push(Problem::new(
                        token.start,
                        token.end,
                        "await-outside-async",
                        format!("'{word}' is only allowed inside a 'later' function. Mark the enclosing function with 'later'."),
                    ));
                }
                _ => {}
            }
        }
    }

    fn check_reserved_names(&mut self, tokens: &[Token]) {
        for token in tokens {
            if !matches!(
                token.role,
                Role::Reference | Role::Declaration | Role::Shorthand
            ) {
                continue;
            }
            let word = self.text(token);
            let Some(keyword) = find(word).filter(|_| is_reserved(word)) else {
                continue;
            };
            let message = if token.role == Role::Declaration {
                format!(
                    "Cannot use '{word}' as a name because it is the NullScript keyword for '{}'.",
                    keyword.javascript
                )
            } else {
                format!("Unexpected keyword '{word}' ('{}').", keyword.javascript)
            };
            self.problems.push(Problem::new(
                token.start,
                token.end,
                "reserved-keyword",
                message,
            ));
        }
    }

    fn check_javascript_statements(&mut self, tokens: &[Token]) {
        for (index, token) in tokens.iter().enumerate() {
            if !(token.newline_before || index == 0) {
                continue;
            }
            let word = self.text(token);
            let replacement = match (token.role, word) {
                (Role::Keyword("function"), "function") if !self.is(tokens, index + 1, "(") => {
                    "run"
                }
                (Role::Keyword("const"), "const") => "fixed",
                (Role::Keyword("if"), "if") => "whatever",
                (Role::Keyword("else"), "else") => "otherwise",
                (Role::Keyword("class"), "class") => "model",
                (Role::Keyword("try"), "try") => "test",
                (Role::Keyword("catch"), "catch") => "grab",
                (Role::Keyword("finally"), "finally") => "atLast",
                _ => continue,
            };
            self.problems.push(Problem::new(
                token.start,
                token.end,
                "javascript-keyword",
                format!("Use '{replacement}' instead of the JavaScript keyword '{word}'."),
            ));
        }
    }
}
