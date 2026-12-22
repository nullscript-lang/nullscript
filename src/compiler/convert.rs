use super::diagnostic::{Diagnostic, LineIndex, Problem};
use super::emit::{apply, Edit};
use super::reader::{read, Dialect};
use super::scope::resolve;
use super::token::{Group, Role, Token, TokenKind};
use crate::language::keywords::Vocabulary;
use std::borrow::Cow;

pub fn convert(source: &str) -> Result<String, Vec<Diagnostic>> {
    let (mut tokens, mut problems) = read(source, Dialect::JavaScript);
    if problems.is_empty() {
        problems = resolve(source, &mut tokens, Dialect::JavaScript).problems;
    }
    if !problems.is_empty() {
        return Err(LineIndex::new(source).diagnostics(problems));
    }
    let writer = NullScriptEmitter {
        source,
        tokens: &tokens,
    };
    let converted = apply(source, &tokens, |index| writer.edit(index)).code;
    verify(source, &tokens, &converted)?;
    Ok(converted)
}

fn verify(source: &str, tokens: &[Token], converted: &str) -> Result<(), Vec<Diagnostic>> {
    let compiled = super::compile_with(converted, &|_| None)?;
    let (actual, _) = read(&compiled.code, Dialect::JavaScript);
    let mismatch = tokens
        .iter()
        .map(|token| &source[token.start..token.end])
        .zip(
            actual
                .iter()
                .map(|token| &compiled.code[token.start..token.end])
                .chain(std::iter::repeat("")),
        )
        .position(|(expected, found)| expected != found)
        .or_else(|| (actual.len() > tokens.len()).then(|| tokens.len().saturating_sub(1)));
    match mismatch {
        None => Ok(()),
        Some(index) => {
            let token = &tokens[index];
            let problem = Problem::new(
                token.start,
                token.end,
                "unsupported-syntax",
                format!(
                    "'{}' cannot be expressed in NullScript here.",
                    &source[token.start..token.end]
                ),
            );
            Err(LineIndex::new(source).diagnostics(vec![problem]))
        }
    }
}

struct NullScriptEmitter<'a> {
    source: &'a str,
    tokens: &'a [Token],
}

impl<'a> NullScriptEmitter<'a> {
    fn text(&self, index: usize) -> &'a str {
        let token = &self.tokens[index];
        &self.source[token.start..token.end]
    }

    fn role(&self, index: usize) -> Option<Role> {
        self.tokens.get(index).map(|token| token.role)
    }

    fn edit(&self, index: usize) -> Edit<'a> {
        let token = &self.tokens[index];
        let text = self.text(index);
        let vocabulary = Vocabulary::current();
        let word = |word: &'static str| Edit::Text(Cow::Borrowed(word));
        match token.role {
            Role::Keyword("default")
                if index > 0 && self.role(index - 1) == Some(Role::Keyword("export")) =>
            {
                Edit::Keep
            }
            Role::Keyword(canonical) => vocabulary.for_syntax(canonical).map_or(Edit::Keep, word),
            Role::Modifier(canonical) => vocabulary.for_syntax(canonical).map_or(Edit::Keep, word),
            Role::MemberName if text == "constructor" && self.is_class_method(index) => {
                vocabulary.for_syntax(text).map_or(Edit::Keep, word)
            }
            Role::Reference => vocabulary.for_global(text).map_or(Edit::Keep, word),
            Role::Shorthand => Edit::Keep,
            Role::Plain if token.kind == TokenKind::Punctuator => self.operator(index, text),
            _ => Edit::Keep,
        }
    }

    fn is_class_method(&self, index: usize) -> bool {
        let is_method = self
            .tokens
            .get(index + 1)
            .is_some_and(|token| token.group == Group::Parameters);
        let container = self.tokens.get(self.tokens[index].container);
        is_method && container.is_some_and(|token| token.group == Group::Class)
    }

    fn operator(&self, index: usize, text: &str) -> Edit<'a> {
        let Some(word) = Vocabulary::current().for_syntax(text) else {
            return Edit::Keep;
        };
        let token = &self.tokens[index];
        let is_tag = self
            .tokens
            .get(token.container)
            .is_some_and(|container| container.group == Group::Element);
        if is_tag {
            return Edit::Keep;
        }
        let bytes = self.source.as_bytes();
        let is_tight = |byte: Option<&u8>| byte.is_some_and(|byte| !byte.is_ascii_whitespace());
        let previous = token
            .start
            .checked_sub(1)
            .and_then(|start| bytes.get(start));
        let joins_word = previous
            .is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$'));
        let needs_space = if text == "!" {
            joins_word
        } else {
            is_tight(previous)
        };
        let before = if needs_space { " " } else { "" };
        let after = if is_tight(bytes.get(token.end)) {
            " "
        } else {
            ""
        };
        Edit::Text(Cow::Owned(format!("{before}{word}{after}")))
    }
}
