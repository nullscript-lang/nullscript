mod support;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};
use support::{assert_valid_javascript, stderr, stdout, Workspace};

#[test]
fn builds_every_sample_to_valid_javascript() {
    let workspace = Workspace::new();
    let samples = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    workspace.write("package.json", r#"{"type":"module"}"#);
    workspace.succeed(&["build", samples.to_str().unwrap(), "--outDir", "out"]);
    let outputs = workspace.files("out");
    assert_eq!(outputs.len(), 9);
    for output in outputs {
        assert_valid_javascript(&workspace.root.join("out").join(output));
    }
}

#[test]
fn build_uses_configuration() {
    let workspace = Workspace::new();
    workspace.write("src/a/main.ns", "terminal.log(truthy);\n");
    workspace.write("src/skip/main.ns", "let anew;\n");
    workspace.write("src/node_modules/x/main.ns", "let anew;\n");
    workspace.write(
        "nsconfig.json",
        r#"{"compilerOptions":{"rootDir":"./src","outDir":"./build","reports":{"dir":"reports","defaultFormat":"json"}},"include":["src/**/*.ns"],"exclude":["skip"]}"#,
    );
    workspace.succeed(&["build"]);
    assert_eq!(workspace.read("build/a/main.js"), "console.log(true);\n");
    assert!(!workspace.exists("build/skip"));
    assert!(!workspace.exists("build/node_modules"));
}

#[test]
fn build_writes_nothing_when_any_file_fails() {
    let workspace = Workspace::new();
    workspace.write("src/a.ns", "terminal.log(1);");
    workspace.write("src/b.ns", "let anew = 1;\nlet truthy = 2;");
    workspace.write("src/c.ns", "func f() {");
    let error = workspace.fail(&["build", "src"]);
    for expected in ["b.ns:1:5", "b.ns:2:5", "c.ns:1:10"] {
        assert!(error.contains(expected), "{error}");
    }
    assert!(!workspace.exists("dist"));
}

#[test]
fn build_never_overwrites_javascript_sources() {
    let workspace = Workspace::new();
    workspace.write("app.js", "const a = 1;");
    workspace.fail(&["build", "app.js", "--outDir", "."]);
    assert_eq!(workspace.read("app.js"), "const a = 1;");
}

#[test]
fn build_fails_for_missing_paths() {
    let workspace = Workspace::new();
    assert!(workspace
        .fail(&["build", "missing"])
        .contains("does not exist"));
}

#[test]
fn build_writes_working_source_maps() {
    let workspace = Workspace::new();
    workspace.write(
        "src/main.ns",
        "let ok = truthy;\nfunc explode() { throwout anew Error(\"boom\"); }\nexplode();\n",
    );
    workspace.succeed(&["build", "src", "--source-map"]);
    let output = Command::new("node")
        .args(["--enable-source-maps", "dist/main.js"])
        .current_dir(&workspace.root)
        .output()
        .unwrap();
    let trace = stderr(&output).replace('\\', "/");
    assert!(trace.contains("src/main.ns:2:27"), "{trace}");
}

#[test]
fn run_forwards_arguments_streams_and_exit_code() {
    let workspace = Workspace::new();
    workspace.write(
        "main.ns",
        "terminal.log(process.argv.slice(2).join(\"|\"));\nterminal.error(\"oops\");\nprocess.stdin.on(\"data\", (chunk) => terminal.log(`in:${chunk}`));\nprocess.stdin.on(\"end\", () => process.exit(7));\n",
    );
    let mut child = workspace
        .command(&["run", "main.ns", "--flag", "a b"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"hello").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(stdout(&output), "--flag|a b\nin:hello\n");
    assert_eq!(stderr(&output), "oops\n");
}

#[test]
fn run_keeps_neighbouring_files() {
    let workspace = Workspace::new();
    workspace.write("main.ns", "throwout anew Error(\"boom\");");
    workspace.write("main.temp.js", "keep");
    let error = workspace.fail(&["run", "main.ns"]);
    assert!(error.contains("main.ns:1"), "{error}");
    assert_eq!(workspace.files("."), ["main.ns", "main.temp.js"]);
}

#[test]
fn run_resolves_nullscript_imports() {
    let workspace = Workspace::new();
    workspace.write(
        "lib/math.ns",
        "importing { base } from \"../base.ns\";\nexporting func add(a, b) { return a + b + base; }",
    );
    workspace.write("base.ns", "exporting constant base = 100;");
    workspace.write(
        "main.ns",
        "importing { add } from \"./lib/math.ns\";\nterminal.log(add(1, 2));",
    );
    assert_eq!(workspace.succeed(&["run", "main.ns"]), "103\n");
    assert_eq!(workspace.files("lib"), ["math.ns"]);
}

#[cfg(unix)]
#[test]
fn run_cleans_up_when_terminated() {
    let workspace = Workspace::new();
    workspace.write(
        "main.ns",
        "terminal.log(\"ready\");\nsetInterval(() => {}, 1000);",
    );
    let mut child = workspace
        .command(&["run", "main.ns"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = [0; 6];
    std::io::Read::read_exact(child.stdout.as_mut().unwrap(), &mut ready).unwrap();
    Command::new("kill")
        .arg(child.id().to_string())
        .status()
        .unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(143));
    assert_eq!(workspace.files("."), ["main.ns"]);
}

#[test]
fn convert_refuses_to_overwrite() {
    let workspace = Workspace::new();
    workspace.write("app.js", "if (a) { b(\"if\"); }\n");
    workspace.write("app.ns", "keep");
    assert!(workspace.fail(&["convert", "app.js"]).contains("--force"));
    assert_eq!(workspace.read("app.ns"), "keep");
    workspace.succeed(&["convert", "app.js", "--force", "--report"]);
    assert_eq!(workspace.read("app.ns"), "incase (a) { b(\"if\"); }\n");
}

#[test]
fn analyze_clean_removes_only_reports() {
    let workspace = Workspace::new();
    workspace.write("src/main.ns", "terminal.log(1);");
    workspace.succeed(&["analyze", "src", "--output", "src", "--format", "json"]);
    assert_eq!(workspace.files("src").len(), 2);
    workspace.succeed(&["analyze-clean", "--reports-dir", "src", "--force"]);
    assert_eq!(workspace.files("src"), ["main.ns"]);
}

#[test]
fn analyze_enforces_budgets() {
    let workspace = Workspace::new();
    workspace.write("src/main.ns", "terminal.log(\"a long enough line\");");
    workspace.succeed(&["analyze", "src", "--bundle-size-limit", "1000"]);
    let error = workspace.fail(&["analyze", "src", "--bundle-size-limit", "10"]);
    assert!(error.contains("exceeds the limit"));
}

#[test]
fn init_creates_a_working_project() {
    let workspace = Workspace::new();
    workspace.succeed(&["init", "my-app"]);
    let project = workspace.root.join("my-app");
    let nsc = |arguments: &[&str]| {
        let output = workspace
            .command(arguments)
            .current_dir(&project)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        stdout(&output)
    };
    assert_eq!(nsc(&["run", "src/main.ns"]), "Hello, NullScript!\n");
    nsc(&["config", "--validate"]);
    nsc(&["build"]);
    let output = Command::new("node")
        .arg("dist/main.js")
        .current_dir(&project)
        .output()
        .unwrap();
    assert_eq!(stdout(&output), "Hello, NullScript!\n");
    nsc(&["build", "src", "--outDir", "dist/test/src"]);
    nsc(&["build", "tests", "--outDir", "dist/test/tests"]);
    let output = Command::new("node")
        .args(["--test", "dist/test/tests/greet.test.js"])
        .current_dir(&project)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", stdout(&output));
}

#[test]
fn init_keeps_existing_files() {
    let workspace = Workspace::new();
    workspace.write("package.json", "keep");
    workspace.fail(&["init"]);
    workspace.succeed(&["init", "--force"]);
    assert_eq!(workspace.read("package.json"), "keep");
    assert!(workspace.exists("src/main.ns"));
}

#[test]
fn complete_handles_multibyte_text() {
    let workspace = Workspace::new();
    workspace.write("main.ns", "terminal.log(\"héé\");\nlet x = 1;");
    workspace.succeed(&["complete", "main.ns", "--line", "2", "--column", "11"]);
    workspace.write("next.ns", "/* é */ terminal.err");
    let output = workspace.succeed(&["complete", "next.ns", "--line", "1", "--column", "21"]);
    assert!(output.contains("terminal.error"));
    assert!(!output.contains("terminal.log"));
}

#[test]
fn keywords_filters_by_category() {
    let workspace = Workspace::new();
    let output = workspace.succeed(&["keywords", "--category", "boolean values"]);
    assert!(output.contains("truthy"));
    assert!(!output.contains("incase"));
    workspace.fail(&["keywords", "--category", "nope"]);
}

#[test]
fn debug_rejects_lines_without_statements() {
    let workspace = Workspace::new();
    workspace.write("main.ns", "let a = 1;\n\nterminal.log(a);");
    let error = workspace.fail(&["debug", "main.ns", "--breakpoint", "2"]);
    assert!(error.contains("No statement starts on line 2"));
    assert_eq!(workspace.files("."), ["main.ns"]);
}

#[test]
fn debug_records_profiles() {
    let workspace = Workspace::new();
    workspace.write("main.ns", "terminal.log(1);");
    workspace.succeed(&["debug", "main.ns", "--profile"]);
    assert!(workspace
        .files("reports")
        .iter()
        .all(|name| name.ends_with(".cpuprofile")));
}

#[test]
fn dev_rebuilds_the_latest_save() {
    let workspace = Workspace::new();
    workspace.write("src/nested/main.ns", "terminal.log(0);");
    let mut child = workspace
        .command(&["dev", "src"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let target = "dist/nested/main.js";
    let settles = |expected: &dyn Fn() -> bool| {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            if expected() {
                return true;
            }
            sleep(Duration::from_millis(25));
        }
        false
    };
    let started = settles(&|| workspace.exists(target));
    sleep(Duration::from_millis(300));
    for value in 1..=5 {
        workspace.write("src/nested/main.ns", &format!("terminal.log({value});"));
        sleep(Duration::from_millis(20));
    }
    let rebuilt =
        settles(&|| workspace.exists(target) && workspace.read(target) == "console.log(5);");
    std::fs::remove_file(workspace.root.join("src/nested/main.ns")).unwrap();
    let removed = settles(&|| !workspace.exists(target));
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(
        started && rebuilt && removed,
        "{started} {rebuilt} {removed}"
    );
}

#[test]
fn upgrade_rewrites_old_files_in_place() {
    let workspace = Workspace::new();
    workspace.write(
        "src/old.ns",
        "// yes\nfixed a = yes;\nwhatever (a) speak.say(\"no\");\n",
    );
    workspace.write("src/new.ns", "constant a = truthy;\n");
    workspace.fail(&["upgrade", "src", "--check"]);
    assert!(workspace.read("src/old.ns").contains("fixed"));
    assert!(workspace.fail(&["build", "src"]).contains("nsc upgrade"));
    workspace.succeed(&["upgrade", "src"]);
    let expected = "// yes\nconstant a = truthy;\nincase (a) terminal.log(\"no\");\n";
    assert_eq!(workspace.read("src/old.ns"), expected);
    assert_eq!(workspace.read("src/new.ns"), "constant a = truthy;\n");
    workspace.succeed(&["upgrade", "src", "--check"]);
}

#[test]
fn upgrade_changes_nothing_when_any_file_conflicts() {
    let workspace = Workspace::new();
    workspace.write("a.ns", "fixed a = 1;");
    workspace.write("b.ns", "fixed truthy = 1;");
    assert!(workspace.fail(&["upgrade", "."]).contains("b.ns:1:7"));
    assert_eq!(workspace.read("a.ns"), "fixed a = 1;");
}

#[test]
fn check_reports_errors_across_files() {
    let workspace = Workspace::new();
    workspace.write("lib.ns", "exporting constant formatName = 1;");
    workspace.write(
        "main.ns",
        "importing { formatNam } from \"./lib.ns\";\nimporting \"./libb.ns\";\nterminal.log(formatNam);",
    );
    let output = workspace.nsc(&["check", ".", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let problems = &report[0]["problems"];
    assert_eq!(problems[0]["code"], "missing-export");
    assert_eq!(problems[0]["help"], "Did you mean 'formatName'?");
    assert_eq!(problems[1]["code"], "missing-file");
    assert_eq!(problems[1]["help"], "Did you mean 'lib.ns'?");
}

#[test]
fn check_fails_on_warnings_only_when_strict() {
    let workspace = Workspace::new();
    workspace.write("a.ns", "terminal.log(mising);");
    assert!(workspace.nsc(&["check", "a.ns"]).status.success());
    assert!(!workspace
        .nsc(&["check", "a.ns", "--strict"])
        .status
        .success());
}

#[test]
fn run_stops_before_a_known_mistake() {
    let workspace = Workspace::new();
    workspace.write(
        "a.ns",
        "terminal.log(\"started\");\nconstant a = 1;\na = 2;",
    );
    let output = workspace.nsc(&["run", "a.ns"]);
    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("because it is a constant"));
}

#[test]
fn test_runs_the_tests_of_a_new_project() {
    let workspace = Workspace::new();
    workspace.succeed(&["init", "--force"]);
    assert!(workspace.succeed(&["test"]).contains("greets by name"));
    workspace.write("src/greet.ns", "exporting func greet() { return \"\"; }");
    assert!(!workspace.nsc(&["test"]).status.success());
}
