<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="public/wordmark-dark.png">
    <img src="public/wordmark-light.png" alt="NullScript" width="300" height="64">
  </picture>
</h1>

**JavaScript's closest cousin.**<br>
A parody language you can already read, with a fast, real compiler written in Rust.

[![npm](https://img.shields.io/npm/v/nullscript?color=f2c71f&labelColor=1f1a00)](https://www.npmjs.com/package/nullscript)
[![CI](https://img.shields.io/github/actions/workflow/status/nullscript-lang/nullscript/ci.yml?branch=main&label=tests&labelColor=1f1a00)](https://github.com/nullscript-lang/nullscript/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-f2c71f?labelColor=1f1a00)](LICENSE)

[Documentation](https://nullscript.js.org) · [Playground](https://nullscript.js.org/playground) · [Keywords](https://nullscript.js.org/reference/keywords) · [VS Code extension](https://marketplace.visualstudio.com/items?itemName=nullscript-lang.nullscript-intelligence)

</div>

```js
asyncly func loadUser(id) {
  trythis {
    constant response = awaiting fetch(`/api/users/${id}`);
    incase (not response.ok) throwout anew Error("No such user");
    return awaiting response.json();
  } catchit (error) {
    terminal.error(error.message);
  }
}
```

Most keywords contain the JavaScript word they replace, or its beginning: `constant` is `const`, `asyncly` is `async`, `func` is `function`. Built-in names such as `Map` and `fetch` do not change.

## Quick start

You need [Node.js](https://nodejs.org) 18 or higher on macOS, Linux, or Windows.

```bash
npm install -g nullscript
nsc init my-app
cd my-app
nsc run src/main.ns
```

To look around first, open the [playground](https://nullscript.js.org/playground). It runs in your browser.

## Why it is fun to use

| | |
| --- | --- |
| **Reads like JavaScript** | If you know JavaScript, you know NullScript. Every npm package and built-in works |
| **Errors in plain words** | More than 20 checks tell you what is wrong and what to write instead |
| **Fast** | Checks 26 MB of code in 0.18 seconds |
| **Clean output** | Plain JavaScript with the same line numbers and no runtime library |
| **Easy way in and out** | `nsc convert` turns JavaScript into NullScript. `nsc build` turns it back |
| **A real editor** | Types, documentation, completion, and live errors in VS Code |

<img src="public/editor.png" alt="VS Code showing a NullScript error: You cannot change 'limit', because it is a constant. If it should change, declare it with 'let' on line 3." width="800">

## Commands

| Command | What it does |
| --- | --- |
| `nsc init my-app` | Create a project |
| `nsc run src/main.ns` | Run a file |
| `nsc check src/` | Find mistakes without writing files |
| `nsc test` | Run the tests |
| `nsc dev src/` | Rebuild on every change |
| `nsc build src/` | Compile to `dist/` |
| `nsc convert app.js` | Turn JavaScript into NullScript |
| `nsc upgrade src/` | Update NullScript 2 files |

The [command line guide](https://nullscript.js.org/cli/usage) lists every option.

## Speed

| Task | Time |
| --- | --- |
| Check 2,684 files (26 MB) | 0.18 s |
| Check the same code as JavaScript with ESLint's recommended rules | 8.2 s |
| Check and compile all of them | 0.28 s |
| Check one small file | 3 ms |

Measured on an 8-core Apple silicon Mac with published npm packages converted to NullScript. Starting `nsc` through npm adds about 70 ms to each command.

Your program runs at the speed of JavaScript, because that is what it becomes. `nsc run` uses [Bun](https://bun.com) when version 1.5 or newer is installed, which starts small programs about 60 ms sooner than Node.js.

## Coming from version 2

Version 3 has new keywords. `nsc upgrade src/` rewrites your files. See the [upgrade guide](https://nullscript.js.org/guide/upgrade).

## Contribute

Read [CONTRIBUTING.md](CONTRIBUTING.md), or [report a bug](https://github.com/nullscript-lang/nullscript/issues).

[MIT license](LICENSE)
