#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Word,
    Private,
    Number,
    Text,
    Regex,
    Punctuator,
    TemplateHead,
    TemplateMiddle,
    TemplateTail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Plain,
    Keyword(&'static str),
    Modifier(&'static str),
    AsyncAfterFunction,
    AsyncDeclaration,
    FunctionInMember,
    VariableInMember,
    StaticAccess,
    ConstructorCall,
    DefaultImport,
    Reference,
    Declaration,
    Shorthand,
    Property,
    ConsoleMember,
    MemberName,
    ModuleName,
    Specifier,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub role: Role,
    pub start: usize,
    pub end: usize,
    pub newline_before: bool,
    pub starts_statement: bool,
    pub mate: usize,
    pub container: usize,
    pub group: Group,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    None,
    Condition,
    ForHeader,
    CatchParameter,
    Parameters,
    Parenthesis,
    Bracket,
    Block,
    Switch,
    Object,
    Modules,
    Class,
    Function {
        is_async: bool,
        generator: bool,
        member: bool,
    },
    Template,
    Element,
    Embedded,
}

impl Group {
    pub fn is_scope(self) -> bool {
        matches!(
            self,
            Group::Block | Group::Switch | Group::Class | Group::Function { .. }
        )
    }
}

pub const NO_TOKEN: usize = usize::MAX;
