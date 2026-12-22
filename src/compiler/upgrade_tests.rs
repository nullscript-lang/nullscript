use super::*;

fn upgraded(source: &str) -> String {
    let current = upgrade(source).unwrap_or_else(|problems| panic!("{source}\n{problems:#?}"));
    assert!(!is_legacy(&current), "{current}");
    match compile_with(&current, &|_| None) {
        Ok(compiled) => compiled.code,
        Err(problems) => panic!("{current}\n{problems:#?}"),
    }
}

macro_rules! upgrades {
    ($($name:ident: $source:expr => $expected:expr;)*) => {
        $(#[test] fn $name() { assert_eq!(upgraded($source), $expected); })*
    };
}

upgrades! {
    keeps_strings: r#"let a = "no more test, is this yes? Hello!";"# => r#"let a = "no more test, is this yes? Hello!";"#;
    keeps_comments: "a(); // is not yes\n/* run more */ b();" => "a(); // is not yes\n/* run more */ b();";
    keeps_regex: "x = /is more \\/ yes[/]/g;" => "x = /is more \\/ yes[/]/g;";
    keeps_loose_operators: "a(b!=c, b!==c, !d);" => "a(b!=c, b !== c, !d);";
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
    keeps_nullscript_specifiers: "use { a } from './a.ns';\nfixed b = need('../b.ns');\nfixed c = 'c.ns';" => "import { a } from './a.ns';\nconst b = require('../b.ns');\nconst c = 'c.ns';";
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

#[test]
fn rewrites_keywords_in_place() {
    let source =
        "// whatever\nrun later f(a) {\n  whatever (a isnt null) speak.say(\"yes\", yes);\n}\n";
    let expected = "// whatever\nasyncly func f(a) {\n  incase (a notequals null) terminal.log(\"yes\", truthy);\n}\n";
    assert_eq!(upgrade(source).unwrap(), expected);
}

#[test]
fn recognizes_current_files() {
    assert!(!is_legacy("constant a = 1;\nincase (a) test(a);"));
    assert!(!is_legacy("terminal.log(1);"));
    assert!(is_legacy("speak.say(1);"));
    assert!(is_legacy("fixed a = 1;"));
}

#[test]
fn reports_conflicts_at_the_original_position() {
    let problems = upgrade("run f() {\n  whatever (a) fixed truthy = 1;\n}").unwrap_err();
    assert_eq!((problems[0].line, problems[0].column), (2, 22));
}
