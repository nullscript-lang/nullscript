use super::diagnostic::Problem;
use super::token::{Group, Role, Token, TokenKind, NO_TOKEN};
use crate::language::keywords::{javascript_keyword, Vocabulary};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    NullScript,
    Legacy,
    JavaScript,
}

impl Dialect {
    pub fn vocabulary(self) -> Option<&'static Vocabulary> {
        match self {
            Dialect::NullScript => Some(Vocabulary::current()),
            Dialect::Legacy => Some(Vocabulary::legacy()),
            Dialect::JavaScript => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Member {
    Start,
    Named,
    Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Clause {
    None,
    Import,
    Export,
}

#[derive(Debug, Clone, Copy)]
struct PendingFunction {
    is_expression: bool,
    is_async: bool,
    generator: bool,
    has_parameters: bool,
}

#[derive(Debug, Clone, Copy)]
struct PendingClass {
    is_expression: bool,
    named: bool,
}

#[derive(Debug, Clone)]
struct Frame {
    open: usize,
    group: Group,
    is_expression: bool,
    function: Option<PendingFunction>,
    class: Option<PendingClass>,
    member: Member,
    member_async: bool,
    member_generator: bool,
    at_key: bool,
    ternaries: u32,
    clause: Clause,
    saw_semicolon: bool,
    in_tag: bool,
}

impl Frame {
    fn new(open: usize, group: Group, is_expression: bool) -> Self {
        Self {
            open,
            group,
            is_expression,
            function: None,
            class: None,
            member: Member::Start,
            member_async: false,
            member_generator: false,
            at_key: group == Group::Object,
            ternaries: 0,
            clause: Clause::None,
            saw_semicolon: false,
            in_tag: group == Group::Element,
        }
    }

    fn lists_statements(&self) -> bool {
        matches!(
            self.group,
            Group::None | Group::Block | Group::Switch | Group::Function { .. }
        )
    }
}

#[derive(Debug, Clone, Copy)]
struct Upcoming {
    byte: Option<u8>,
    newline: bool,
    position: usize,
}

impl Upcoming {
    fn is(self, expected: u8) -> bool {
        self.byte == Some(expected)
    }

    fn is_one_of(self, expected: &[u8]) -> bool {
        self.byte.is_some_and(|byte| expected.contains(&byte))
    }

    fn is_word(self) -> bool {
        self.byte.is_some_and(is_word_start)
    }

    fn is_quote(self) -> bool {
        self.is_one_of(b"'\"")
    }

    fn starts_operand(self) -> bool {
        self.byte.is_some_and(|byte| {
            is_word_start(byte) || byte.is_ascii_digit() || b"'\"`([{/+-!~#.".contains(&byte)
        })
    }

    fn ends_statement(self) -> bool {
        self.newline || self.byte.is_none() || self.is_one_of(b";}")
    }
}

fn punctuator_at(bytes: &[u8]) -> Option<&'static str> {
    let at = |index: usize| bytes.get(index).copied().unwrap_or(0);
    let text = match (at(0), at(1), at(2)) {
        (b'(', _, _) => "(",
        (b')', _, _) => ")",
        (b'.', b'.', b'.') => "...",
        (b'.', _, _) => ".",
        (b',', _, _) => ",",
        (b';', _, _) => ";",
        (b'{', _, _) => "{",
        (b'}', _, _) => "}",
        (b'[', _, _) => "[",
        (b']', _, _) => "]",
        (b':', _, _) => ":",
        (b'=', b'=', b'=') => "===",
        (b'=', b'=', _) => "==",
        (b'=', b'>', _) => "=>",
        (b'=', _, _) => "=",
        (b'!', b'=', b'=') => "!==",
        (b'!', b'=', _) => "!=",
        (b'!', _, _) => "!",
        (b'+', b'+', _) => "++",
        (b'+', b'=', _) => "+=",
        (b'+', _, _) => "+",
        (b'-', b'-', _) => "--",
        (b'-', b'=', _) => "-=",
        (b'-', _, _) => "-",
        (b'*', b'*', b'=') => "**=",
        (b'*', b'*', _) => "**",
        (b'*', b'=', _) => "*=",
        (b'*', _, _) => "*",
        (b'/', b'=', _) => "/=",
        (b'/', _, _) => "/",
        (b'%', b'=', _) => "%=",
        (b'%', _, _) => "%",
        (b'&', b'&', b'=') => "&&=",
        (b'&', b'&', _) => "&&",
        (b'&', b'=', _) => "&=",
        (b'&', _, _) => "&",
        (b'|', b'|', b'=') => "||=",
        (b'|', b'|', _) => "||",
        (b'|', b'=', _) => "|=",
        (b'|', _, _) => "|",
        (b'^', b'=', _) => "^=",
        (b'^', _, _) => "^",
        (b'<', b'<', b'=') => "<<=",
        (b'<', b'<', _) => "<<",
        (b'<', b'=', _) => "<=",
        (b'<', _, _) => "<",
        (b'>', b'>', b'>') if at(3) == b'=' => ">>>=",
        (b'>', b'>', b'>') => ">>>",
        (b'>', b'>', b'=') => ">>=",
        (b'>', b'>', _) => ">>",
        (b'>', b'=', _) => ">=",
        (b'>', _, _) => ">",
        (b'?', b'?', b'=') => "??=",
        (b'?', b'?', _) => "??",
        (b'?', b'.', next) if !next.is_ascii_digit() => "?.",
        (b'?', _, _) => "?",
        (b'~', _, _) => "~",
        (b'@', _, _) => "@",
        _ => return None,
    };
    Some(text)
}

const TYPESCRIPT_DECLARATIONS: &[&str] = &[
    "interface",
    "enum",
    "namespace",
    "declare",
    "abstract",
    "type",
];

const TYPESCRIPT_MODIFIERS: &[&str] = &[
    "public",
    "private",
    "protected",
    "readonly",
    "abstract",
    "declare",
    "override",
];

fn is_word_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'$' | b'\\') || byte >= 0x80
}

fn is_word_part(byte: u8) -> bool {
    is_word_start(byte) || byte.is_ascii_digit()
}

fn is_binary_word(canonical: &str) -> bool {
    matches!(
        canonical,
        "===" | "!==" | ">" | "<" | ">=" | "<=" | "&&" | "||" | "instanceof" | "in"
    )
}

pub struct Reader<'a> {
    source: &'a str,
    bytes: &'a [u8],
    position: usize,
    dialect: Dialect,
    tokens: Vec<Token>,
    frames: Vec<Frame>,
    ends_expression: bool,
    starts_statement: bool,
    restricted: bool,
    newline: bool,
    arrow_is_async: bool,
    problems: Vec<Problem>,
}

pub fn read(source: &str, dialect: Dialect) -> (Vec<Token>, Vec<Problem>) {
    let mut reader = Reader {
        source,
        bytes: source.as_bytes(),
        position: 0,
        dialect,
        tokens: Vec::with_capacity(source.len() / 5),
        frames: vec![Frame::new(NO_TOKEN, Group::None, false)],
        ends_expression: false,
        starts_statement: true,
        restricted: false,
        newline: true,
        arrow_is_async: false,
        problems: Vec::new(),
    };
    reader.read_all();
    (reader.tokens, reader.problems)
}

impl<'a> Reader<'a> {
    fn read_all(&mut self) {
        if self.source.starts_with('\u{feff}') {
            self.position = '\u{feff}'.len_utf8();
        }
        if self.source[self.position..].starts_with("#!") {
            self.skip_line();
        }
        loop {
            if self.group() == Group::Element && !self.frame().in_tag {
                if !self.read_element_child() {
                    return;
                }
                continue;
            }
            let (position, newline, unterminated) = self.skip_trivia(self.position);
            if let Some(start) = unterminated {
                self.problem(
                    start,
                    start + 2,
                    "unterminated-comment",
                    "This comment is never closed.",
                );
                return;
            }
            self.newline = newline || self.tokens.is_empty();
            self.position = position;
            if position >= self.bytes.len() {
                break;
            }
            if self.newline {
                self.insert_statement_break();
            }
            if !self.read_token() {
                return;
            }
        }
        if let Some(frame) = self.frames.last().filter(|frame| frame.open != NO_TOKEN) {
            let (start, end) = (self.tokens[frame.open].start, self.tokens[frame.open].end);
            let opener = self.source[start..end].chars().last().unwrap_or('{');
            self.problem(
                start,
                end,
                "unclosed-bracket",
                format!("This '{opener}' is never closed."),
            );
        }
    }

    fn problem(
        &mut self,
        start: usize,
        end: usize,
        code: &'static str,
        message: impl Into<String>,
    ) {
        self.problems.push(Problem::new(start, end, code, message));
    }

    fn skip_line(&mut self) {
        while self.position < self.bytes.len() && self.bytes[self.position] != b'\n' {
            self.position += 1;
        }
    }

    fn skip_trivia(&self, mut position: usize) -> (usize, bool, Option<usize>) {
        let mut newline = false;
        while position < self.bytes.len() {
            match self.bytes[position] {
                b'\n' | b'\r' => {
                    newline = true;
                    position += 1;
                }
                b' ' | b'\t' | 0x0b | 0x0c => position += 1,
                b'/' if self.bytes.get(position + 1) == Some(&b'/') => {
                    while position < self.bytes.len() && self.bytes[position] != b'\n' {
                        position += 1;
                    }
                }
                b'/' if self.bytes.get(position + 1) == Some(&b'*') => {
                    match self.source[position + 2..].find("*/") {
                        Some(length) => {
                            let end = position + 2 + length + 2;
                            newline |= self.source[position..end].contains('\n');
                            position = end;
                        }
                        None => return (position, newline, Some(position)),
                    }
                }
                byte if byte >= 0x80 => {
                    let character = self.source[position..].chars().next().unwrap_or(' ');
                    if !character.is_whitespace() && character != '\u{feff}' {
                        break;
                    }
                    newline |= matches!(character, '\u{2028}' | '\u{2029}');
                    position += character.len_utf8();
                }
                _ => break,
            }
        }
        (position, newline, None)
    }

    fn upcoming_from(&self, from: usize) -> Upcoming {
        let (position, newline, _) = self.skip_trivia(from);
        Upcoming {
            byte: self.bytes.get(position).copied(),
            newline,
            position,
        }
    }

    fn word_end(&self, mut position: usize) -> usize {
        while position < self.bytes.len() {
            let byte = self.bytes[position];
            if byte < 0x80 {
                if byte == b'\\' && self.source[position..].starts_with("\\u{") {
                    position += self.source[position..]
                        .find('}')
                        .map_or(1, |length| length + 1);
                    continue;
                }
                if !is_word_part(byte) {
                    break;
                }
                position += 1;
            } else {
                let character = self.source[position..].chars().next().unwrap_or(' ');
                if !character.is_alphanumeric()
                    && !matches!(character, '\u{200c}' | '\u{200d}')
                    && !('\u{300}'..='\u{36f}').contains(&character)
                {
                    break;
                }
                position += character.len_utf8();
            }
        }
        position
    }

    fn word_at(&self, position: usize) -> &'a str {
        &self.source[position..self.word_end(position)]
    }

    fn frame(&mut self) -> &mut Frame {
        self.frames
            .last_mut()
            .expect("the root frame is never popped")
    }

    fn group(&self) -> Group {
        self.frames.last().map_or(Group::None, |frame| frame.group)
    }

    fn text(&self, token: &Token) -> &'a str {
        &self.source[token.start..token.end]
    }

    fn previous(&self, distance: usize) -> Option<&Token> {
        self.tokens
            .len()
            .checked_sub(distance)
            .and_then(|index| self.tokens.get(index))
    }

    fn previous_is(&self, distance: usize, text: &str) -> bool {
        self.previous(distance)
            .is_some_and(|token| token.kind != TokenKind::Text && self.text(token) == text)
    }

    fn previous_role(&self, distance: usize) -> Option<Role> {
        self.previous(distance).map(|token| token.role)
    }

    fn canonical(&self, word: &str) -> Option<&'static str> {
        self.dialect
            .vocabulary()
            .and_then(|vocabulary| vocabulary.syntax(word))
            .or_else(|| javascript_keyword(word))
            .filter(|canonical| !matches!(*canonical, "undefined" | "constructor"))
    }

    fn continues_expression(&self) -> bool {
        let rest = &self.source[self.position..];
        match self.bytes[self.position] {
            b'+' | b'-' => !(rest.starts_with("++") || rest.starts_with("--")),
            b'!' => rest.starts_with("!="),
            byte if b"([`.,;?:*/%<>=&|^)]}".contains(&byte) => true,
            byte if is_word_start(byte) => {
                let word = self.word_at(self.position);
                self.canonical(word).is_some_and(is_binary_word)
                    && self.is_operator_position(word, self.position + word.len())
            }
            _ => false,
        }
    }

    fn is_positional(&self, word: &str) -> bool {
        self.dialect
            .vocabulary()
            .is_some_and(|vocabulary| vocabulary.is_positional(word))
    }

    fn is_operator_position(&self, word: &str, end: usize) -> bool {
        let next = self.upcoming_from(end);
        if !(self.newline && self.is_positional(word)) {
            return next.starts_operand();
        }
        let is_literal = next.is_quote() || next.byte.is_some_and(|byte| byte.is_ascii_digit());
        is_literal || (next.is_word() && !self.precedes_operator(next))
    }

    fn precedes_operator(&self, next: Upcoming) -> bool {
        if !next.is_word() {
            return false;
        }
        let word = self.word_at(next.position);
        self.canonical(word).is_some_and(is_binary_word)
            && self
                .upcoming_from(next.position + word.len())
                .starts_operand()
    }

    fn precedes_body(&self, opening: usize) -> bool {
        self.after_parenthesis(opening).is_some_and(|next| {
            next.is(b'{') || (next.is_word() && !next.newline && !self.precedes_operator(next))
        })
    }

    fn after_parenthesis(&self, opening: usize) -> Option<Upcoming> {
        let mut position = opening;
        let mut depth = 0;
        while let Some(byte) = self.bytes.get(position).copied() {
            match byte {
                b'\\' => position += 1,
                b'(' => depth += 1,
                b')' => depth -= 1,
                b'\'' | b'"' | b'`' => {
                    position += 1;
                    while self.bytes.get(position).is_some_and(|other| *other != byte) {
                        position += if self.bytes[position] == b'\\' { 2 } else { 1 };
                    }
                }
                _ => {}
            }
            position += 1;
            if depth == 0 {
                return Some(self.upcoming_from(position));
            }
        }
        None
    }

    fn declares_function(&self, next: Upcoming) -> bool {
        if next.is_word() {
            return !next.newline && !self.precedes_operator(next);
        }
        let mut signature = next;
        if signature.is(b'*') {
            signature = self.upcoming_from(signature.position + 1);
            if signature.is_word() {
                let name = self.word_at(signature.position);
                signature = self.upcoming_from(signature.position + name.len());
            }
        }
        signature.is(b'(')
            && self
                .after_parenthesis(signature.position)
                .is_some_and(|after| after.is(b'{') || after.is(b':'))
    }

    fn follows_do_block(&self) -> bool {
        self.previous_is(1, "}")
            && self
                .previous(1)
                .and_then(|token| token.mate.checked_sub(1))
                .and_then(|index| self.tokens.get(index))
                .is_some_and(|token| token.role == Role::Keyword("do"))
    }

    fn starts_loop_header(&self, next: Upcoming) -> bool {
        if next.is_word() {
            return self.canonical(self.word_at(next.position)) == Some("await");
        }
        let first = self.upcoming_from(next.position + 1);
        next.is(b'(')
            && (first.is(b';')
                || (first.is_word()
                    && matches!(
                        self.canonical(self.word_at(first.position)),
                        Some("let" | "const" | "var")
                    )))
    }

    fn insert_statement_break(&mut self) {
        if !(self.ends_expression || self.restricted) {
            return;
        }
        if !self.restricted && self.continues_expression() {
            return;
        }
        let frame = self.frame();
        if frame.function.is_some() || frame.class.is_some() {
            return;
        }
        if frame.lists_statements() {
            frame.clause = Clause::None;
            frame.ternaries = 0;
            self.settle(false, true);
        } else if frame.group == Group::Class {
            frame.member = Member::Start;
            self.settle(false, false);
        }
    }

    fn settle(&mut self, ends_expression: bool, starts_statement: bool) {
        self.ends_expression = ends_expression;
        self.starts_statement = starts_statement;
        self.restricted = false;
    }

    fn push(&mut self, kind: TokenKind, role: Role, end: usize) -> usize {
        let index = self.tokens.len();
        let frame = self.frames.last().expect("the root frame is never popped");
        self.tokens.push(Token {
            kind,
            role,
            start: self.position,
            end,
            newline_before: self.newline,
            starts_statement: self.starts_statement && frame.lists_statements(),
            mate: NO_TOKEN,
            container: frame.open,
            group: Group::None,
        });
        self.position = end;
        index
    }

    fn read_token(&mut self) -> bool {
        let byte = self.bytes[self.position];
        if self.group() == Group::Element {
            return self.read_tag_part(byte);
        }
        match byte {
            b'<' if self.starts_element() => self.open_element(),
            b'\'' | b'"' => self.read_text(byte),
            b'`' => self.read_template(TokenKind::TemplateHead),
            b'}' if self.group() == Group::Template => {
                self.read_template(TokenKind::TemplateMiddle)
            }
            b'0'..=b'9' => self.read_number(),
            b'.' if self
                .bytes
                .get(self.position + 1)
                .is_some_and(u8::is_ascii_digit) =>
            {
                self.read_number()
            }
            b'#' => self.read_private(),
            b'/' if !self.ends_expression => self.read_regex(),
            _ if is_word_start(byte) => self.read_word(),
            _ => self.read_punctuator(),
        }
    }

    fn name_literal_member(&mut self) {
        let frame = self.frame();
        if frame.group == Group::Class && frame.member == Member::Start {
            frame.member = Member::Named;
        }
    }

    fn read_text(&mut self, quote: u8) -> bool {
        let start = self.position;
        let mut end = start + 1;
        loop {
            match self.bytes.get(end) {
                Some(b'\\') => {
                    end += if self.bytes.get(end + 1) == Some(&b'\r') {
                        3
                    } else {
                        2
                    }
                }
                Some(b'\n' | b'\r') | None => {
                    let end = end.min(self.bytes.len());
                    self.problem(
                        start,
                        end,
                        "unterminated-string",
                        "This string is never closed.",
                    );
                    return false;
                }
                Some(byte) if *byte == quote => break,
                Some(_) => end += 1,
            }
        }
        let clause = self.frame().clause;
        let after_from = clause != Clause::None && self.previous_is(1, "from");
        let after_import = self.previous_role(1) == Some(Role::Keyword("import"));
        let is_loader_argument = self.previous_is(1, "(")
            && self.previous(2).is_some_and(|token| {
                token.role == Role::Keyword("import")
                    || (token.role == Role::Reference
                        && (self.text(token) == "require"
                            || (self.dialect == Dialect::Legacy && self.text(token) == "need")))
            });
        let role = if after_from || after_import || is_loader_argument {
            Role::Specifier
        } else {
            Role::Plain
        };
        if after_from || after_import {
            self.frame().clause = Clause::None;
        }
        self.push(TokenKind::Text, role, end + 1);
        self.name_literal_member();
        self.settle(true, false);
        true
    }

    fn read_template(&mut self, opening: TokenKind) -> bool {
        let start = self.position;
        let mut end = start + 1;
        let is_head = opening == TokenKind::TemplateHead;
        loop {
            match self.bytes.get(end) {
                Some(b'\\') => end += 2,
                Some(b'`') => {
                    end += 1;
                    break;
                }
                Some(b'$') if self.bytes.get(end + 1) == Some(&b'{') => {
                    end += 2;
                    let previous = (!is_head).then(|| self.frames.pop()).flatten();
                    let index = self.push(opening, Role::Plain, end);
                    if let Some(frame) = previous {
                        self.tokens[frame.open].mate = index;
                    }
                    self.tokens[index].group = Group::Template;
                    self.frames.push(Frame::new(index, Group::Template, true));
                    self.settle(false, false);
                    return true;
                }
                Some(_) => end += 1,
                None => {
                    self.problem(
                        start,
                        start + 1,
                        "unterminated-template",
                        "This template literal is never closed.",
                    );
                    return false;
                }
            }
        }
        if is_head {
            self.push(TokenKind::Text, Role::Plain, end);
        } else {
            let frame = self.frames.pop().expect("a template frame is open");
            let index = self.push(TokenKind::TemplateTail, Role::Plain, end);
            self.tokens[frame.open].mate = index;
        }
        self.settle(true, false);
        true
    }

    fn starts_element(&self) -> bool {
        let next = self.bytes.get(self.position + 1).copied();
        !self.ends_expression && next.is_some_and(|byte| byte == b'>' || is_word_start(byte))
    }

    fn tag_name_end(&self, start: usize) -> usize {
        let is_name = |byte: &u8| is_word_part(*byte) || b"-.:".contains(byte);
        let length = self.bytes[start..]
            .iter()
            .take_while(|byte| is_name(byte))
            .count();
        start + length
    }

    fn open_element(&mut self) -> bool {
        let end = self.tag_name_end(self.position + 1);
        let index = self.push(TokenKind::Text, Role::Plain, end);
        self.tokens[index].group = Group::Element;
        self.frames.push(Frame::new(index, Group::Element, true));
        self.settle(false, false);
        true
    }

    fn close_element(&mut self, end: usize) {
        let frame = self.frames.pop().expect("an element frame is open");
        let index = self.push(TokenKind::Text, Role::Plain, end);
        self.tokens[index].mate = frame.open;
        self.tokens[frame.open].mate = index;
        self.settle(true, false);
    }

    fn open_embedded(&mut self) {
        let index = self.push(TokenKind::Punctuator, Role::Plain, self.position + 1);
        self.tokens[index].group = Group::Embedded;
        self.frames.push(Frame::new(index, Group::Embedded, true));
        self.settle(false, false);
    }

    fn read_tag_part(&mut self, byte: u8) -> bool {
        let start = self.position;
        match byte {
            b'{' => self.open_embedded(),
            b'>' => {
                self.push(TokenKind::Punctuator, Role::Plain, start + 1);
                self.frame().in_tag = false;
            }
            b'/' if self.bytes.get(start + 1) == Some(&b'>') => self.close_element(start + 2),
            b'=' => {
                self.push(TokenKind::Punctuator, Role::Plain, start + 1);
            }
            b'"' | b'\'' => match self.source[start + 1..].find(char::from(byte)) {
                Some(length) => {
                    self.push(TokenKind::Text, Role::Plain, start + length + 2);
                }
                None => {
                    self.problem(
                        start,
                        start + 1,
                        "unterminated-string",
                        "This string is never closed.",
                    );
                    return false;
                }
            },
            _ => {
                let end = self.tag_name_end(start);
                if end == start {
                    let character = self.source[start..].chars().next().unwrap_or(' ');
                    self.problem(
                        start,
                        start + character.len_utf8(),
                        "unexpected-character",
                        format!("Unexpected character '{character}' in a tag."),
                    );
                    return false;
                }
                self.push(TokenKind::Text, Role::Plain, end);
            }
        }
        true
    }

    fn read_element_child(&mut self) -> bool {
        let start = self.position;
        self.newline = false;
        let rest = &self.source[start..];
        if rest.starts_with("</") {
            let Some(length) = rest.find('>') else {
                self.problem(
                    start,
                    start + 2,
                    "unclosed-bracket",
                    "This closing tag is incomplete.",
                );
                return false;
            };
            self.close_element(start + length + 1);
        } else if rest.starts_with('{') {
            self.open_embedded();
        } else if rest.starts_with('<') {
            return self.open_element();
        } else if rest.is_empty() {
            let open = self.frame().open;
            let (start, end) = (self.tokens[open].start, self.tokens[open].end);
            let name = &self.source[start..end];
            self.problem(
                start,
                end,
                "unclosed-element",
                format!("'{name}>' is never closed."),
            );
            return false;
        } else {
            let length = rest.find(['<', '{']).unwrap_or(rest.len());
            self.push(TokenKind::Text, Role::Plain, start + length);
        }
        true
    }

    fn read_number(&mut self) -> bool {
        let start = self.position;
        let mut end = start;
        while let Some(byte) = self.bytes.get(end) {
            let is_exponent_sign = matches!(byte, b'+' | b'-')
                && matches!(self.bytes[end - 1], b'e' | b'E')
                && !self.source[start..].starts_with("0x")
                && !self.source[start..].starts_with("0X");
            if !(byte.is_ascii_alphanumeric()
                || matches!(byte, b'_' | b'.')
                || (end > start && is_exponent_sign))
            {
                break;
            }
            end += 1;
        }
        self.push(TokenKind::Number, Role::Plain, end);
        self.name_literal_member();
        self.settle(true, false);
        true
    }

    fn read_private(&mut self) -> bool {
        let end = self.word_end(self.position + 1);
        if end == self.position + 1 {
            self.problem(
                self.position,
                end,
                "unexpected-character",
                "Unexpected character '#'.",
            );
            return false;
        }
        self.push(TokenKind::Private, Role::Plain, end);
        self.name_literal_member();
        self.settle(true, false);
        true
    }

    fn read_regex(&mut self) -> bool {
        let start = self.position;
        let mut end = start + 1;
        let mut in_class = false;
        loop {
            match self.bytes.get(end) {
                Some(b'\n' | b'\r') | None => {
                    self.problem(
                        start,
                        start + 1,
                        "unterminated-regex",
                        "This regular expression is never closed.",
                    );
                    return false;
                }
                Some(b'\\') => end += 2,
                Some(b'[') => {
                    in_class = true;
                    end += 1;
                }
                Some(b']') => {
                    in_class = false;
                    end += 1;
                }
                Some(b'/') if !in_class => break,
                Some(_) => end += 1,
            }
        }
        end = self.word_end(end + 1);
        self.push(TokenKind::Regex, Role::Plain, end);
        self.settle(true, false);
        true
    }

    fn read_punctuator(&mut self) -> bool {
        let Some(text) = punctuator_at(&self.bytes[self.position..]) else {
            let character = self.source[self.position..].chars().next().unwrap_or(' ');
            self.problem(
                self.position,
                self.position + character.len_utf8(),
                "unexpected-character",
                format!("Unexpected character '{character}'."),
            );
            return false;
        };
        match text {
            "(" | "[" | "{" => {
                self.open_bracket(text);
                return true;
            }
            ")" | "]" | "}" => return self.close_bracket(text),
            "@" => self.problem(
                self.position,
                self.position + 1,
                "unsupported-decorator",
                "Decorators are not supported in NullScript.",
            ),
            _ => {}
        }
        let ends_expression = self.ends_expression;
        let newline = self.newline;
        let index = self.push(
            TokenKind::Punctuator,
            Role::Plain,
            self.position + text.len(),
        );
        match text {
            ";" => {
                let frame = self.frame();
                frame.saw_semicolon = true;
                frame.clause = Clause::None;
                frame.ternaries = 0;
                frame.member = Member::Start;
                let starts_statement = frame.lists_statements();
                self.settle(false, starts_statement);
            }
            "," => {
                let frame = self.frame();
                frame.at_key = frame.group == Group::Object;
                frame.member_async = false;
                frame.member_generator = false;
                self.settle(false, false);
            }
            ":" => {
                let frame = self.frame();
                let is_ternary = frame.ternaries > 0;
                frame.ternaries = frame.ternaries.saturating_sub(1);
                frame.at_key = false;
                let starts_statement = !is_ternary && frame.lists_statements();
                self.settle(false, starts_statement);
            }
            "?" => {
                self.frame().ternaries += 1;
                self.settle(false, false);
            }
            "=" => {
                let frame = self.frame();
                frame.at_key = false;
                if frame.group == Group::Class {
                    frame.member = Member::Value;
                }
                self.settle(false, false);
            }
            "..." => {
                self.frame().at_key = false;
                self.settle(false, false);
            }
            "*" => {
                let frame = self.frame();
                if let Some(function) = frame
                    .function
                    .as_mut()
                    .filter(|function| !function.has_parameters)
                {
                    function.generator = true;
                } else if frame.at_key
                    || (frame.group == Group::Class && frame.member == Member::Start)
                {
                    frame.member_generator = true;
                }
                self.settle(false, false);
            }
            "=>" => {
                self.mark_async_arrow(index);
                self.settle(false, false);
            }
            "++" | "--" => self.settle(ends_expression && !newline, false),
            "<" => {
                let frame = self.frame();
                let is_generic = frame
                    .function
                    .is_some_and(|function| !function.has_parameters)
                    || (frame.group == Group::Class && frame.member == Member::Named);
                if is_generic {
                    let start = self.tokens[index].start;
                    self.problem(
                        start,
                        start + 1,
                        "typescript-syntax",
                        "Generic type parameters are TypeScript syntax and are not supported.",
                    );
                }
                self.settle(false, false);
            }
            "!" if ends_expression => {
                let start = self.tokens[index].start;
                self.problem(
                    start,
                    start + 1,
                    "typescript-syntax",
                    "The non-null assertion '!' is TypeScript syntax and is not supported.",
                );
                self.settle(true, false);
            }
            _ => self.settle(false, false),
        }
        true
    }

    fn mark_async_arrow(&mut self, arrow: usize) {
        self.arrow_is_async = false;
        let Some(last) = arrow.checked_sub(1) else {
            return;
        };
        let first = if self.previous_is(2, ")") {
            self.tokens[last].mate
        } else {
            last
        };
        if first == NO_TOKEN || first == 0 {
            return;
        }
        let candidate = first - 1;
        let word = self.text(&self.tokens[candidate]);
        let is_async_word = self.canonical(word) == Some("async");
        if is_async_word
            && self.tokens[candidate].role == Role::Reference
            && !self.tokens[first].newline_before
        {
            self.tokens[candidate].role = Role::Keyword("async");
            self.arrow_is_async = true;
        }
    }

    fn open_bracket(&mut self, text: &str) {
        let (group, is_expression) = match text {
            "(" => (self.parenthesis_group(), true),
            "[" => (Group::Bracket, true),
            _ => self.brace_group(),
        };
        let index = self.push(TokenKind::Punctuator, Role::Plain, self.position + 1);
        self.tokens[index].group = group;
        let frame = Frame::new(index, group, is_expression);
        let starts_statement = frame.lists_statements();
        self.frames.push(frame);
        self.settle(false, starts_statement);
    }

    fn parenthesis_group(&mut self) -> Group {
        let previous = self.previous_role(1);
        let before_previous = self.previous_role(2);
        let previous_is_operand = self.ends_expression;
        let frame = self.frame();
        match previous {
            Some(Role::Keyword("if" | "while" | "switch" | "with")) => return Group::Condition,
            Some(Role::Keyword("for")) => return Group::ForHeader,
            Some(Role::Keyword("await")) if before_previous == Some(Role::Keyword("for")) => {
                return Group::ForHeader
            }
            Some(Role::Keyword("catch")) => return Group::CatchParameter,
            _ => {}
        }
        if let Some(function) = frame
            .function
            .as_mut()
            .filter(|function| !function.has_parameters)
        {
            function.has_parameters = true;
            return Group::Parameters;
        }
        let names_method = (frame.group == Group::Class && frame.member == Member::Named)
            || (frame.group == Group::Object && frame.at_key && previous_is_operand);
        if names_method {
            Group::Parameters
        } else {
            Group::Parenthesis
        }
    }

    fn brace_group(&mut self) -> (Group, bool) {
        let after_arrow = self.previous_is(1, "=>");
        let after_parenthesis = self.previous_is(1, ")");
        let after_static = self.previous_role(1) == Some(Role::Keyword("static"));
        let arrow_is_async = self.arrow_is_async;
        let starts_statement = self.starts_statement;
        let after_switch = after_parenthesis
            && self
                .previous(1)
                .and_then(|token| token.mate.checked_sub(1))
                .and_then(|index| self.tokens.get(index))
                .is_some_and(|token| token.role == Role::Keyword("switch"));
        let frame = self.frame();
        if let Some(class) = frame.class.take() {
            return (Group::Class, class.is_expression);
        }
        if after_arrow {
            let group = Group::Function {
                is_async: arrow_is_async,
                generator: false,
                member: false,
            };
            return (group, true);
        }
        if after_parenthesis {
            if let Some(function) = frame.function.take() {
                let group = Group::Function {
                    is_async: function.is_async,
                    generator: function.generator,
                    member: false,
                };
                return (group, function.is_expression);
            }
            let ends_method = (frame.group == Group::Class && frame.member == Member::Named)
                || (frame.group == Group::Object && frame.at_key);
            if ends_method {
                let group = Group::Function {
                    is_async: std::mem::take(&mut frame.member_async),
                    generator: std::mem::take(&mut frame.member_generator),
                    member: true,
                };
                return (group, true);
            }
        }
        if frame.group == Group::Class {
            return if after_static {
                (Group::Block, false)
            } else {
                (Group::Object, true)
            };
        }
        if frame.clause != Clause::None {
            return (Group::Modules, true);
        }
        if after_switch {
            (Group::Switch, false)
        } else if starts_statement {
            (Group::Block, false)
        } else {
            (Group::Object, true)
        }
    }

    fn close_bracket(&mut self, text: &str) -> bool {
        let Some(frame) = self
            .frames
            .last()
            .filter(|frame| frame.open != NO_TOKEN)
            .cloned()
        else {
            self.problem(
                self.position,
                self.position + 1,
                "unexpected-bracket",
                format!("Unexpected '{text}'."),
            );
            return false;
        };
        let opener = self.text(&self.tokens[frame.open]);
        let expected = match opener {
            "(" => ")",
            "[" => "]",
            "{" => "}",
            _ => "}",
        };
        if expected != text {
            self.problem(
                self.position,
                self.position + 1,
                "mismatched-bracket",
                format!("Expected '{expected}' to close '{opener}' but found '{text}'."),
            );
            return false;
        }
        self.frames.pop();
        let index = self.push(TokenKind::Punctuator, Role::Plain, self.position + 1);
        self.tokens[index].mate = frame.open;
        self.tokens[frame.open].mate = index;
        self.after_group(&frame);
        true
    }

    fn after_group(&mut self, closed: &Frame) {
        let parent = self.frame();
        let in_class = parent.group == Group::Class;
        match closed.group {
            Group::Condition | Group::ForHeader | Group::CatchParameter => self.settle(false, true),
            Group::Parameters | Group::Embedded => self.settle(false, false),
            Group::Block | Group::Switch if in_class => {
                parent.member = Member::Start;
                self.settle(false, false);
            }
            Group::Block | Group::Switch => self.settle(false, true),
            Group::Function { member: true, .. } if in_class => {
                parent.member = Member::Start;
                self.settle(false, false);
            }
            Group::Function { member: true, .. } => {
                parent.at_key = false;
                self.settle(true, false);
            }
            Group::Function { .. } | Group::Class => {
                let is_expression = closed.is_expression;
                self.settle(is_expression, !is_expression);
            }
            Group::Bracket => {
                if in_class && parent.member == Member::Start {
                    parent.member = Member::Named;
                }
                self.settle(true, false);
            }
            _ => self.settle(true, false),
        }
    }

    fn accept(
        &mut self,
        end: usize,
        role: Role,
        ends_expression: bool,
        starts_statement: bool,
    ) -> bool {
        self.push(TokenKind::Word, role, end);
        self.settle(ends_expression, starts_statement);
        true
    }

    fn read_word(&mut self) -> bool {
        let end = self.word_end(self.position);
        if end == self.position {
            let character = self.source[end..].chars().next().unwrap_or(' ');
            self.problem(
                end,
                end + character.len_utf8(),
                "unexpected-character",
                format!("Unexpected character '{character}'."),
            );
            return false;
        }
        let word = &self.source[self.position..end];
        let next = self.upcoming_from(end);
        if self.previous_is(1, ".") || self.previous_is(1, "?.") {
            let role = self.property_role(word, next);
            return self.accept(end, role, true, false);
        }
        match self.group() {
            Group::Modules => return self.accept(end, Role::ModuleName, true, false),
            Group::Object if self.frame().at_key => return self.read_object_key(word, end, next),
            Group::Class if self.frame().member == Member::Start => {
                return self.read_class_member(word, end, next)
            }
            _ => {}
        }
        match self.frame().clause {
            Clause::Import => return self.read_import_word(word, end, next),
            Clause::Export => return self.accept(end, Role::ModuleName, true, false),
            Clause::None => {}
        }
        if matches!(
            self.previous_role(1),
            Some(Role::Keyword("break" | "continue"))
        ) && !self.newline
        {
            return self.accept(end, Role::Property, true, false);
        }
        if let Some(done) = self.read_pending_name(word, end, next) {
            return done;
        }
        let names_variable = matches!(
            self.previous_role(1),
            Some(Role::Keyword("let" | "const" | "var"))
        );
        if let Some(canonical) = self.canonical(word).filter(|_| !names_variable) {
            if let Some(done) = self.read_keyword(word, canonical, end, next) {
                return done;
            }
        }
        self.read_identifier(word, end, next)
    }

    fn property_role(&self, word: &str, next: Upcoming) -> Role {
        if self.dialect == Dialect::Legacy {
            if word == "forever" && next.is(b'.') && self.previous_is(1, ".") {
                return Role::StaticAccess;
            }
            if word == "__init__" && next.is(b'(') && self.previous_is(2, "parent") {
                return Role::ConstructorCall;
            }
        }
        let is_console_word =
            self.dialect == Dialect::Legacy && Vocabulary::legacy().console(word).is_some();
        let follows_console = self.previous(2).is_some_and(|token| {
            token.role == Role::Reference && matches!(self.text(token), "speak" | "console")
        });
        if is_console_word && follows_console {
            Role::ConsoleMember
        } else {
            Role::Property
        }
    }

    fn read_object_key(&mut self, word: &str, end: usize, next: Upcoming) -> bool {
        if next.is_one_of(b",}=") {
            return self.accept(end, Role::Shorthand, true, false);
        }
        if next.is_one_of(b":(") {
            return self.accept(end, Role::MemberName, true, false);
        }
        match self.canonical(word) {
            Some("function") if self.dialect != Dialect::JavaScript => {
                self.accept(end, Role::FunctionInMember, false, false)
            }
            Some(modifier @ ("async" | "get" | "set")) => {
                self.frame().member_async |= modifier == "async";
                self.accept(end, Role::Modifier(modifier), false, false)
            }
            _ => self.accept(end, Role::MemberName, true, false),
        }
    }

    fn read_class_member(&mut self, word: &str, end: usize, next: Upcoming) -> bool {
        let canonical = self.canonical(word);
        if canonical == Some("static") && next.is(b'{') {
            return self.accept(end, Role::Keyword("static"), false, false);
        }
        let precedes_name = next.is_word() || next.is_quote() || next.is_one_of(b"[#*0123456789");
        if precedes_name && !(next.newline && self.is_positional(word)) {
            match canonical {
                Some("function") => return self.accept(end, Role::FunctionInMember, false, false),
                Some("const" | "let" | "var") => {
                    return self.accept(end, Role::VariableInMember, false, false)
                }
                Some(modifier @ ("static" | "async" | "get" | "set")) => {
                    self.frame().member_async |= modifier == "async";
                    return self.accept(end, Role::Modifier(modifier), false, false);
                }
                _ => {}
            }
            if TYPESCRIPT_MODIFIERS.contains(&word) && !next.newline {
                self.problem(
                    self.position,
                    end,
                    "typescript-syntax",
                    format!("The '{word}' modifier is TypeScript syntax and is not supported."),
                );
                return self.accept(end, Role::VariableInMember, false, false);
            }
        }
        if next.is(b':') {
            self.type_annotation_problem(next.position);
        }
        self.frame().member = Member::Named;
        self.accept(end, Role::MemberName, true, false)
    }

    fn type_annotation_problem(&mut self, position: usize) {
        self.problem(
            position,
            position + 1,
            "typescript-syntax",
            "Type annotations are TypeScript syntax and are not supported.",
        );
    }

    fn read_import_word(&mut self, word: &str, end: usize, next: Upcoming) -> bool {
        let precedes_as = next.is_word() && self.word_at(next.position) == "as";
        if word == "default" && precedes_as {
            return self.accept(end, Role::DefaultImport, true, false);
        }
        if word == "as" {
            let role = if self.previous_role(1) == Some(Role::DefaultImport) {
                Role::DefaultImport
            } else {
                Role::Plain
            };
            return self.accept(end, role, true, false);
        }
        if word == "from" && next.is_quote() {
            return self.accept(end, Role::Plain, true, false);
        }
        if word == "type"
            && (next.is(b'{') || (next.is_word() && self.word_at(next.position) != "from"))
        {
            self.problem(
                self.position,
                end,
                "typescript-syntax",
                "Type-only imports are TypeScript syntax and are not supported.",
            );
        }
        self.accept(end, Role::Declaration, true, false)
    }

    fn read_pending_name(&mut self, word: &str, end: usize, next: Upcoming) -> Option<bool> {
        let canonical = self.canonical(word);
        let follows_function = self.previous_role(1) == Some(Role::Keyword("function"));
        let is_nullscript = self.dialect != Dialect::JavaScript;
        let position = self.position;
        if let Some(class) = self.frame().class.as_mut() {
            if !class.named && canonical != Some("extends") && word != "implements" {
                class.named = true;
                return Some(self.accept(end, Role::Declaration, true, false));
            }
            class.named = true;
            if word == "implements" {
                self.problem(
                    position,
                    end,
                    "typescript-syntax",
                    "The 'implements' clause is TypeScript syntax and is not supported.",
                );
                return Some(self.accept(end, Role::Plain, false, false));
            }
            return None;
        }
        let pending = self
            .frame()
            .function
            .is_some_and(|function| !function.has_parameters);
        if !pending {
            return None;
        }
        let is_modifier = next.is_word() || next.is(b'*') || (next.is(b'(') && word != "async");
        if follows_function && is_nullscript && is_modifier && canonical == Some("async") {
            if let Some(function) = self.frame().function.as_mut() {
                function.is_async = true;
            }
            return Some(self.accept(end, Role::AsyncAfterFunction, false, false));
        }
        if is_nullscript && next.is_word() && canonical == Some("static") {
            self.problem(
                position,
                end,
                "misplaced-static",
                format!("'{word}' is only allowed on the members of a class."),
            );
            return Some(self.accept(end, Role::Plain, false, false));
        }
        Some(self.accept(end, Role::Declaration, true, false))
    }

    fn begin_function(&mut self, is_async: bool) {
        let is_expression =
            !self.starts_statement && self.previous_role(1) != Some(Role::Keyword("default"));
        self.frame().function = Some(PendingFunction {
            is_expression,
            is_async,
            generator: false,
            has_parameters: false,
        });
    }

    fn inside_generator(&self) -> bool {
        self.frames
            .iter()
            .rev()
            .find_map(|frame| match frame.group {
                Group::Function { generator, .. } => Some(generator),
                _ => None,
            })
            .unwrap_or(false)
    }

    fn read_keyword(
        &mut self,
        word: &str,
        canonical: &'static str,
        end: usize,
        next: Upcoming,
    ) -> Option<bool> {
        let keyword = Role::Keyword(canonical);
        let is_translated = word != canonical;
        let starts_statement = self.starts_statement && self.frame().lists_statements();
        let after_operand = self.ends_expression;
        if is_binary_word(canonical) {
            let is_operator = after_operand && self.is_operator_position(word, end);
            return is_operator.then(|| self.accept(end, keyword, false, false));
        }
        let is_optional = self.is_positional(word);
        let accepted = match canonical {
            "typeof" if is_optional => {
                !after_operand
                    && (next.is_word() || next.is_quote() || next.is(b'('))
                    && !self.precedes_operator(next)
            }
            "for" if is_optional => starts_statement && self.starts_loop_header(next),
            "while" if is_optional => {
                starts_statement
                    && next.is(b'(')
                    && (self.follows_do_block() || self.precedes_body(next.position))
            }
            "with" if is_optional => {
                starts_statement && next.is(b'(') && self.precedes_body(next.position)
            }
            "typeof" | "void" | "!" => !after_operand && next.starts_operand(),
            "new" => !after_operand && (next.starts_operand() || next.is(b'.')),
            "await" => !after_operand && next.starts_operand(),
            "delete" if self.dialect == Dialect::NullScript => {
                !after_operand && next.starts_operand()
            }
            "delete" => {
                !is_translated
                    || (!after_operand && next.is_word() && !self.precedes_operator(next))
            }
            "if" | "while" | "switch" => next.is(b'('),
            "with" => starts_statement && next.is(b'('),
            "for" => next.is(b'(') || next.is_word(),
            "case" | "return" | "throw" | "do" | "else" | "null" => true,
            "let" | "const" | "var" => next.is_word() || next.is_one_of(b"[{"),
            "true" | "false" => !after_operand,
            "try" | "finally" => !is_translated || (starts_statement && next.is(b'{')),
            "catch" => {
                !is_translated
                    || (starts_statement && self.previous_is(1, "}") && next.is_one_of(b"({"))
            }
            "break" | "continue" => {
                !is_translated || (starts_statement && (next.ends_statement() || next.is_word()))
            }
            "debugger" => !is_translated || (starts_statement && next.ends_statement()),
            "default" => {
                self.previous_role(1) == Some(Role::Keyword("export"))
                    || (self.group() == Group::Switch && starts_statement && next.is(b':'))
            }
            "yield" => self.inside_generator(),
            "of" => {
                let frame = self.frame();
                frame.group == Group::ForHeader
                    && !frame.saw_semicolon
                    && after_operand
                    && next.starts_operand()
            }
            "this" | "super" => !is_translated || self.dialect == Dialect::NullScript,
            "extends" => self.frame().class.is_some(),
            "import" => {
                next.is_one_of(b"(.")
                    || (starts_statement
                        && (next.is_word() || next.is_quote() || next.is_one_of(b"{*")))
            }
            "export" => starts_statement && (next.is_word() || next.is_one_of(b"{*")),
            "class" => next.is_word() || next.is(b'{'),
            "function" if is_optional => self.declares_function(next),
            "function" => next.is_word() || next.is_one_of(b"(*"),
            "async" => return self.read_async(word, end, next, starts_statement),
            _ => false,
        };
        if !accepted {
            return None;
        }
        match canonical {
            "null" | "true" | "false" | "this" | "super" => {
                return Some(self.accept(end, keyword, true, false))
            }
            "do" | "else" | "try" | "finally" | "catch" => {
                return Some(self.accept(end, keyword, false, true))
            }
            "class" => {
                let is_expression = !self.starts_statement
                    && self.previous_role(1) != Some(Role::Keyword("default"));
                self.frame().class = Some(PendingClass {
                    is_expression,
                    named: false,
                });
            }
            "function" => {
                let is_async = self.previous_role(1) == Some(Role::Keyword("async"));
                self.begin_function(is_async);
            }
            "import" if next.is_one_of(b"(.") => {
                return Some(self.accept(end, keyword, true, false))
            }
            "import" => self.frame().clause = Clause::Import,
            "export" if next.is_one_of(b"{*") => self.frame().clause = Clause::Export,
            "export" => return Some(self.accept(end, keyword, false, true)),
            _ => {}
        }
        self.accept(end, keyword, false, false);
        self.restricted = matches!(
            canonical,
            "return" | "break" | "continue" | "yield" | "throw" | "debugger"
        );
        Some(true)
    }

    fn read_async(
        &mut self,
        word: &str,
        end: usize,
        next: Upcoming,
        starts_statement: bool,
    ) -> Option<bool> {
        if !next.is_word() || next.newline {
            return None;
        }
        let following = self.word_at(next.position);
        if self.canonical(following) == Some("function") {
            let starts = self.starts_statement;
            return Some(self.accept(end, Role::Keyword("async"), false, starts));
        }
        let declares = self.dialect == Dialect::Legacy
            && word == "later"
            && starts_statement
            && self.canonical(following).is_none()
            && self.upcoming_from(next.position + following.len()).is(b'(');
        if !declares {
            return None;
        }
        self.begin_function(true);
        Some(self.accept(end, Role::AsyncDeclaration, false, false))
    }

    fn read_identifier(&mut self, word: &str, end: usize, next: Upcoming) -> bool {
        let starts_statement = self.starts_statement && self.frame().lists_statements();
        if starts_statement && next.is(b':') {
            return self.accept(end, Role::Property, true, false);
        }
        let declares_type = starts_statement
            && TYPESCRIPT_DECLARATIONS.contains(&word)
            && next.is_word()
            && !next.newline
            && !self
                .canonical(self.word_at(next.position))
                .is_some_and(is_binary_word);
        if declares_type {
            self.problem(
                self.position,
                end,
                "typescript-syntax",
                format!("The '{word}' declaration is TypeScript syntax and is not supported."),
            );
        }
        let asserts_type = matches!(word, "as" | "satisfies")
            && self.ends_expression
            && !self.newline
            && next.starts_operand();
        if asserts_type {
            self.problem(
                self.position,
                end,
                "typescript-syntax",
                format!("The '{word}' type operator is TypeScript syntax and is not supported."),
            );
        }
        let role = if matches!(
            self.previous_role(1),
            Some(Role::Keyword("let" | "const" | "var"))
        ) {
            Role::Declaration
        } else {
            Role::Reference
        };
        self.accept(end, role, true, false)
    }
}
