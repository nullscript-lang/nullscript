use super::Finding;
use crate::compiler::Severity;
use crate::language::keywords::Vocabulary;
use oxc_diagnostics::OxcDiagnostic;

struct Rule {
    pattern: &'static str,
    message: &'static str,
    help: &'static str,
}

const fn rule(pattern: &'static str, message: &'static str, help: &'static str) -> Rule {
    Rule {
        pattern,
        message,
        help,
    }
}

const RULES: &[Rule] = &[
    rule(
        "Missing initializer in const",
        "A 'constant' needs a value right away.",
        "Add one, as in 'constant name = value;', or use 'let' if the value comes later.",
    ),
    rule(
        "Missing initializer in destructuring",
        "There is nothing to take these names from.",
        "Add '= value' after the closing bracket.",
    ),
    rule(
        "Expected a semicolon",
        "These look like two statements on one line.",
        "Put a semicolon or a line break between them, or check for a missing operator or comma.",
    ),
    rule(
        "Missing catch or finally",
        "'trythis' is alone.",
        "Add 'catchit (error) { ... }' or 'finallydo { ... }' after its block.",
    ),
    rule(
        "Cannot assign to this expression",
        "You cannot assign to this.",
        "The left side of '=' must be a variable or a property. To compare, use 'equals'.",
    ),
    rule(
        "Invalid left-hand side",
        "You cannot assign to this.",
        "The left side of '=' must be a variable or a property. To compare, use 'equals'.",
    ),
    rule(
        "Unexpected end of file",
        "The file ends too early.",
        "Something is still open. Check for a missing bracket, value, or quote.",
    ),
    rule(
        "Expected function name",
        "This function needs a name.",
        "Write 'func name() { ... }', or store it with 'constant name = func() { ... };'.",
    ),
    rule(
        "Function name is required",
        "This function needs a name.",
        "Write 'func name() { ... }', or store it with 'constant name = func() { ... };'.",
    ),
    rule(
        "Empty parenthesized",
        "These parentheses are empty.",
        "Put a value inside, or remove them. For a function, add '=>' after them.",
    ),
    rule(
        "A rest parameter must be last",
        "'...' must be the last parameter.",
        "Move it to the end. It collects everything that is left.",
    ),
    rule(
        "A rest element must be last",
        "'...' must come last.",
        "Move it to the end. It collects everything that is left.",
    ),
    rule(
        "Spread must be last",
        "'...' must come last.",
        "Move it to the end.",
    ),
    rule(
        "A 'return' statement can only be used",
        "'return' only works inside a function.",
        "To stop the program, use 'process.exit()'. To leave a loop, use 'breakout'.",
    ),
    rule(
        "Illegal break",
        "'breakout' is not inside a loop or a 'switchon'.",
        "Remove it. To leave a function, use 'return'.",
    ),
    rule(
        "Illegal continue",
        "'continueon' is not inside a loop.",
        "Remove it. To leave a function, use 'return'.",
    ),
    rule(
        "Jump target cannot cross function",
        "'breakout' and 'continueon' cannot leave a function.",
        "Use 'return' here, or a normal loop instead of a function.",
    ),
    rule(
        "A 'yield' expression",
        "'yielding' only works inside a generator.",
        "Write 'func*' instead of 'func'.",
    ),
    rule(
        "`await` is only allowed",
        "'awaiting' only works inside an 'asyncly' function.",
        "Put 'asyncly' before the function that contains it.",
    ),
    rule(
        "`for await`",
        "'foreach awaiting' only works inside an 'asyncly' function.",
        "Put 'asyncly' before the function that contains it.",
    ),
    rule(
        "Lexical declaration cannot",
        "A declaration cannot stand alone here.",
        "Put it in a block: '{ ... }'.",
    ),
    rule(
        "Declaration cannot appear",
        "A declaration cannot stand alone here.",
        "Put it in a block: '{ ... }'.",
    ),
    rule(
        "Global module exports",
        "'exporting' only works at the top of a file.",
        "Move it out of the function or block.",
    ),
    rule(
        "Cannot use",
        "This only works in a module.",
        "Use 'importing' or 'exporting' somewhere in the file to make it a module.",
    ),
    rule(
        "Super calls are not permitted outside constructors",
        "'superior(...)' only works inside 'construct'.",
        "To call a method of the parent class, write 'superior.name()'.",
    ),
    rule(
        "'super' can only be",
        "'superior' only works inside a class or object method.",
        "Move this code into a method.",
    ),
    rule(
        "Super calls are not permitted in",
        "This class has no parent to call.",
        "Add 'extending Parent' to the class, or remove 'superior(...)'.",
    ),
    rule(
        "Unexpected new.target",
        "'anew.target' only works inside a function.",
        "",
    ),
    rule(
        "Multiple constructor",
        "A class can have only one 'construct'.",
        "Combine them, or give one another name.",
    ),
    rule(
        "A 'default' clause cannot appear more than once",
        "This 'switchon' has two 'bydefault' branches.",
        "Keep one.",
    ),
    rule(
        "Constructor can't be an async",
        "'construct' cannot be 'asyncly'.",
        "Create the object first, then wait in a separate method.",
    ),
    rule(
        "Constructor can't be a generator",
        "'construct' cannot be a generator.",
        "Remove the '*'.",
    ),
    rule(
        "Constructor can't have",
        "'construct' cannot be a getter or setter.",
        "Remove 'getter' or 'setter'.",
    ),
    rule(
        "Logical expressions and coalesce",
        "'??' cannot be mixed with 'and' or 'or' like this.",
        "Put parentheses around one of them.",
    ),
    rule(
        "A unary expression with",
        "This is unclear next to '**'.",
        "Put parentheses around the part you want first.",
    ),
    rule(
        "Line terminator not permitted before arrow",
        "The '=>' must be on the same line as the parameters.",
        "Move it up.",
    ),
    rule(
        "Unterminated regular",
        "This regular expression is never closed.",
        "Add '/' at the end.",
    ),
    rule(
        "Invalid regular expression",
        "This regular expression is not valid.",
        "Check the brackets and escapes.",
    ),
    rule(
        "Unexpected flag",
        "This regular expression has an unknown flag.",
        "Allowed flags are d, g, i, m, s, u, v, and y.",
    ),
    rule(
        "Invalid escape sequence",
        "This escape is not valid.",
        "To write a backslash, use '\\\\'.",
    ),
    rule(
        "Invalid Unicode escape",
        "This Unicode escape is not valid.",
        "Write four hexadecimal digits, as in '\\u00e9', or '\\u{1F600}'.",
    ),
    rule(
        "Bad escape sequence",
        "This escape is not valid.",
        "To write a backslash, use '\\\\'.",
    ),
    rule(
        "Invalid Number",
        "This is not a valid number.",
        "Check the digits and letters.",
    ),
    rule(
        "Invalid characters after number",
        "A name cannot start with a number.",
        "Put a space or operator after the number, or start the name with a letter.",
    ),
    rule(
        "Numeric separators",
        "'_' in a number must be between two digits.",
        "",
    ),
    rule(
        "Invalid assignment in object literal",
        "Use ':' instead of '=' inside an object.",
        "Write '{ name: value }'.",
    ),
    rule(
        "Expected corresponding JSX closing",
        "This element is closed by the wrong tag.",
        "The closing tag must match the opening tag.",
    ),
    rule(
        "Adjacent JSX",
        "Two elements stand next to each other.",
        "Wrap them in '<>...</>'.",
    ),
    rule(
        "Invalid arrow function parameter",
        "This cannot be a parameter.",
        "Use a name, or a pattern such as '{ name }'.",
    ),
    rule(
        "Private field",
        "This private name does not exist in the class.",
        "Declare it in the class body, as in '#name;'.",
    ),
    rule(
        "Private identifier",
        "Private names cannot be used here.",
        "They only work inside their own class, as in 'thisone.#name'.",
    ),
    rule(
        "Fields can not be declared",
        "This class member is declared twice.",
        "Rename one of them.",
    ),
    rule(
        "Export '",
        "",
        "Declare it in this file, or import it first.",
    ),
    rule(
        "Duplicated export",
        "This name is exported twice.",
        "Remove one of the exports.",
    ),
    rule(
        "Undefined label",
        "This label does not exist.",
        "Labels stand before a loop, as in 'outer: foreach (...)'.",
    ),
    rule(
        "'with' statements",
        "'withscope' is not allowed in modules.",
        "Use the object directly, or take values out with 'constant { name } = object;'.",
    ),
    rule(
        "The keyword",
        "This word is reserved.",
        "Pick another name.",
    ),
    rule(
        "Delete of an unqualified",
        "'deleting' only works on properties.",
        "Write 'deleting object.name'. Variables cannot be deleted.",
    ),
    rule(
        "Delete can not be used on private",
        "Private names cannot be deleted.",
        "Set the value to 'undefined' instead.",
    ),
    rule(
        "Unexpected assignment to",
        "This name cannot be assigned.",
        "Pick another name.",
    ),
    rule(
        "Cannot assign to",
        "This name cannot be assigned.",
        "Pick another name.",
    ),
];

pub fn translate(problem: &OxcDiagnostic, code: &str) -> Finding {
    let original = problem.message.as_ref();
    let label = if is_redeclaration(original) {
        problem.labels.last()
    } else {
        problem.labels.first()
    };
    let start = label.map_or(0, |label| label.offset());
    let end = label.map_or(start, |label| start + label.len());
    let found = RULES
        .iter()
        .find(|rule| original.starts_with(rule.pattern) && !rule.message.is_empty());
    let (message, help) = if let Some(rule) = found {
        (rule.message.to_string(), rule.help.to_string())
    } else if let Some(name) = quoted(original).filter(|_| is_redeclaration(original)) {
        redeclaration(name)
    } else if original.starts_with("Export '") || original.starts_with("Export `") {
        missing_export(quoted(original).unwrap_or_default())
    } else if original.starts_with("Expected `") {
        expected(original)
    } else if original.starts_with("Unexpected token")
        || original.starts_with("Identifier expected")
    {
        unexpected(code, start, end)
    } else {
        let help = problem.help.as_deref().unwrap_or_default();
        (in_nullscript(original), in_nullscript(help))
    };
    Finding {
        severity: Severity::Error,
        start,
        end,
        code: if is_redeclaration(original) {
            "already-declared"
        } else {
            "invalid-syntax"
        },
        message,
        help,
    }
}

fn is_redeclaration(message: &str) -> bool {
    message.contains("has already been declared")
}

fn quoted(message: &str) -> Option<&str> {
    message.split(['`', '\'']).nth(1)
}

fn redeclaration(name: &str) -> (String, String) {
    (
        format!("'{name}' already exists here."),
        "Pick another name. To change the existing variable, remove the declaration word in front."
            .to_string(),
    )
}

fn missing_export(name: &str) -> (String, String) {
    (
        format!("You export '{name}', but this file has nothing with that name."),
        "Declare it in this file, or import it first.".to_string(),
    )
}

fn expected(message: &str) -> (String, String) {
    let parts: Vec<&str> = message.split('`').skip(1).step_by(2).collect();
    let (wanted, found) = match parts.as_slice() {
        [wanted, found] => (format!("'{}'", word(wanted)), *found),
        [first, second, found] => (format!("'{}' or '{}'", word(first), word(second)), *found),
        _ => return (in_nullscript(message), String::new()),
    };
    let found = match found {
        "EOF" => "the end of the file".to_string(),
        "Identifier" | "identifier" => "a name".to_string(),
        "string" => "text".to_string(),
        "number" | "decimal" => "a number".to_string(),
        other => format!("'{}'", word(other)),
    };
    (
        format!("Expected {wanted} but found {found}."),
        "Something is missing just before this, or there is one thing too many.".to_string(),
    )
}

fn unexpected(code: &str, start: u32, end: u32) -> (String, String) {
    let text = code.get(start as usize..end as usize).unwrap_or_default();
    let help = match text {
        ")" | "]" | "}" => "A value may be missing before it, or there is one bracket too many.",
        "," => "Remove it, or add the missing value.",
        "=" => "To compare, use 'equals'. To assign, start with a variable name.",
        "=>" => "Put the parameters in front of it, as in '(a, b) => a + b'.",
        "." => "A value is missing before the dot.",
        _ => "Check what comes right before it. A comma, operator, or bracket may be missing.",
    };
    let message = if text.is_empty() || text.contains('\n') || text.len() > 40 {
        "This does not belong here.".to_string()
    } else {
        format!("'{}' does not belong here.", word(text))
    };
    (message, help.to_string())
}

fn word(text: &str) -> &str {
    Vocabulary::current()
        .for_syntax(text)
        .filter(|_| text.starts_with(|first: char| first.is_ascii_alphabetic()))
        .unwrap_or(text)
}

fn in_nullscript(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    for (index, part) in text.split(['`', '\'']).enumerate() {
        if index > 0 {
            output.push('\'');
        }
        if index % 2 == 0 {
            output.push_str(part);
        } else {
            let words: Vec<&str> = part.split(' ').map(word).collect();
            output.push_str(&words.join(" "));
        }
    }
    if !output.is_empty() && !output.ends_with(['.', '?']) {
        output.push('.');
    }
    output
}
