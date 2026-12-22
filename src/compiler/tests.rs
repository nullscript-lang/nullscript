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
    keeps_strings: r#"let a = "no more test, is this yes? Hello!";"# => r#"let a = "no more test, is this yes? Hello!";"#;
    keeps_comments: "a(); // is not yes\n/* run more */ b();" => "a(); // is not yes\n/* run more */ b();";
    keeps_regex: "x = /is more \\/ yes[/]/g;" => "x = /is more \\/ yes[/]/g;";
    keeps_loose_operators: "a(b!=c, b!==c, !d);" => "a(b!=c, b!==c, !d);";
    keeps_property_names: "re.test(a.list, a.text, a.is, a?.kind);" => "re.test(a.list, a.text, a.is, a?.kind);";
    keeps_object_keys: "x = { text: 1, list: 2, done: yes, is() { return 1; } };" => "x = { text: 1, list: 2, done: true, is() { return 1; } };";
    keeps_response_json: "x = r.json();" => "x = r.json();";
    maps_template_expressions: "x = `is ${a is b ? `${yes}` : no} yes`;" => "x = `is ${a === b ? `${true}` : false} yes`;";
    maps_operators: "x = a is b and c isnt d or not e;" => "x = a === b && c !== d || !e;";
    maps_comparisons: "x = a more b, c less -1, d moreeq e, f lesseq g;" => "x = a > b, c < -1, d >= e, f <= g;";
    maps_word_operators: "x = what a is \"string\" and b kind list and \"k\" inside c;" => "x = typeof a === \"string\" && b instanceof Array && \"k\" in c;";
    maps_console_only_after_speak: "speak.say(a); ui.show(b); time(c); check(d);" => "console.log(a); ui.show(b); time(c); check(d);";
    maps_conditionals: "whatever (a) { b(); } otherwise whatever (c) { d(); } otherwise { e(); }" => "if (a) { b(); } else if (c) { d(); } else { e(); }";
    maps_loops: "since (let i = 0; i less 3; i++) { keepgoing; }\nwhen (a) stop;" => "for (let i = 0; i < 3; i++) { continue; }\nwhile (a) break;";
    maps_for_of: "since (fixed part part parts) use_(part);" => "for (const part of parts) use_(part);";
    maps_for_in: "since (fixed key inside map) go(key);" => "for (const key in map) go(key);";
    maps_switch: "switch (a) { case 1: stop; done: b({ done: yes }); }" => "switch (a) { case 1: break; default: b({ done: true }); }";
    maps_errors: "test { a(); } grab (e) { trigger fresh fail(e); } atLast { b(); }" => "try { a(); } catch (e) { throw new Error(e); } finally { b(); }";
    maps_catch_without_binding: "test { a(); } grab { b(); }" => "try { a(); } catch { b(); }";
    keeps_test_functions: "test(\"adds\", () => {});" => "test(\"adds\", () => {});";
    maps_functions: "run f(a, b = yes) { return a; }" => "function f(a, b = true) { return a; }";
    maps_nested_functions: "run f() {\n    run g() { return 1; }\n    return g();\n}" => "function f() {\n    function g() { return 1; }\n    return g();\n}";
    maps_anonymous_functions: "x = { add: run(a) { return a; } }; go(run() {});" => "x = { add: function(a) { return a; } }; go(function() {});";
    maps_async_functions: "run later f() { hold g(); }\nlater run h() { hold g(); }\nlater k() { hold g(); }" => "async function f() { await g(); }\nasync function h() { await g(); }\nasync function k() { await g(); }";
    maps_async_arrows: "x = later () => hold f();\ny = later z => { hold z; };" => "x = async () => await f();\ny = async z => { await z; };";
    maps_generators: "run* f() { pause 1; }\npause(2);" => "function* f() { yield 1; }\npause(2);";
    maps_class_fields: "model A {\n  fixed rate = 5;\n  fixed name;\n  run get() { return self.rate; }\n}" => "class A {\n  rate = 5;\n  name;\n  get() { return this.rate; }\n}";
    maps_constructors: "model B inherits A {\n  __init__(a) { parent.__init__(a); parent.go(); }\n}" => "class B extends A {\n  constructor(a) { super(a); super.go(); }\n}";
    maps_run_constructors: "model A { run __init__() {} }" => "class A { constructor() {} }";
    maps_member_modifiers: "model A { run forever later f() {} run later forever g() {} getter x() {} setter x(v) {} later h() {} forever n = 1; }" => "class A { static async f() {} static async g() {} get x() {} set x(v) {} async h() {} static n = 1; }";
    maps_static_blocks: "model A { forever { go(); } }" => "class A { static { go(); } }";
    maps_static_access: "x = A.forever.make();" => "x = A.make();";
    keeps_methods_named_like_keywords: "model A { get() {} set() {} run is() {} test() {} static() {} }" => "class A { get() {} set() {} is() {} test() {} static() {} }";
    maps_imports: "use { a, text as b } from \"x\";\nuse c, { d } from 'y';\nuse * as e from 'z';\nuse 'w';" => "import { a, text as b } from \"x\";\nimport c, { d } from 'y';\nimport * as e from 'z';\nimport 'w';";
    maps_default_imports: "use default as React from \"react\";" => "import React from \"react\";";
    maps_dynamic_imports: "x = use(\"./a.js\"); y = use.meta.url;" => "x = import(\"./a.js\"); y = import.meta.url;";
    maps_exports: "share { a as done };\nshare default run f() {}\nshare fixed b = 1;\nshare * from 'c';\nshare later run g() {}\nshare run later h() {}" => "export { a as done };\nexport default function f() {}\nexport const b = 1;\nexport * from 'c';\nexport async function g() {}\nexport async function h() {}";
    rewrites_nullscript_specifiers: "use { a } from './a.ns';\nfixed b = need('../b.ns');\nfixed c = 'c.ns';" => "import { a } from './a.js';\nconst b = require('../b.js');\nconst c = 'c.ns';";
    keeps_shadowed_aliases: "run f(text) { let num = 1; return text.length + num; }\nx = text(num(1));" => "function f(text) { let num = 1; return text.length + num; }\nx = String(Number(1));";
    keeps_shadowed_arrow_parameters: "a.map(list => list.length); b = fresh list();" => "a.map(list => list.length); b = new Array();";
    keeps_shadowed_patterns: "fixed { text, json: { list = 1 }, ...num } = a, [dict] = b;\nc(text, list, num, dict, json);" => "const { text, json: { list = 1 }, ...num } = a, [dict] = b;\nc(text, list, num, dict, JSON);";
    keeps_shadowed_imports: "use { json } from 'body';\njson();" => "import { json } from 'body';\njson();";
    keeps_shadowed_catch: "test {} grab (fail) { a(fail); }\nb(fail);" => "try {} catch (fail) { a(fail); }\nb(Error);";
    keeps_shadowed_loop_variables: "since (fixed text part a) whatever (text) b(text);\nc(text);" => "for (const text of a) if (text) b(text);\nc(String);";
    keeps_shadowed_console: "run f(speak) { speak.say(1); }" => "function f(speak) { speak.say(1); }";
    keeps_shadowed_parent: "fixed parent = a.parentNode;\nparent.go();" => "const parent = a.parentNode;\nparent.go();";
    expands_shorthand_aliases: "x = { json, self, a };" => "x = { json: JSON, self: this, a };";
    maps_delete: "remove a.b; remove a[\"c\"]; remove(d);" => "delete a.b; delete a[\"c\"]; remove(d);";
    keeps_variables_named_remove: "since (fixed remove part a) b(remove[0], remove.c);" => "for (const remove of a) b(remove[0], remove.c);";
    maps_void: "nothing 0;" => "void 0;";
    maps_statements_without_semicolons: "let a = 1\nlet b = a\nstop_()\nfreeze\n" => "let a = 1\nlet b = a\nstop_()\ndebugger\n";
    maps_labels: "outer: since (;;) { stop outer; }" => "outer: for (;;) { break outer; }";
    keeps_division: "x = a / b / c; y = (a) / 2; z = a[0] / 2; w = i++ / 2;" => "x = a / b / c; y = (a) / 2; z = a[0] / 2; w = i++ / 2;";
    reads_regex_after_condition: "whatever (a) /is/.test(b);" => "if (a) /is/.test(b);";
    keeps_hashbang: "#!/usr/bin/env node\nspeak.say(1);" => "#!/usr/bin/env node\nconsole.log(1);";
    keeps_unicode: "fixed größe = \"é\"; // ✨\nspeak.say(größe);" => "const größe = \"é\"; // ✨\nconsole.log(größe);";
    keeps_windows_newlines: "let a = yes;\r\nlet b = no;\r\n" => "let a = true;\r\nlet b = false;\r\n";
    accepts_words_once_forbidden: "speak.say(\"log out\"); x = { v: anything, interface: 1 }; reflect.has(a, b);" => "console.log(\"log out\"); x = { v: anything, interface: 1 }; Reflect.has(a, b);";
    maps_ternaries: "x = a ? yes : no; y = { k: a ? b : c, list: 1 };" => "x = a ? true : false; y = { k: a ? b : c, list: 1 };";
    maps_only_code_inside_elements: "x = <div class=\"is yes\" on={yes} {...text}>don't // is {a is b ? <b>no</b> : no}<br/></div>; y = a less b;" => "x = <div class=\"is yes\" on={true} {...String}>don't // is {a === b ? <b>no</b> : false}<br/></div>; y = a < b;";
    maps_fragments: "run A() {\n  return <><Item.Part key={i} />{list.map(i => <li>{i}</li>)}</>;\n}" => "function A() {\n  return <><Item.Part key={i} />{Array.map(i => <li>{i}</li>)}</>;\n}";
    maps_loop_aliases: "each (let i = 0; i below 3; i++) { a(i); }\neach (fixed b among c) d(b);\nduring (a(\")\") above 1) { stop; }\ndo { a(); } during (b);\nduring (a) b();" => "for (let i = 0; i < 3; i++) { a(i); }\nfor (const b of c) d(b);\nwhile (a(\")\") > 1) { break; }\ndo { a(); } while (b);\nwhile (a) b();";
    maps_operator_aliases: "x = a above b and c below d or e atleast 1 and f atmost 2 or kindof g is 'x' and h isa list;" => "x = a > b && c < d || e >= 1 && f <= 2 || typeof g === 'x' && h instanceof Array;";
    maps_statement_aliases: "switch (a) { fallback: breakpoint; }\nattempt { b(); } grab { c(); } atlast { d(); }\nwithin (e) { f(); }" => "switch (a) { default: debugger; }\ntry { b(); } catch { c(); } finally { d(); }\nwith (e) { f(); }";
    maps_member_aliases: "model A { shared x = 1; run shared later y() {} shared { z(); } }" => "class A { static x = 1; static async y() {} static { z(); } }";
    keeps_alias_words_as_names: "let each = 1, during = 2, above = each, shared = above, fallback = no, setup = 3;\neach(a, b);\nduring(a);\nduring(a) is b;\nwithin(b);\nx = above above below;\ny = { above, below: 1 };\na\nabove(b);\na\nabove++;" => "let each = 1, during = 2, above = each, shared = above, fallback = false, setup = 3;\neach(a, b);\nduring(a);\nduring(a) === b;\nwithin(b);\nx = above > below;\ny = { above, below: 1 };\na\nabove(b);\na\nabove++;";
    keeps_declared_kindof: "run kindof(a) { return a; }\nx = kindof(1); y = kindof is 2;" => "function kindof(a) { return a; }\nx = kindof(1); y = kindof === 2;";
    keeps_members_named_like_aliases: "model A {\n  shared\n  run setup() {}\n  each() {}\n}" => "class A {\n  shared\n  setup() {}\n  each() {}\n}";
    accepts_empty_source: "" => "";
}

rejects! {
    rejects_const: "const a = 1;" => "javascript-keyword";
    rejects_type_annotations: "let a: number = 1;" => "typescript-syntax";
    rejects_parameter_types: "run f(a: string) {}" => "typescript-syntax";
    rejects_return_types: "run f(): void {}" => "typescript-syntax";
    rejects_interfaces: "interface A { a: b }" => "typescript-syntax";
    rejects_enums: "enum A { b }" => "typescript-syntax";
    rejects_generics: "run f<T>(a) {}" => "typescript-syntax";
    rejects_member_modifiers: "model A { private a = 1; }" => "typescript-syntax";
    rejects_type_assertions: "x = a as string;" => "typescript-syntax";
    rejects_non_null_assertions: "x = a!.b;" => "typescript-syntax";
    rejects_reserved_variables: "let fresh = 1;" => "reserved-keyword";
    rejects_reserved_parameters: "run f(a, model) {}" => "reserved-keyword";
    rejects_reserved_imports: "use { kind } from 'a';" => "reserved-keyword";
    rejects_dangling_operators: "x = a more;" => "reserved-keyword";
    rejects_hold_outside_later: "run f() { hold g(); }" => "await-outside-async";
    rejects_static_functions: "run forever f() {}" => "misplaced-forever";
    rejects_unterminated_strings: "x = \"a\ny();" => "unterminated-string";
    rejects_unterminated_templates: "x = `a" => "unterminated-template";
    rejects_unterminated_comments: "a(); /* b" => "unterminated-comment";
    rejects_unclosed_brackets: "run f() {" => "unclosed-bracket";
    rejects_mismatched_brackets: "f(a];" => "mismatched-bracket";
    rejects_unclosed_elements: "x = <div>a" => "unclosed-element";
    rejects_stray_brackets: "a(); }" => "unexpected-bracket";
}

#[test]
fn reports_exact_positions() {
    let problems = check("let a = 1;\n  let 好 = 2; let kind = 3;");
    assert_eq!(
        (problems[0].line, problems[0].column, problems[0].length),
        (2, 18, 4)
    );
}

#[test]
fn reports_every_problem() {
    assert_eq!(check("let fresh = 1;\nlet model = 2;\n").len(), 2);
}

#[test]
fn preserves_line_count() {
    let source = "run\n  later\n  f() {\n  hold a;\n}\nmodel A {\n  fixed\n  b = 1;\n}\n";
    assert_eq!(js(source).lines().count(), source.lines().count());
}

#[test]
fn detects_modules() {
    assert!(compile("use a from 'a';").unwrap().is_module);
    assert!(compile("share { a };").unwrap().is_module);
    assert!(compile("hold a();").unwrap().is_module);
    assert!(
        !compile("run later f() { hold use('a'); }")
            .unwrap()
            .is_module
    );
}

#[test]
fn lists_imports() {
    let compiled =
        compile("use a from './a.ns';\nshare * from 'b';\nneed('c'); use('d');").unwrap();
    assert_eq!(compiled.imports, ["./a.ns", "b", "c", "d"]);
}

#[test]
fn survives_deep_nesting() {
    let source = format!("let {}a{} = b;", "[".repeat(20_000), "]".repeat(20_000));
    assert_eq!(js(&source), source);
}

#[test]
fn never_panics_on_truncated_input() {
    let source = "use { a } from './é.ns';\nmodel A inherits B {\n  forever later x(t = `é${1}`) { hold /[/]é/g; }\n}\nx = <a b='c' d={e}>é{f}<g/></a>;\nrun* f({ a, b: [c] }, ...d) { pause a ? b : c; }";
    for (end, _) in source.char_indices() {
        let _ = compile(&source[..end]);
        let _ = compile(&source[end..]);
        let _ = convert(&source[..end]);
        let _ = convert(&source[end..]);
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
        "run f(a) {\n  whatever (a) {\n    return \"if else\";\n  }\n}\n",
    );
    round_trips(
        "class A extends B { constructor() { super(); } static async f() { await this.g; } get x() { return 1; } y = 2; }",
        "model A inherits B { run __init__() { parent(); } run forever later f() { hold self.g; } getter x() { return 1; } y = 2; }",
    );
    round_trips("const a = !b&&c===d;", "fixed a = not b and c is d;");
    round_trips("function f() { return!a; }", "run f() { return not a; }");
    round_trips(
        "async function f() {}\nconsole.log(x);",
        "run later f() {}\nspeak.say(x);",
    );
    round_trips(
        "var self = this; function f(list) { return Array.isArray(list); }",
        "var self = this; run f(list) { return Array.isArray(list); }",
    );
}

#[test]
fn refuses_ambiguous_conversions() {
    let conflicts = |source: &str| convert(source).unwrap_err()[0].code;
    assert_eq!(conflicts("let kind = 1;"), "name-conflict");
    assert_eq!(conflicts("list.push(1);"), "name-conflict");
    assert_eq!(conflicts("let a: number = 1;"), "typescript-syntax");
}

#[test]
fn indents_without_touching_templates() {
    let source = "run f() {\nwhatever (a) {\n  b(`x\n y`);\n}\n// note\ng({\na: 1,\n});\n}\n";
    let expected = "run f() {\n    whatever (a) {\n        b(`x\n y`);\n    }\n    // note\n    g({\n        a: 1,\n    });\n}\n";
    assert_eq!(indent(source), expected);
}

#[test]
fn lists_lines_that_accept_breakpoints() {
    let source = "let a = 1;\nwhatever (a)\n  b();\nswitch (a) {\n  case 1:\n    c();\n}\n";
    let lines: Vec<_> = compile(source)
        .unwrap()
        .statements
        .iter()
        .map(|statement| statement.line)
        .collect();
    assert_eq!(lines, [1, 2, 4]);
}
