<img src="public/logo.png" alt="" width="72" height="72">

# NullScript

JavaScript's closest cousin. A parody language you can already read, with a fast, real compiler written in Rust.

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

Each keyword contains the JavaScript word it replaces, or its beginning: `constant` is `const`, `asyncly` is `async`, `func` is `function`. Built-in names such as `Map` and `fetch` do not change.

[Documentation](https://nullscript.js.org) · [Playground](https://nullscript.js.org/playground) · [Keywords](https://nullscript.js.org/reference/keywords)

## Install

macOS and Linux:

```bash
curl -fsSL https://nullscript.js.org/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://nullscript.js.org/install.ps1 | iex
```

This installs `nsc` and a fast runtime for your programs. You do not need Node.js. [Other ways to install](https://nullscript.js.org/guide/installation), including npm and single files to download.

## Use

```bash
nsc init my-app       # Create a project
nsc run src/main.ns   # Run a file
nsc check src/        # Find mistakes
nsc test              # Run the tests
nsc add chalk         # Add an npm package
nsc build src/        # Compile to dist/
nsc dev src/          # Rebuild on every change
nsc convert app.js    # Turn JavaScript into NullScript
nsc upgrade src/      # Update NullScript 2 files
```

The output is plain JavaScript with the same line numbers and no runtime library. Strings, comments, and property names are never changed.

## Friendly errors

Every file is checked against the full JavaScript grammar and more than 20 rules for common mistakes:

```
❌ You cannot change 'limit', because it is a constant.
   src/main.ns:3:1 (constant-changed)
   3 │ limit = 4;
     │ ^^^^^
   Try: If it should change, declare it with 'let' on line 1.
```

The [VS Code extension](https://marketplace.visualstudio.com/items?itemName=nullscript-lang.nullscript-intelligence) shows them while you type and explains every element on hover.

## Speed

| Task | Time |
| --- | --- |
| Check 2,684 files (26 MB) | 0.18 s |
| Check the same code as JavaScript with ESLint's recommended rules | 8.2 s |
| Check and compile all of them | 0.28 s |
| Check one small file | 3 ms |
| Run a small program with `nsc run` | 15 ms |
| Run the same program as JavaScript with Node.js | 75 ms |

Measured on an 8-core Apple silicon Mac with published npm packages converted to NullScript. `nsc run` starts faster because it uses [Bun](https://bun.com). After the start, your program runs at the speed of JavaScript, because that is what it becomes.

## Contribute

Read [CONTRIBUTING.md](CONTRIBUTING.md), or [report a bug](https://github.com/nullscript-lang/nullscript/issues).

[MIT license](LICENSE)
