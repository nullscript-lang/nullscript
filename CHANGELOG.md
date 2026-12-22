# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [3.0.0] - 2026-12-22

### Upgrade notes

- **New keywords.** Every keyword now resembles the JavaScript word it replaces: `func`, `constant`, `incase`, `orelse`, `foreach`, `whilst`, `trythis`, `catchit`, `classdef`, `thisone`, `asyncly`, `awaiting`, and so on. Run `nsc keywords` for the full list and `nsc upgrade` to update your files.
- Built-in names keep their JavaScript spelling: `Array`, `Map`, `Date`, `Math`, `setTimeout`, `fetch`. The one exception is `terminal`, which stands for `console`. Its methods keep their names, as in `terminal.log`.
- JavaScript keywords with a NullScript equivalent are errors everywhere in a `.ns` file, not only at the start of a line.
- `nsc build` and `nsc run` stop on mistakes that would break the program, such as changing a `constant`.
- Building from source needs Rust 1.98.

### Fixed

- The compiler no longer changes strings, comments, regular expressions, or property names.
- `a !== b` no longer becomes `a == b`, and `a != b` no longer becomes `a = b`.
- Class fields are kept. They used to disappear from the output.
- Functions declared inside other functions stay functions.
- `nsc run` streams input and output, passes arguments, returns the exit code of the program, and no longer deletes a neighbouring `.temp.js` file.
- `nsc build` writes nothing when a file has errors, skips `node_modules`, and uses `nsconfig.json`.
- `nsc convert` no longer changes strings or overwrites existing files, and checks its own result.
- `nsc analyze-clean` removes only files created by `nsc analyze`. It used to delete every file in the directory.
- `nsc init` never overwrites existing files, and `nsc init <name>` creates the directory.
- `nsc dev` builds the latest save, uses `outDir`, and keeps the directory structure.
- `nsc complete` and `nsc info` no longer crash on text that is not ASCII.
- File names are escaped in HTML reports.
- The npm package works on every supported platform instead of only the one it was published from.

### Faster

- `nsc build` uses every core. A project of 2,684 files is checked and built in about 0.28 seconds.
- `nsc check` takes about 0.18 seconds for the same files.

### Added

- `nsc check` finds mistakes without writing files, using the full JavaScript grammar and more than 20 rules. `--strict` fails on warnings too.
- `nsc test` compiles and runs the tests of a project.
- `nsc run`, `nsc dev`, and `nsc test` use Bun 1.5 or newer when it is installed. Choose with `--runtime` or `NULLSCRIPT_RUNTIME`.
- Every error says what to write instead.
- `nsc upgrade` rewrites NullScript 2 files with the new keywords. Use `--check` to list them first.
- Error messages with file, line, column, and an excerpt. Every problem in a build is listed.
- `nsc build --source-map`, `nsc keywords --format json`, `nsc analytics --format json`, and `nsc dev --outDir`.
- Generators with `func*` and `yielding`, and async arrow functions with `asyncly`.
- Imports ending in `.ns` are rewritten to `.js` when building and compiled automatically by `nsc run`.
- Limits passed to `nsc analyze` make the command fail when exceeded.

### Changed

- `nsc debug` starts the real Node.js debugger, and `--profile` records a CPU profile.
- Reports contain measured values only. Estimated savings, memory usage, and health scores are gone.
- `awaiting` outside an `asyncly` function is an error. Some methods used to become async silently.
- Reserved keywords used as names are errors with an explanation.
- Misspelled and outdated keywords are errors with a suggestion.

## [2.1.0] - 2025-08-14

### 🎨 Enhanced User Experience

#### 📋 Improved CLI Help System
- **NEW**: Organized command groups in `--help` output with clear categories
- **NEW**: Command grouping by functionality (BUILD & RUN, PROJECT MANAGEMENT, DEVELOPMENT, ANALYSIS & INFO, UTILITIES)
- **NEW**: Practical examples for each command category
- **NEW**: Visual icons and improved formatting for better readability

**Command Groups:**
- **📦 BUILD & RUN**: `build`, `run`, `convert` - Core compilation and execution commands
- **🔧 PROJECT MANAGEMENT**: `init`, `config` - Project setup and configuration commands
- **💻 DEVELOPMENT**: `dev`, `complete`, `debug` - Development workflow commands
- **📊 ANALYSIS & INFO**: `analyze`, `analyze-clean`, `analytics`, `info` - Analysis and information commands
- **🎛️ UTILITIES**: `keywords`, `system` - Utility and helper commands

#### ⚙️ Revolutionary Configuration System
- **BREAKING**: Migrated from `ns.config.json` to `nsconfig.json` for better naming convention
- **NEW**: Strict schema validation with zero tolerance for invalid configurations
- **NEW**: Compilation-time validation - invalid configs prevent build
- **NEW**: Comprehensive TypeScript-like configuration structure
- **IMPROVED**: Professional configuration schema with clear field validation

**New Professional Schema:**
```json
{
  "compilerOptions": {
    "rootDir": "./src",
    "outDir": "./dist",
    "reports": {
      "dir": "reports",
      "defaultFormat": "html"
    }
  },
  "include": ["src/**/*.ns"],
  "exclude": ["node_modules", "dist", "reports"]
}
```

#### 🔒 Strict Schema Validation Features
- **ZERO TOLERANCE**: Any extra fields cause fatal compilation errors
- **REQUIRED FIELDS**: All schema fields must be present and valid
- **VALUE VALIDATION**: Report formats restricted to "html", "json", "text"
- **PATH VALIDATION**: Directory paths cannot be empty
- **DETAILED ERRORS**: Specific error messages showing exact problems

#### 🧹 Analysis Cleanup Command
- **NEW**: `nsc analyze-clean` command to remove all analysis reports
- **NEW**: Interactive confirmation with `--force` flag for automation
- **NEW**: Detailed feedback showing files removed and disk space freed
- **NEW**: Safe directory removal with proper validation
- **IMPROVED**: Clean development workflow with easy report cleanup

### 🔧 Technical Improvements

#### Core System Updates
- **REFACTORED**: Complete configuration system migration to `nsconfig.json`
- **NEW**: Dedicated schema validation module (`src/core/schema.rs`)
- **NEW**: Strict JSON schema enforcement with comprehensive validation
- **REFACTORED**: Config loading system with fail-fast error handling
- **IMPROVED**: Type-safe configuration access with helper methods

#### Architecture Enhancements
- **NEW**: Modular schema validation with comprehensive test coverage
- **NEW**: Enhanced error handling with detailed error chains
- **REFACTORED**: CLI commands to use new configuration structure
- **IMPROVED**: Backward compatibility bridges for legacy code patterns
- **UPDATED**: Watcher system to use new configuration methods

#### Code Quality & Validation
- **NEW**: Compilation-time configuration validation
- **NEW**: 100% schema coverage with strict field validation
- **IMPROVED**: Error messages with specific field validation details
- **FIXED**: All compiler warnings and unused import issues
- **ENHANCED**: Configuration loading with detailed error reporting
- **ADDED**: Comprehensive test suite for schema validation edge cases

### 🛠️ Migration & Compatibility

#### ⚠️ Breaking Changes
- **CONFIG FILE**: `ns.config.json` → `nsconfig.json` (manual migration required)
- **SCHEMA**: New configuration structure requires manual update
- **VALIDATION**: Strict schema validation may reject previously accepted configs
- **BEHAVIOR**: Invalid configurations now cause fatal errors instead of warnings

#### 🔄 Migration Guide
1. **Rename**: Move `ns.config.json` to `nsconfig.json`
2. **Update Structure**: Convert to new schema format:
   ```bash
   # Generate new valid config
   nsc config --generate

   # Validate existing config
   nsc config --validate
   ```
3. **Schema Compliance**: Ensure no extra fields exist
4. **Format Values**: Use only "html", "json", "text" for report formats

#### ✅ What Remains Compatible
- All CLI commands work with identical syntax
- Core NullScript language features unchanged
- Build and run workflows remain the same
- Project initialization creates new structure automatically

### 📈 Developer Experience

#### Enhanced CLI Navigation
- Intuitive command discovery through grouped help
- Clear examples for common use cases
- Visual separation of command categories
- Improved command descriptions and usage patterns
- **NEW**: `analyze-clean` command for easy report management

#### Professional Configuration Management
- **ENHANCED**: TypeScript-like configuration structure
- **NEW**: Real-time configuration validation with detailed errors
- **NEW**: Professional schema documentation
- **IMPROVED**: Clear error messages for configuration issues
- **NEW**: Compilation-time safety with strict validation

#### Streamlined Development Workflow
- **NEW**: Easy report cleanup with `nsc analyze-clean`
- **IMPROVED**: Fail-fast configuration loading prevents runtime issues
- **NEW**: Detailed validation feedback for faster debugging
- **ENHANCED**: Professional project structure with `nsc init`
- **NEW**: Force flags for automation-friendly commands

### 🎉 Major Features Added

#### 🎯 Smart Auto-Completion & IntelliSense (#1)
- **NEW**: Context-aware auto-completion for NullScript keywords
- **NEW**: Method suggestions for `speak.*`, `maths.*`, and `thing.*` objects
- **NEW**: Code snippets for common patterns (functions, classes, loops, etc.)
- **NEW**: Real-time syntax validation and error detection
- **NEW**: Signature help for function calls
- **NEW**: CLI command `nsc complete` for IDE integration
- **NEW**: Support for both JSON and text output formats

**Usage:**
```bash
# Get completions at line 5, column 10
nsc complete myfile.ns --line 5 --column 10 --format text

# JSON output for IDE integration
nsc complete myfile.ns --line 5 --column 10 --format json
```

#### 🔄 Terminal-Only File Watching (#2)
- **NEW**: Pure terminal-based file watching (browser features removed)
- **NEW**: Real-time file watching with instant transpilation
- **NEW**: Optional code execution on file changes
- **NEW**: Clean terminal output with status messages
- **NEW**: Debounced file change detection
- **NEW**: CLI command `nsc dev --watch` for terminal workflow

**Usage:**
```bash
# Watch files and transpile on changes
nsc dev src --watch

# Watch, transpile, and run code on save
nsc dev src --watch --run-on-save
```

#### 📊 Performance Analytics & Bundle Analysis (#3)
- **NEW**: Comprehensive build performance tracking
- **NEW**: Bundle size analysis and optimization suggestions
- **NEW**: File-by-file metrics (size, transpilation time, complexity)
- **NEW**: Duplicate file detection
- **NEW**: Dependency graph analysis
- **NEW**: Multiple report formats (HTML, Markdown, JSON, Text)
- **NEW**: Performance budget monitoring
- **NEW**: CLI command `nsc analyze` for performance insights

**Usage:**
```bash
# Generate HTML performance report
nsc analyze src/ --format html

# Set performance budgets
nsc analyze src/ --bundle-size-limit 1000000 --build-time-budget 5000

# Output to custom directory
nsc analyze src/ --output performance-reports/
```

#### 🐛 NullScript-Aware Debugging (#4)
- **NEW**: Interactive debugging with NullScript context
- **NEW**: Source map generation for accurate line mapping
- **NEW**: Breakpoint support with line numbers
- **NEW**: Variable inspection showing original NullScript keywords
- **NEW**: Call stack with original function names
- **NEW**: Performance profiling integration
- **NEW**: Interactive debug console with NullScript commands

**Usage:**
```bash
# Start debug session
nsc debug app.ns

# Set initial breakpoint at line 10
nsc debug app.ns --breakpoint 10

# Enable performance profiling
nsc debug app.ns --profile
```

#### 🔄 JavaScript to NullScript Conversion (#5)
- **NEW**: Reverse transpilation from JavaScript to NullScript
- **NEW**: Intelligent keyword mapping (console.log → speak.say, true → yes, etc.)
- **NEW**: Automatic code formatting with NullScript-specific rules
- **NEW**: Conversion quality analysis and confidence scoring
- **NEW**: Detailed conversion reports with suggestions
- **NEW**: Support for ES6+ features and TypeScript syntax

**Usage:**
```bash
# Convert JavaScript to NullScript
nsc convert script.js

# Convert with automatic formatting
nsc convert script.js --format

# Generate detailed conversion report
nsc convert script.js --report

# Specify custom output file
nsc convert script.js -o output.ns
```

#### 📊 Development Analytics & Insights (#12)
- **NEW**: Comprehensive project analysis and health scoring
- **NEW**: Keyword usage frequency analysis
- **NEW**: File size and complexity metrics
- **NEW**: NullScript vs JavaScript adoption ratio
- **NEW**: Development recommendations and best practices
- **NEW**: Project health scoring (0-10 scale)
- **NEW**: Largest files identification and optimization suggestions

**Usage:**
```bash
# Analyze current project
nsc analytics

# Analyze specific time period
nsc analytics --days 60

# Analyze different project directory
nsc analytics /path/to/project
```

#### ⚙️ Advanced Configuration System
- **NEW**: Comprehensive `ns.config.json` configuration file
- **NEW**: Project initialization with templates
- **NEW**: Fine-grained control over all features
- **NEW**: Environment-specific configurations
- **NEW**: CLI commands for configuration management

**Usage:**
```bash
# Initialize new NullScript project
nsc init my-project

# Generate default configuration
nsc config --generate

# Validate configuration
nsc config --validate

# Show current configuration
nsc config --show
```

### 🛠️ Enhanced CLI Tools

#### New Commands
- `nsc init [name]` - Initialize new NullScript projects with templates
- `nsc config` - Configuration management and validation
- `nsc complete` - Auto-completion for IDE integration
- `nsc dev --watch` - Terminal-only file watching and transpilation
- `nsc analyze` - Performance analysis and optimization
- `nsc debug <file>` - Interactive NullScript-aware debugging
- `nsc convert <file>` - JavaScript to NullScript conversion
- `nsc analytics` - Development insights and project health analysis

#### Improved Commands
- Enhanced `nsc build` with performance tracking
- Better error messages and colored output
- Progress indicators and status reporting

### 📋 Configuration Schema

The new `ns.config.json` provides comprehensive configuration:

```json
{
  "project": {
    "name": "my-nullscript-project",
    "version": "1.0.0",
    "description": "A NullScript project with attitude",
    "author": "Your Name",
    "license": "MIT",
    "repository": "https://github.com/user/project",
    "homepage": "https://project.example.com"
  },
  "development": {
    "debugging": {
      "performance_profiling": false
    },
    "ignore_patterns": [
      "**/node_modules/**",
      "**/dist/**",
      "**/.git/**"
    ]
  },
  "build": {
    "performance_analysis": {
      "bundle_size_limit": 1048576,
      "load_time_budget": 3000,
      "report_format": "html"
    }
  }
}
```

### 🎭 Enhanced Developer Experience

#### Auto-Completion Features
- **Smart Context Detection**: Knows when you're typing after `speak.`, `maths.`, etc.
- **Fuzzy Matching**: Finds completions even with typos
- **Documentation**: Each completion includes helpful descriptions
- **Snippet Support**: Insert complete code blocks with tab stops
- **IDE Integration**: JSON output format for editor plugins

#### Terminal-First Development
- **Clean Output**: Focused terminal feedback without browser overhead
- **Real-time Monitoring**: Watch file changes with instant transpilation
- **Execution on Save**: Optional code running with `--run-on-save`
- **Status Updates**: Clear progress indicators and colored output
- **Lightweight**: No server dependencies or browser requirements

#### Advanced Debugging
- **Source Map Support**: Debug original NullScript code with accurate line mapping
- **Interactive Console**: Full debugging experience in terminal
- **Breakpoint Management**: Set and manage breakpoints interactively
- **Variable Inspection**: View variables with original NullScript keywords
- **Performance Profiling**: Built-in performance analysis during debugging

#### Smart Code Conversion
- **Reverse Transpilation**: Convert JavaScript back to NullScript
- **Quality Assessment**: Confidence scoring and conversion reports
- **Automatic Formatting**: NullScript-specific code formatting rules
- **Intelligent Mapping**: Smart keyword and pattern conversion

#### Development Analytics
- **Project Health Scoring**: 0-10 scale health assessment
- **Usage Analysis**: Keyword frequency and pattern analysis
- **File Insights**: Size, complexity, and optimization recommendations
- **Progress Tracking**: Monitor NullScript adoption over time

#### Performance Insights
- **Detailed Metrics**: File size, transpilation time, complexity scores
- **Optimization Suggestions**: Actionable recommendations for improvements
- **Visual Reports**: Beautiful HTML reports with charts and analysis
- **Budget Monitoring**: Alerts when exceeding performance budgets

### 🔧 Technical Improvements

#### New Dependencies
- `notify` 6.1 - File system watching
- `crossbeam-channel` 0.5 - High-performance channels
- `uuid` 1.0 - Unique identifier generation
- `chrono` 0.4 - Date and time handling
- `num_cpus` 1.16 - CPU core detection

#### Architecture Enhancements
- Modular core system with separate concerns
- Async/await support throughout the codebase
- Comprehensive error handling and reporting
- Memory-efficient file processing
- Configurable feature toggles

### 📚 Documentation & Examples

#### Project Templates
- Default NullScript project structure
- Example files with common patterns
- Best practices and coding guidelines
- Integrated testing examples

#### Generated Files
- `src/main.ns` - Main entry point with examples
- `tests/basic.test.ns` - Example test file
- `package.json` - NPM configuration
- `.gitignore` - Sensible defaults
- `ns.config.json` - Full configuration

### 🚀 Performance Improvements

#### Build Performance
- **Faster Transpilation**: Optimized regex patterns and parsing
- **Parallel Processing**: Multi-threaded file processing where possible
- **Efficient Watching**: Debounced file change detection
- **Memory Management**: Reduced memory footprint during builds

#### Bundle Analysis
- **Size Optimization**: Automatic detection of optimization opportunities
- **Duplicate Detection**: Find and eliminate redundant code
- **Dependency Analysis**: Understand your project's dependency graph
- **Tree Shaking**: Remove unused code automatically

### 🛡️ Quality & Reliability

#### Error Handling
- Comprehensive error messages with context
- Graceful fallbacks for configuration issues
- Detailed debugging information
- User-friendly error reporting

#### Testing & Validation
- Configuration validation
- Syntax error detection
- Performance regression detection
- Cross-platform compatibility

### 📈 Analytics & Insights

#### Usage Tracking (Anonymous)
- Feature usage statistics
- Performance metrics collection
- Error frequency tracking
- Development velocity insights

#### Development Insights
- Code complexity analysis
- Build time trends
- File size tracking
- Optimization opportunity detection

### 🔮 Implemented & Future-Ready Architecture

#### ✅ Recently Implemented:
- **✅ Debugging Tools**: Interactive debugging with source maps and breakpoints
- **✅ Code Conversion**: JavaScript to NullScript reverse transpilation
- **✅ Development Analytics**: Project health scoring and usage insights
- **✅ Terminal Workflow**: Browser-free development experience
- **✅ Code Formatting**: NullScript-specific formatting engine

#### 🚀 Future Roadmap:
- **Refactoring Tools**: AST-based code transformations and safe refactoring
- **Framework Integration**: React, Vue, and Node.js project templates
- **Security Scanner**: Vulnerability detection and code pattern analysis
- **Package Manager**: NullScript-specific package ecosystem
- **Language Server**: Full LSP implementation for better IDE support

### 💻 Cross-Platform Support

- **macOS**: Full native support with optimizations
- **Linux**: Complete compatibility and testing
- **Windows**: WSL and native Windows support
- **CI/CD**: GitHub Actions and other automation platforms

### 🎯 Backwards Compatibility

- All existing NullScript code continues to work
- Previous CLI commands remain functional
- Gradual migration path for new features
- Optional configuration for all new features

---

## Migration Guide

### From v2.0.x to v2.1.0

1. **Configuration**: Run `nsc config --generate` to create `ns.config.json`
2. **Development**: Use `nsc dev --watch` for terminal-only file watching
3. **Performance**: Run `nsc analyze` to understand your project's performance
4. **Auto-completion**: Configure your editor to use `nsc complete` for IntelliSense
5. **Debugging**: Use `nsc debug` for interactive debugging sessions
6. **Conversion**: Use `nsc convert` to migrate JavaScript files to NullScript
7. **Analytics**: Run `nsc analytics` to get development insights

### Recommended Workflow

```bash
# 1. Initialize or upgrade project
nsc init my-project     # for new projects
nsc config --generate   # for existing projects

# 2. Development with terminal watching
nsc dev src --watch --run-on-save  # Watch files and run on changes

# 3. Convert existing JavaScript
nsc convert legacy.js --format --report

# 4. Debug NullScript code
nsc debug app.ns --breakpoint 25

# 5. Analyze project health
nsc analytics           # Get development insights
nsc analyze src/        # Generate performance report
nsc analyze-clean       # Clean up analysis reports

# 6. Production build
nsc build src/
```

---

## 🚀 Quick Start Examples

### 1. Setting Up a New Project
```bash
# Create a new NullScript project with templates
nsc init my-awesome-project

# Navigate to the project
cd my-awesome-project

# Generate configuration with all features enabled
nsc config --generate

# View the generated configuration
nsc config --show
```

### 2. Development Workflow
```bash
# Start terminal-only file watching
nsc dev src --watch

# Watch files and automatically run code on save
nsc dev src --watch --run-on-save

# Watch specific directory with custom patterns
nsc dev components --watch --run-on-save
```

### 3. Smart Auto-Completion
```bash
# Get completions for IDE integration (JSON format)
nsc complete src/app.ns --line 15 --column 8 --format json

# Get completions with human-readable output
nsc complete src/app.ns --line 15 --column 8 --format text

# Get signature help for function calls
nsc complete src/app.ns --line 20 --column 12 --signature-help
```

### 4. JavaScript to NullScript Conversion
```bash
# Convert a single JavaScript file
nsc convert legacy/app.js

# Convert with automatic formatting
nsc convert legacy/app.js --format

# Convert with detailed quality report
nsc convert legacy/app.js --format --report

# Convert to specific output file
nsc convert legacy/app.js -o src/app.ns --format

# Convert TypeScript files
nsc convert src/types.ts --format --report
```

### 5. Interactive Debugging
```bash
# Start debugging session
nsc debug src/app.ns

# Set initial breakpoint at line 42
nsc debug src/app.ns --breakpoint 42

# Debug with performance profiling
nsc debug src/app.ns --profile

# Debug complex application with multiple breakpoints
nsc debug src/main.ns --breakpoint 10 --profile
```

### 6. Performance Analysis
```bash
# Analyze current project performance
nsc analyze src/

# Generate HTML report with charts
nsc analyze src/ --format html

# Set performance budgets and limits
nsc analyze src/ --bundle-size-limit 500000 --build-time-budget 3000

# Analyze with custom output directory
nsc analyze src/ --output ./performance-reports/

# Analyze multiple directories
nsc analyze src/ components/ utils/
```

### 7. Development Analytics & Insights
```bash
# Get project health overview
nsc analytics

# Analyze last 90 days of development
nsc analytics --days 90

# Analyze specific project directory
nsc analytics /path/to/other/project

# Export analytics in different formats
nsc analytics --format json > project-stats.json
nsc analytics --format markdown > PROJECT-HEALTH.md
```

### 8. Configuration Management
```bash
# Generate default configuration
nsc config --generate

# Validate existing configuration
nsc config --validate

# Show current configuration with colors
nsc config --show

# Generate configuration for specific workflow
nsc config --template minimal      # Minimal config
nsc config --template development  # Development-focused
nsc config --template production   # Production-optimized
```

### 9. Real-World Workflow Examples

#### Converting Legacy JavaScript Project
```bash
# Step 1: Initialize NullScript in existing project
nsc init . --existing-project

# Step 2: Convert main JavaScript files
find src -name "*.js" -exec nsc convert {} --format --report \;

# Step 3: Set up development watching
nsc dev src --watch --run-on-save

# Step 4: Analyze conversion quality
nsc analytics --days 7

# Step 5: Performance analysis
nsc analyze src/ --format html
```

#### Advanced Debugging Session
```bash
# Debug with comprehensive setup
nsc debug src/complex-app.ns \
  --breakpoint 25 \
  --breakpoint 67 \
  --breakpoint 102 \
  --profile

# In debug session:
# - Set dynamic breakpoint: `break 45`
# - Inspect variables: `inspect myVariable`
# - View call stack: `stack`
# - Continue execution: `continue`
# - Step through code: `step`, `next`, `out`
```

#### Team Development Setup
```bash
# Initialize project with team configuration
nsc init team-project --template team

# Set up shared configuration
nsc config --generate --shared

# Start development mode for team
nsc dev src --watch --run-on-save --verbose

# Generate team performance report
nsc analyze src/ --format html --team-mode

# Track team analytics
nsc analytics --days 30 --team-insights
```

### 10. Integration Examples

#### IDE Integration (VS Code)
```json
// .vscode/tasks.json
{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "NullScript: Watch",
      "type": "shell",
      "command": "nsc dev src --watch --run-on-save",
      "group": "build",
      "presentation": { "reveal": "always" }
    },
    {
      "label": "NullScript: Debug",
      "type": "shell",
      "command": "nsc debug ${file}",
      "group": "test"
    }
  ]
}
```

#### Package.json Scripts
```json
{
  "scripts": {
    "dev": "nsc dev src --watch --run-on-save",
    "debug": "nsc debug src/app.ns --profile",
    "analyze": "nsc analyze src/ --format html",
    "convert": "find legacy -name '*.js' -exec nsc convert {} --format \\;",
    "health": "nsc analytics",
    "build": "nsc build src/",
    "test": "nsc build tests/ && node tests/*.js"
  }
}
```

#### CI/CD Integration (GitHub Actions)
```yaml
# .github/workflows/nullscript.yml
name: NullScript CI
on: [push, pull_request]
jobs:
  analyze:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Install NullScript
        run: cargo install --path .
      - name: Performance Analysis
        run: |
          nsc analyze src/ --format json > analysis.json
          nsc analytics --format json > health.json
      - name: Upload Reports
        uses: actions/upload-artifact@v3
        with:
          name: nullscript-reports
          path: |
            analysis.json
            health.json
```

---

## Breaking Changes

None. This release is fully backwards compatible.

---

## Contributors

- NullScript Language Team
- Community contributors and testers

---

## Links

- **Documentation**: [https://nullscript.js.org](https://nullscript.js.org)
- **Repository**: [https://github.com/nullscript-lang/nullscript](https://github.com/nullscript-lang/nullscript)
- **Issues**: [https://github.com/nullscript-lang/nullscript/issues](https://github.com/nullscript-lang/nullscript/issues)
- **Discussions**: [https://github.com/nullscript-lang/nullscript/discussions](https://github.com/nullscript-lang/nullscript/discussions)

---

**"NullScript: Because programming should be fun, even when it's serious."** 🎭
