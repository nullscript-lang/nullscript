# Contributing to NullScript 🎭

Thank you for your interest in contributing to NullScript! We welcome contributions from the community and appreciate your help in making NullScript better.

## 🤝 How to Contribute

### Types of Contributions

We welcome various types of contributions:

- **Bug Reports**: Found a bug? Let us know!
- **Feature Requests**: Have an idea for a new feature?
- **Code Contributions**: Fix bugs, add features, improve documentation
- **Documentation**: Improve README, add examples, write guides
- **Testing**: Test the transpiler with different scenarios
- **Examples**: Create interesting example programs

### Getting Started

1. **Fork the repository**
2. **Clone your fork**:
   ```bash
   git clone https://github.com/nullscript-lang/nullscript.git
   cd nullscript
   ```
3. **Install [Rust](https://rustup.rs) 1.98 or higher and [Node.js](https://nodejs.org) 22 or higher**
4. **Build the project**:
   ```bash
   npm run build
   ```

### Development Workflow

1. **Create a feature branch**:
   ```bash
   git checkout -b feature/your-feature-name
   ```
2. **Make your changes**
3. **Test your changes**:
   ```bash
   npm test
   npm run lint
   ```
4. **Commit your changes**:
   ```bash
   git commit -m "feat: add new keyword alias"
   ```
5. **Push to your fork**:
   ```bash
   git push origin feature/your-feature-name
   ```
6. **Create a Pull Request**

## 🐛 Bug Reports

When reporting bugs, please include:

- **Description**: What happened?
- **Steps to reproduce**: How can we reproduce this?
- **Expected behavior**: What should happen?
- **Actual behavior**: What actually happened?
- **Environment**: OS, Node.js version, NullScript version
- **Example code**: Minimal code that reproduces the issue

## 💡 Feature Requests

When requesting features, please include:

- **Description**: What feature would you like?
- **Use case**: Why is this feature needed?
- **Proposed implementation**: How should it work?
- **Examples**: Show how it would be used

## 📝 Code Style

### Rust

- Format with `cargo fmt` and keep `cargo clippy` free of warnings
- Prefer clear names and small functions over comments
- Return errors with `NullScriptError`; do not call `std::process::exit` outside `main`

### Project Structure

| Path | Purpose |
| --- | --- |
| `src/language/keywords.rs` | The keyword table, the single source of truth |
| `src/compiler/reader.rs` | Splits source into tokens and gives each one a role |
| `src/compiler/scope.rs` | Finds shadowed names and reports misuse |
| `src/compiler/emit.rs` | Writes JavaScript and source map positions |
| `src/compiler/convert.rs` | Converts JavaScript to NullScript |
| `src/validation/messages.rs` | Turns syntax errors into plain NullScript wording |
| `src/validation/rules.rs` | Finds likely mistakes in correct syntax |
| `src/project` | Finds files and builds projects |
| `src/cli/runtime.rs` | Runs programs with Bun or Node.js |
| `src/cli/commands` | One file per `nsc` command |
| `examples/npm_package.rs` | Builds the npm package, including the small launcher that npm needs |

### Commit Messages

Follow the [Conventional Commits](https://www.conventionalcommits.org/) format:

```
type(scope): description

[optional body]

[optional footer]
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

### Pull Request Guidelines

- **Title**: Clear, descriptive title
- **Description**: Explain what the PR does and why
- **Tests**: Include tests for new features
- **Documentation**: Update docs if needed
- **Examples**: Add examples for new features

## 🧪 Testing

### Running Tests

```bash
npm test
```

### Adding Tests

- **Language changes**: add a case to `compiles!` or `rejects!` in `src/compiler/tests.rs`
- **Validation changes**: add a case to `src/validation/tests.rs`
- **Command changes**: add a test to `tests/cli.rs`
- **Sample programs**: add a `.ns` file to `tests/`; every sample must compile to valid JavaScript

JavaScript files are ignored by Git. `examples/npm_package.rs` writes the ones that npm needs.

### Changing Keywords

1. Edit `src/language/keywords.rs`
2. Run `npm run build` and `nsc keywords --format json` to update `test/fixtures/keywords.json` in the VS Code extension
3. Run `npm run update:compiler` in the documentation project to update the playground

## 📚 Documentation

### Documentation Standards

- **README.md**: Main project documentation
- **Website**: Guides and references live in the documentation repository

### Adding Documentation

- Update README.md for new features
- Update the language reference if adding new keywords

## 🎯 Project Goals

### NullScript Philosophy

- **Fun but functional**: Playful syntax that actually works
- **Predictable output**: Only keywords change; everything else is left alone
- **Educational**: Help people understand transpilers
- **Production ready**: Actually usable in real projects

### Guidelines for Contributions

- **Maintain compatibility**: Don't change what existing programs mean
- **Keep it fun**: New keywords should be playful but clear
- **Document everything**: New features need documentation
- **Test thoroughly**: Ensure everything works correctly

## 🚀 Release Process

### Versioning

We follow [Semantic Versioning](https://semver.org/):

- **Major**: Breaking changes
- **Minor**: New features (backward compatible)
- **Patch**: Bug fixes (backward compatible)

### Release Checklist

Before releasing:

- [ ] All tests pass
- [ ] Documentation is updated
- [ ] Examples work correctly
- [ ] Version is updated in package.json
- [ ] CHANGELOG.md is updated
- [ ] Build is successful

## 📞 Getting Help

### Questions?

- **GitHub Issues**: For bugs and feature requests
- **GitHub Discussions**: For questions and general discussion
- **Documentation**: Check the README and examples first

### Community Guidelines

- **Be respectful**: Treat everyone with respect
- **Be helpful**: Help others learn and contribute
- **Be patient**: Everyone learns at their own pace
- **Have fun**: Remember, NullScript is about having fun with code!

## 🎉 Recognition

Contributors will be recognized in:

- **README.md**: List of contributors
- **Release notes**: Credit for contributions
- **GitHub**: Contributor statistics

---

Thank you for contributing to NullScript! 🎭

**Let's make programming fun together!** ❤️

## Releasing

1. Change the version in `Cargo.toml` and `package.json`, and add a dated entry such as `## [1.2.3] - 2027-01-31` to `CHANGELOG.md`.
2. Merge to `main`. When the tests pass, the Release workflow builds the programs for every system, then creates the tag and the GitHub release.
3. Run `npm publish`. It downloads those programs from the release and publishes the complete package.
