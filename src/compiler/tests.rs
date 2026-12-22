use super::*;

fn js(source: &str) -> String {
    match compile(source) {
        Ok(compiled) => compiled.code,
        Err(problems) => panic!("{source}\n{problems:#?}"),
    }
}

fn codes(source: &str) -> Vec<&'static str> {
    check(source)
        .into_iter()
        .map(|problem| problem.code)
        .collect()
}

macro_rules! compiles {
    ($($name:ident: $source:expr => $expected:expr;)*) => {
        $(#[test] fn $name() { assert_eq!(js($source), $expected); })*
    };
}

macro_rules! rejects {
    ($($name:ident: $source:expr => $code:expr;)*) => {
        $(#[test] fn $name() { assert_eq!(codes($source), vec![$code]); })*
    };
}

compiles! {
    keeps_strings: r#"let a = "incase this equals truthy?";"# => r#"let a = "incase this equals truthy?";"#;
    keeps_comments: "a(); // incase not truthy\n/* func above */ b();" => "a(); // incase not truthy\n/* func above */ b();";
    keeps_regex: "x = /a above \\/ truthy[/]/g;" => "x = /a above \\/ truthy[/]/g;";
    keeps_symbols: "a(b!=c, b!==c, !d, e<f, g&&h);" => "a(b!=c, b!==c, !d, e<f, g&&h);";
    keeps_property_names: "a.equals(b); a.func.above = { func: 1, not: 2, truthy() {} };" => "a.equals(b); a.func.above = { func: 1, not: 2, truthy() {} };";
    keeps_built_ins: "x = anew Map(); y = Math.max(1, 2); setTimeout(z, 1);" => "x = new Map(); y = Math.max(1, 2); setTimeout(z, 1);";
    maps_template_expressions: "x = `not ${a equals b ? `${truthy}` : falsy}`;" => "x = `not ${a === b ? `${true}` : false}`;";
    maps_operators: "x = a equals b and c notequals d or not e;" => "x = a === b && c !== d || !e;";
    maps_comparisons: "x = a above b, c below -1, d atleast e, f atmost g;" => "x = a > b, c < -1, d >= e, f <= g;";
    maps_word_operators: "x = typename a equals 'string' and b isinstance Array and 'k' within c;" => "x = typeof a === 'string' && b instanceof Array && 'k' in c;";
    maps_terminal: "terminal.log(a); my.terminal.log(b);" => "console.log(a); my.terminal.log(b);";
    maps_conditionals: "incase (a) { b(); } orelse incase (c) { d(); } orelse { e(); }" => "if (a) { b(); } else if (c) { d(); } else { e(); }";
    maps_loops: "foreach (let i = 0; i below 3; i++) { continueon; }\nwhilst (a) breakout;\ndo { b(); } whilst (c);" => "for (let i = 0; i < 3; i++) { continue; }\nwhile (a) break;\ndo { b(); } while (c);";
    maps_for_of: "foreach (constant a outof b) c(a);" => "for (const a of b) c(a);";
    maps_for_in: "foreach (constant a within b) c(a);" => "for (const a in b) c(a);";
    maps_for_await: "asyncly func f() { foreach awaiting (constant a outof b) c(a); }" => "async function f() { for await (const a of b) c(a); }";
    maps_switch: "switchon (a) { case 1: breakout; bydefault: b(); }" => "switch (a) { case 1: break; default: b(); }";
    maps_errors: "trythis { a(); } catchit (e) { throwout anew Error(e); } finallydo { b(); }" => "try { a(); } catch (e) { throw new Error(e); } finally { b(); }";
    maps_functions: "func f(a, b = truthy) { return a; }\nx = { add: func(a) { return a; } };\ngo(func() {});" => "function f(a, b = true) { return a; }\nx = { add: function(a) { return a; } };\ngo(function() {});";
    maps_async: "asyncly func f() { awaiting g(); }\nx = asyncly () => awaiting f();\ny = asyncly a => a;" => "async function f() { await g(); }\nx = async () => await f();\ny = async a => a;";
    maps_generators: "func* f() { yielding 1; }\nx = { *g() { yielding 2; } };" => "function* f() { yield 1; }\nx = { *g() { yield 2; } };";
    maps_classes: "classdef B extending A {\n  count = 1;\n  statically make() { return anew thisone(); }\n  statically asyncly load() {}\n  construct(a) { superior(a); superior.go(); thisone.a = a; }\n  getter x() { return 1; }\n  setter x(v) {}\n  asyncly y() {}\n  statically { go(); }\n}" => "class B extends A {\n  count = 1;\n  static make() { return new this(); }\n  static async load() {}\n  constructor(a) { super(a); super.go(); this.a = a; }\n  get x() { return 1; }\n  set x(v) {}\n  async y() {}\n  static { go(); }\n}";
    maps_imports: "importing { a, b as c } from \"x\";\nimporting d, { e } from 'y';\nimporting * as f from 'z';\nimporting 'w';\ng = importing('./h.js');\ni = importing.meta.url;" => "import { a, b as c } from \"x\";\nimport d, { e } from 'y';\nimport * as f from 'z';\nimport 'w';\ng = import('./h.js');\ni = import.meta.url;";
    keeps_import_attributes: "importing a from './a.json' with { type: 'json' };" => "import a from './a.json' with { type: 'json' };";
    maps_exports: "exporting { a as b };\nexporting default func c() {}\nexporting constant d = 1;\nexporting * from 'e';\nexporting asyncly func f() {}" => "export { a as b };\nexport default function c() {}\nexport const d = 1;\nexport * from 'e';\nexport async function f() {}";
    maps_other_statements: "deleting a.b; voiding 0; debugnow;" => "delete a.b; void 0; debugger;";
    rewrites_nullscript_specifiers: "importing { a } from './a.ns';\nconstant b = require('../b.ns'), c = 'c.ns';" => "import { a } from './a.js';\nconst b = require('../b.js'), c = 'c.ns';";
    keeps_contextual_words_as_names: "let func = 1, above = func, equals = above, typename = 2, terminal = 3;\nfunc(1); not_(equals(a, b)); x = above above below;\nterminal.log(typename);\nfunc.call(a);\nx = func * 2;" => "let func = 1, above = func, equals = above, typename = 2, terminal = 3;\nfunc(1); not_(equals(a, b)); x = above > below;\nterminal.log(typename);\nfunc.call(a);\nx = func * 2;";
    keeps_methods_named_like_keywords: "classdef A { func() {} incase() {} getter() {} statically() {} }" => "class A { func() {} incase() {} getter() {} statically() {} }";
    keeps_division: "x = a / b / c; y = (a) / 2; z = i++ / 2;" => "x = a / b / c; y = (a) / 2; z = i++ / 2;";
    keeps_hashbang: "#!/usr/bin/env node\nterminal.log(1);" => "#!/usr/bin/env node\nconsole.log(1);";
    keeps_unicode: "constant größe = \"é\"; // ✨" => "const größe = \"é\"; // ✨";
    keeps_windows_newlines: "let a = truthy;\r\nlet b = falsy;\r\n" => "let a = true;\r\nlet b = false;\r\n";
    maps_only_code_inside_elements: "x = <div class=\"not truthy\" on={truthy}>don't // not {a equals b ? <b>falsy</b> : falsy}<br/></div>;" => "x = <div class=\"not truthy\" on={true}>don't // not {a === b ? <b>falsy</b> : false}<br/></div>;";
    accepts_empty_source: "" => "";
}

rejects! {
    rejects_const: "constant a = 1; const b = 2;" => "javascript-keyword";
    rejects_inner_javascript: "x = a ? new B() : c;" => "javascript-keyword";
    rejects_javascript_members: "classdef A { constructor() {} }" => "javascript-keyword";
    rejects_old_keywords: "fixed a = 1;" => "unknown-keyword";
    rejects_old_blocks: "whatever (a) { b(); }" => "unknown-keyword";
    rejects_misspelled_keywords: "constnt a = 1;" => "unknown-keyword";
    rejects_type_annotations: "let a: number = 1;" => "typescript-syntax";
    rejects_parameter_types: "func f(a: string) {}" => "typescript-syntax";
    rejects_return_types: "func f(): void {}" => "typescript-syntax";
    rejects_interfaces: "interface A { a: b }" => "typescript-syntax";
    rejects_enums: "enum A { b }" => "typescript-syntax";
    rejects_generics: "func f<T>(a) {}" => "typescript-syntax";
    rejects_member_modifiers: "classdef A { private a = 1; }" => "typescript-syntax";
    rejects_type_assertions: "x = a as string;" => "typescript-syntax";
    rejects_non_null_assertions: "x = a!.b;" => "typescript-syntax";
    rejects_reserved_variables: "let anew = 1;" => "reserved-keyword";
    rejects_reserved_parameters: "func f(a, truthy) {}" => "reserved-keyword";
    rejects_reserved_imports: "importing { truthy } from 'a';" => "reserved-keyword";
    rejects_dangling_operators: "x = a and;" => "reserved-keyword";
    rejects_awaiting_outside_asyncly: "func f() { awaiting g(); }" => "await-outside-async";
    rejects_static_functions: "func statically f() {}" => "misplaced-static";
    rejects_unterminated_strings: "x = \"a\ny();" => "unterminated-string";
    rejects_unterminated_templates: "x = `a" => "unterminated-template";
    rejects_unterminated_comments: "a(); /* b" => "unterminated-comment";
    rejects_unclosed_brackets: "func f() {" => "unclosed-bracket";
    rejects_mismatched_brackets: "f(a];" => "mismatched-bracket";
    rejects_unclosed_elements: "x = <div>a" => "unclosed-element";
    rejects_stray_brackets: "a(); }" => "unexpected-bracket";
}

#[test]
fn reports_exact_positions() {
    let problems = check("let a = 1;\n  let 好 = 2; let anew = 3;");
    assert_eq!(
        (problems[0].line, problems[0].column, problems[0].length),
        (2, 18, 4)
    );
}

#[test]
fn reports_every_problem() {
    assert_eq!(check("let anew = 1;\nlet truthy = 2;\n").len(), 2);
}

#[test]
fn preserves_line_count() {
    let source =
        "asyncly func f(\n  a) {\n  awaiting a;\n}\nclassdef A {\n  statically\n  b = 1;\n}\n";
    assert_eq!(js(source).lines().count(), source.lines().count());
}

#[test]
fn detects_modules() {
    assert!(compile("importing a from 'a';").unwrap().is_module);
    assert!(compile("exporting { a };").unwrap().is_module);
    assert!(compile("awaiting a();").unwrap().is_module);
    assert!(
        !compile("asyncly func f() { awaiting importing('a'); }")
            .unwrap()
            .is_module
    );
}

#[test]
fn lists_imports() {
    let compiled =
        compile("importing a from './a.ns';\nexporting * from 'b';\nrequire('c'); importing('d');")
            .unwrap();
    assert_eq!(compiled.imports, ["./a.ns", "b", "c", "d"]);
}

#[test]
fn survives_deep_nesting() {
    let source = format!("let {}a{} = b;", "[".repeat(20_000), "]".repeat(20_000));
    assert_eq!(js(&source), source);
}

#[test]
fn never_panics_on_truncated_input() {
    let source = "importing { a } from './é.ns';\nclassdef A extending B {\n  statically asyncly x(t = `é${1}`) { awaiting /[/]é/g; }\n}\nx = <a b='c' d={e}>é{f}<g/></a>;\nfunc* f({ a, b: [c] }, ...d) { yielding a ? b : c; }";
    for (end, _) in source.char_indices() {
        let _ = compile(&source[..end]);
        let _ = compile(&source[end..]);
        let _ = convert(&source[..end]);
        let _ = convert(&source[end..]);
        let _ = upgrade(&source[..end]);
        let _ = upgrade(&source[end..]);
    }
}

fn round_trips(source: &str, expected: &str) {
    let converted = convert(source).unwrap_or_else(|problems| panic!("{source}\n{problems:#?}"));
    assert_eq!(converted, expected);
}

#[test]
fn converts_javascript() {
    round_trips(
        "function f(a) {\n  if (a) {\n    return \"if else\";\n  }\n}\n",
        "func f(a) {\n  incase (a) {\n    return \"if else\";\n  }\n}\n",
    );
    round_trips(
        "class A extends B { constructor() { super(); } static async f() { await this.g; } get x() { return 1; } y = 2; }",
        "classdef A extending B { construct() { superior(); } statically asyncly f() { awaiting thisone.g; } getter x() { return 1; } y = 2; }",
    );
    round_trips("const a = !b&&c===d;", "constant a = not b and c equals d;");
    round_trips("function f() { return!a; }", "func f() { return not a; }");
    round_trips(
        "async function f() {}\nconsole.log(x);",
        "asyncly func f() {}\nterminal.log(x);",
    );
    round_trips(
        "function f(terminal) { console.log(terminal); }",
        "func f(terminal) { console.log(terminal); }",
    );
}

#[test]
fn refuses_ambiguous_conversions() {
    let conflicts = |source: &str| convert(source).unwrap_err()[0].code;
    assert_eq!(conflicts("let truthy = 1;"), "name-conflict");
    assert_eq!(conflicts("terminal.push(1);"), "name-conflict");
    assert_eq!(conflicts("let a: number = 1;"), "typescript-syntax");
}

#[test]
fn indents_without_touching_templates() {
    let source = "func f() {\nincase (a) {\n  b(`x\n y`);\n}\n// note\ng({\na: 1,\n});\n}\n";
    let expected = "func f() {\n    incase (a) {\n        b(`x\n y`);\n    }\n    // note\n    g({\n        a: 1,\n    });\n}\n";
    assert_eq!(indent(source), expected);
}

#[test]
fn lists_lines_that_accept_breakpoints() {
    let source = "let a = 1;\nincase (a)\n  b();\nswitchon (a) {\n  case 1:\n    c();\n}\n";
    let lines: Vec<_> = compile(source)
        .unwrap()
        .statements
        .iter()
        .map(|statement| statement.line)
        .collect();
    assert_eq!(lines, [1, 2, 4]);
}

#[test]
fn suggests_the_new_word_for_old_keywords() {
    let message = &check("fixed a = 1;")[0].message;
    assert!(message.contains("'fixed' is now 'constant'"), "{message}");
}
