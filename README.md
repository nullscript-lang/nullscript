<div align="center">
  <img src="public/logo.png" alt="NullScript Logo" width="128" height="128">
  <h1 align="center">
    <a href="https://github.com/nullscript-lang/nullscript">NullScript</a>
  </h1>

  <p align="center">
    <strong>JavaScript with Attitude</strong> - A parody language with a real compiler. Every keyword is a cousin of the JavaScript word it replaces
  </p>

  <p align="center">
    <a href="https://github.com/nullscript-lang/nullscript/releases">
      <img src="https://img.shields.io/github/v/release/nullscript-lang/nullscript?style=flat-square" alt="Latest Release">
    </a>
    <a href="https://github.com/nullscript-lang/nullscript/blob/main/LICENSE">
      <img src="https://img.shields.io/github/license/nullscript-lang/nullscript?style=flat-square" alt="License">
    </a>
    <a href="https://npmjs.com/package/nullscript">
      <img src="https://img.shields.io/npm/v/nullscript?style=flat-square" alt="NPM Version">
    </a>
  </p>

  <p align="center">
    <a href="https://nullscript.js.org">Documentation</a>
    ·
    <a href="https://nullscript.js.org/examples/basic.html">Examples</a>
    ·
    <a href="https://nullscript.js.org/reference/keywords.html">Keywords</a>
    ·
    <a href="https://github.com/nullscript-lang/nullscript/issues">Report Bug</a>
    ·
    <a href="https://github.com/nullscript-lang/nullscript/discussions">Discuss</a>
  </p>
</div>

```nullscript
asyncly func loadUser(id) {
  trythis {
    constant response = awaiting fetch(`/api/users/${id}`);
    incase (not response.ok) throwout anew Error("No such user");
    return awaiting response.json();
  } catchit (error) {
    terminal.error(error.message);
    return null;
  }
}
```

If you can read JavaScript, you can read this. `func` is `function`, `constant` is `const`, `trythis` is `try`, and `awaiting` is `await`.

## Features

- **Guessable keywords.** Each word shares its root with the JavaScript word. Built-in names such as `Map`, `Date`, and `fetch` do not change.
- **Plain JavaScript output.** Same line numbers, no runtime library.
- **Safe translation.** Strings, comments, regular expressions, and property names are never changed.
- **Helpful errors.** Every mistake is listed with its line, column, and the right keyword.
- **Conversion both ways.** `nsc convert` turns JavaScript into NullScript and checks that nothing changed.

## Install

```bash
npm install -g nullscript
```

Prebuilt binaries are included for macOS and Linux (x64 and arm64) and Windows (x64).

## Use

```bash
nsc init my-app          # Create a project
nsc run src/main.ns      # Run a file
nsc build src/           # Compile to dist/
nsc dev src/             # Rebuild on every change
nsc convert app.js       # Turn JavaScript into NullScript
nsc upgrade src/         # Update NullScript 2 files
nsc keywords             # List every keyword
```

Read the [documentation](https://nullscript.js.org) for guides and the full reference.

## License

[MIT](LICENSE)
