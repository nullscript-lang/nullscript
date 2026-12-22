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

```bash
npm install -g nullscript
```

You need Node.js 18 or higher. macOS, Linux, and Windows are supported.

## Use

```bash
nsc init my-app       # Create a project
nsc run src/main.ns   # Run a file
nsc build src/        # Compile to dist/
nsc dev src/          # Rebuild on every change
nsc convert app.js    # Turn JavaScript into NullScript
nsc upgrade src/      # Update NullScript 2 files
```

The output is plain JavaScript with the same line numbers and no runtime library. Strings, comments, and property names are never changed.

## Speed

| Task | Time |
| --- | --- |
| Compile 2,684 files (26 MB) | 0.14 s |
| Compile on one core | 92 MB per second |
| Extra start-up time of `nsc run` over `node` | 3 ms |

Measured on an 8-core Apple silicon Mac with published npm packages converted to NullScript. Installing through npm adds the start-up time of Node.js, about 70 ms, to every command. `cargo install --git https://github.com/nullscript-lang/nullscript` avoids it.

Your program runs at the speed of JavaScript, because that is what it becomes.

## Contribute

Read [CONTRIBUTING.md](CONTRIBUTING.md), or [report a bug](https://github.com/nullscript-lang/nullscript/issues).

[MIT license](LICENSE)
