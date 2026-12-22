use super::validate;
use crate::compiler::Severity;

fn codes(source: &str) -> Vec<&'static str> {
    validate(source)
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect()
}

fn assert_finds(code: &str, sources: &[&str]) {
    for source in sources {
        assert!(
            codes(source).contains(&code),
            "{source}: {:?}",
            validate(source)
        );
    }
}

fn assert_clean(sources: &[&str]) {
    for source in sources {
        assert!(codes(source).is_empty(), "{source}: {:?}", validate(source));
    }
}

#[test]
fn accepts_correct_programs() {
    assert_clean(&[
        "",
        "terminal.log(\"hi\");",
        "constant a = 1; terminal.log(a);",
        "asyncly func f() {} f(); asyncly func g() { awaiting f(); voiding f(); } g();",
        "func f() { return g(); } func g() { return later; } constant later = f;",
        "incase (typename missing equals \"undefined\") { terminal.log(1); }",
        "let line; whilst ((line = next())) { terminal.log(line); } func next() {}",
        "whilst (truthy) { breakout; }",
        "incase (process.argv == null) { terminal.log(1); }",
        "classdef A extending Map { construct() { superior(); } } terminal.log(anew A());",
        "classdef A extending Map { construct() { return {}; } } terminal.log(anew A());",
        "switchon (Date.now()) { case 1: case 2: terminal.log(1); breakout; bydefault: terminal.log(2); }",
        "switchon (Date.now()) { case 1: terminal.log(1); // continues\n case 2: terminal.log(2); }",
        "trythis { JSON.parse(\"\"); } catchit { /* not needed */ }",
        "exporting constant a = 1; exporting func b() {} exporting classdef C {} exporting default 4;",
        "importing { a } from \"x\"; exporting { a };",
        "constant { a, ...rest } = process.env; terminal.log(rest); exporting {};",
        "func f(unusedParameter) {} f();",
        "constant e = 'x'; terminal.log(e == null, <div className={e}>hi</div>);",
        "let x = 1; x += 1; terminal.log(x);",
        "func f() { return hoisted(); func hoisted() {} } f();",
    ]);
}

#[test]
fn finds_mistakes_that_stop_the_program() {
    assert_finds(
        "constant-changed",
        &[
            "constant a = 1; a = 2;",
            "constant a = 1; a++;",
            "importing { a } from \"x\"; a = 1;",
            "constant [a] = [1]; a += 1;",
        ],
    );
    assert_finds(
        "used-too-early",
        &[
            "terminal.log(a); constant a = 1;",
            "anew A(); classdef A {}",
        ],
    );
    assert_finds(
        "missing-superior",
        &["classdef A extending Map { construct() { thisone.a = 1; } }"],
    );
    assert_finds(
        "already-declared",
        &["let a = 1; let a = 2;", "func f(a) { let a = 1; }"],
    );
    assert_finds(
        "invalid-syntax",
        &[
            "let a = ;",
            "breakout;",
            "trythis {}",
            "5 = 3;",
            "constant a;",
            "terminal.log(\"a\" \"b\");",
            "terminal.log(/(/);",
            "a ?? b or c;",
        ],
    );
}

#[test]
fn warns_about_likely_mistakes() {
    assert_finds("unknown-name", &["terminal.log(mising);"]);
    assert_finds(
        "unused-name",
        &[
            "importing { a } from \"x\";",
            "func f() { let a = 1; } f();",
        ],
    );
    assert_finds(
        "never-runs",
        &[
            "func f() { return 1; terminal.log(2); } f();",
            "whilst (truthy) { breakout; terminal.log(1); }",
        ],
    );
    assert_finds("assignment-in-condition", &["let a = 1; incase (a = 2) {}"]);
    assert_finds(
        "constant-condition",
        &["incase (1) {}", "incase (() => 1) {}"],
    );
    assert_finds("never-equal", &["incase (Date.now() equals NaN) {}"]);
    assert_finds(
        "unknown-type",
        &["incase (typename Date equals \"strng\") {}"],
    );
    assert_finds("loose-comparison", &["incase (Date.now() == 1) {}"]);
    assert_finds("compared-to-itself", &["let a = 1; incase (a equals a) {}"]);
    assert_finds(
        "misplaced-not",
        &[
            "let a = {}; incase (not a isinstance Map) {}",
            "incase (not \"a\" within process) {}",
        ],
    );
    assert_finds("unused-result", &["let a = 1; a equals 2;"]);
    assert_finds(
        "forgotten-awaiting",
        &["asyncly func f() {} asyncly func g() { f(); } g();"],
    );
    assert_finds(
        "repeated-case",
        &["switchon (Date.now()) { case 1: breakout; case 1: breakout; }"],
    );
    assert_finds(
        "missing-breakout",
        &["switchon (Date.now()) { case 1: terminal.log(1); case 2: breakout; }"],
    );
    assert_finds("repeated-key", &["terminal.log({ a: 1, a: 2 });"]);
    assert_finds(
        "hidden-error",
        &["trythis { JSON.parse(\"\"); } catchit (error) {}"],
    );
    assert_finds("runs-text", &["eval(\"1\");"]);
}

#[test]
fn suggests_a_similar_name() {
    let problem = &validate("let userCount = 1; terminal.log(usercount, userCount);")[0];
    assert_eq!(problem.message, "Nothing here is called 'usercount'.");
    assert_eq!(problem.help, "Did you mean 'userCount'?");
}

#[test]
fn points_at_the_nullscript_source() {
    let source = "terminal.log(1);\n  asyncly func wait() { constant é = 1; é = 2; } wait();";
    let problem = &validate(source)[0];
    assert_eq!((problem.line, problem.column, problem.length), (2, 41, 1));
    assert_eq!(problem.severity, Severity::Error);
    let again = &validate("let a = 1;\nlet a = 2;")[0];
    assert_eq!((again.line, again.column), (2, 5));
}

#[test]
fn reports_every_layer_together() {
    let found = codes("constant a = 1;\na = 2;\nconst b = 3;\nterminal.log(mising);");
    assert_eq!(
        found,
        ["constant-changed", "javascript-keyword", "unknown-name"]
    );
}

#[test]
fn speaks_nullscript() {
    for source in [
        "whilst (1) func f() {}",
        "incase (truthy) orelse {}",
        "let x = extending;",
        "classdef { }",
        "foreach (let a, b of []) {}",
    ] {
        for problem in validate(source) {
            for word in ["'function'", "'else'", "'class'", "'const'"] {
                assert!(!problem.message.contains(word), "{}", problem.message);
            }
        }
    }
}

#[test]
fn keeps_different_problems_at_the_same_place() {
    assert_eq!(
        codes("incase (totl == 1) {}"),
        ["loose-comparison", "unknown-name"]
    );
    assert_eq!(codes("exporting { zed };"), ["invalid-syntax"]);
}
