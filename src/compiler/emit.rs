use super::reader::Dialect;
use super::source_map::Segment;
use super::token::{Group, Role, Token, TokenKind};
use crate::language::keywords::Vocabulary;
use std::borrow::Cow;

pub enum Edit<'a> {
    Keep,
    Drop,
    Text(Cow<'a, str>),
    Glue(Cow<'a, str>),
}

#[derive(Clone, Copy, Default)]
struct Cursor {
    line: usize,
    column: usize,
}

impl Cursor {
    fn advance(&mut self, text: &str) {
        match text.rfind('\n') {
            Some(last) => {
                self.line += text.bytes().filter(|byte| *byte == b'\n').count();
                self.column = text[last + 1..].encode_utf16().count();
            }
            None => self.column += text.encode_utf16().count(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Statement {
    pub line: usize,
    pub offset: usize,
}

fn utf16_length(text: &str) -> usize {
    text.encode_utf16().count()
}

pub struct Emitted {
    pub code: String,
    pub statements: Vec<Statement>,
    pub segments: Vec<Segment>,
}

pub fn apply<'a>(
    source: &'a str,
    tokens: &[Token],
    tracks_positions: bool,
    mut edit: impl FnMut(usize) -> Edit<'a>,
) -> Emitted {
    let mut code = String::with_capacity(source.len() + source.len() / 16);
    let mut segments = Vec::with_capacity(if tracks_positions { tokens.len() } else { 0 });
    let mut statements = Vec::new();
    let mut copied = 0;
    let mut trims_gap = false;
    let mut generated = Cursor::default();
    let mut original = Cursor::default();
    for (index, token) in tokens.iter().enumerate() {
        let source_gap = &source[copied..token.start];
        let gap = if trims_gap {
            source_gap.trim_start_matches([' ', '\t'])
        } else {
            source_gap
        };
        if tracks_positions {
            original.advance(source_gap);
            generated.advance(gap);
        }
        code.push_str(gap);
        copied = token.end;
        let source_text = &source[token.start..token.end];
        let edit = edit(index);
        trims_gap = matches!(edit, Edit::Drop | Edit::Glue(_));
        let text = match edit {
            Edit::Keep => Some(Cow::Borrowed(source_text)),
            Edit::Text(text) | Edit::Glue(text) => Some(text),
            Edit::Drop => None,
        };
        if let Some(text) = text {
            if tracks_positions && accepts_statement_before(source, tokens, index) {
                statements.push(Statement {
                    line: original.line + 1,
                    offset: code.len(),
                });
            }
            if tracks_positions {
                segments.push(Segment {
                    generated_line: generated.line,
                    generated_column: generated.column,
                    source_line: original.line,
                    source_column: original.column,
                    source_length: utf16_length(source_text),
                });
                generated.advance(&text);
            }
            code.push_str(&text);
        }
        if tracks_positions {
            original.advance(source_text);
        }
    }
    code.push_str(&source[copied..]);
    Emitted {
        code,
        statements,
        segments,
    }
}

fn accepts_statement_before(source: &str, tokens: &[Token], index: usize) -> bool {
    let token = &tokens[index];
    let is_closer = token.mate < index;
    if is_closer
        || !token.starts_statement
        || matches!(
            token.role,
            Role::Keyword("case" | "default" | "else" | "catch" | "finally")
        )
    {
        return false;
    }
    let Some(previous) = index.checked_sub(1).map(|index| &tokens[index]) else {
        return true;
    };
    let text = &source[previous.start..previous.end];
    let closes_header = tokens.get(previous.mate).is_some_and(|open| {
        matches!(
            open.group,
            Group::Condition | Group::ForHeader | Group::CatchParameter
        )
    });
    let is_loop_tail = text == "}" && token.role == Role::Keyword("while");
    let needs_body = matches!(previous.role, Role::Keyword("else" | "do" | "export"));
    !closes_header && !is_loop_tail && !needs_body && text != ":"
}

pub struct JavaScriptEmitter<'a> {
    pub dialect: Dialect,
    pub tracks_positions: bool,
    pub source: &'a str,
    pub tokens: &'a [Token],
    pub rewrite_specifier: &'a dyn Fn(&str) -> Option<String>,
}

fn is_member_prefix(role: Role) -> bool {
    matches!(
        role,
        Role::Modifier(_) | Role::FunctionInMember | Role::VariableInMember
    )
}

impl<'a> JavaScriptEmitter<'a> {
    pub fn emit(&self) -> Emitted {
        apply(self.source, self.tokens, self.tracks_positions, |index| {
            self.edit(index)
        })
    }

    fn text(&self, index: usize) -> &'a str {
        let token = &self.tokens[index];
        &self.source[token.start..token.end]
    }

    fn role(&self, index: usize) -> Option<Role> {
        self.tokens.get(index).map(|token| token.role)
    }

    fn vocabulary(&self) -> &'static Vocabulary {
        self.dialect
            .vocabulary()
            .unwrap_or_else(Vocabulary::current)
    }

    fn global(&self, word: &str) -> Option<&'static str> {
        if word == "self" && self.dialect == Dialect::Legacy {
            Some("this")
        } else {
            self.vocabulary().global(word)
        }
    }

    fn edit(&self, index: usize) -> Edit<'a> {
        let token = &self.tokens[index];
        let text = self.text(index);
        let replace = |replacement: &'static str| Edit::Text(Cow::Borrowed(replacement));
        match token.role {
            Role::Keyword("!") => Edit::Glue(Cow::Borrowed("!")),
            Role::Keyword("function") if self.role(index + 1) == Some(Role::AsyncAfterFunction) => {
                replace("async function")
            }
            Role::Keyword(canonical) => replace(canonical),
            Role::AsyncDeclaration => replace("async function"),
            Role::AsyncAfterFunction
            | Role::DefaultImport
            | Role::StaticAccess
            | Role::ConstructorCall => Edit::Drop,
            Role::Modifier(_) | Role::FunctionInMember | Role::VariableInMember => {
                self.member_prefix(index)
            }
            Role::ConsoleMember => self.vocabulary().console(text).map_or(Edit::Keep, replace),
            Role::Reference => self.global(text).map_or(Edit::Keep, replace),
            Role::Shorthand => self.global(text).map_or(Edit::Keep, |target| {
                Edit::Text(Cow::Owned(format!("{text}: {target}")))
            }),
            Role::MemberName
                if self.in_class(token)
                    && self.vocabulary().syntax(text) == Some("constructor") =>
            {
                replace("constructor")
            }
            Role::Specifier => self.specifier(text),
            Role::Plain if token.kind == TokenKind::Punctuator && text == "." => {
                let follows_static = index > 0 && self.role(index - 1) == Some(Role::StaticAccess);
                let precedes_constructor = self.role(index + 1) == Some(Role::ConstructorCall);
                if follows_static || precedes_constructor {
                    Edit::Drop
                } else {
                    Edit::Keep
                }
            }
            _ => Edit::Keep,
        }
    }

    fn in_class(&self, token: &Token) -> bool {
        self.tokens
            .get(token.container)
            .is_some_and(|container| container.group == Group::Class)
    }

    fn member_prefix(&self, index: usize) -> Edit<'a> {
        if index > 0 && self.role(index - 1).is_some_and(is_member_prefix) {
            return Edit::Drop;
        }
        let present: Vec<_> = self.tokens[index..]
            .iter()
            .take_while(|token| is_member_prefix(token.role))
            .map(|token| token.role)
            .collect();
        let modifiers: Vec<_> = ["static", "async", "get", "set"]
            .into_iter()
            .filter(|modifier| present.contains(&Role::Modifier(modifier)))
            .collect();
        if modifiers.is_empty() {
            Edit::Drop
        } else {
            Edit::Text(Cow::Owned(modifiers.join(" ")))
        }
    }

    fn specifier(&self, text: &str) -> Edit<'a> {
        let quote = &text[..1];
        match (self.rewrite_specifier)(&text[1..text.len() - 1]) {
            Some(target) => Edit::Text(Cow::Owned(format!("{quote}{target}{quote}"))),
            None => Edit::Keep,
        }
    }
}
