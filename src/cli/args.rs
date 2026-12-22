use super::runtime::RuntimeChoice;
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "nsc",
    version = None,
    about = "NullScript transpiler - JavaScript with attitude",
    long_about = None,
    after_help = "Command Groups:

📦 BUILD & RUN:
  nsc build src/                    # Transpile all .ns files in src/ to JavaScript
  nsc build                         # Build using nsconfig.json
  nsc check src/                    # Find mistakes without writing files
  nsc run hello.ns                  # Run a NullScript file directly
  nsc test                          # Run the tests in tests/
  nsc convert app.js                # Convert JavaScript to NullScript
  nsc upgrade src/                  # Update NullScript 2 files to the current keywords

🔧 PROJECT MANAGEMENT:
  nsc init my-project               # Create a new NullScript project
  nsc config --generate             # Generate default configuration file
  nsc config --show                 # Show current configuration

💻 DEVELOPMENT:
  nsc dev src/                      # Watch files and rebuild on changes
  nsc complete src/app.ns --line 10 --column 5  # Get code completion
  nsc debug app.ns --breakpoint 15  # Debug with breakpoint

📊 ANALYSIS & INFO:
  nsc analyze src/                  # Analyze project performance
  nsc analyze-clean                 # Remove all analysis reports
  nsc analytics .                   # Show project analytics
  nsc info src/ --detailed          # Show detailed file information

📥 PACKAGES & INSTALLATION:
  nsc add chalk                     # Add a package
  nsc setup                         # Install nsc and a fast runtime
  nsc self update                   # Install the newest version
  nsc self uninstall                # Remove NullScript

🎛️ UTILITIES:
  nsc keywords                      # Show all available keywords
  nsc system --info                 # Show system information

Learn more at: https://nullscript.js.org"
)]
pub struct Cli {
    #[arg(short = 'v', long = "version", help = "Print Version")]
    pub version: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Transpile NullScript files to JavaScript")]
    Build(BuildArgs),
    #[command(about = "Find mistakes without writing files")]
    Check(CheckArgs),
    #[command(about = "Run a NullScript file")]
    Run(RunArgs),
    #[command(about = "Run the tests of a project")]
    Test(TestArgs),
    #[command(about = "Show keywords and their JavaScript equivalents")]
    Keywords(KeywordsArgs),
    #[command(about = "Show system information")]
    System(SystemArgs),
    #[command(about = "Show file or directory details")]
    Info(InfoArgs),
    #[command(about = "Manage nsconfig.json")]
    Config(ConfigArgs),
    #[command(about = "Create a NullScript project")]
    Init(InitArgs),
    #[command(about = "Print completions and diagnostics for an editor")]
    Complete(CompleteArgs),
    #[command(about = "Rebuild on every change")]
    Dev(DevArgs),
    #[command(about = "Write a build report")]
    Analyze(AnalyzeArgs),
    #[command(about = "Remove generated build reports")]
    AnalyzeClean(AnalyzeCleanArgs),
    #[command(about = "Debug or profile a NullScript file with Node.js")]
    Debug(DebugArgs),
    #[command(about = "Convert JavaScript to NullScript")]
    Convert(ConvertArgs),
    #[command(about = "Update NullScript 2 files to the current keywords")]
    Upgrade(UpgradeArgs),
    #[command(about = "Show project statistics")]
    Analytics(AnalyticsArgs),
    #[command(about = "Add packages to the project")]
    Add(PackageArgs),
    #[command(about = "Remove packages from the project")]
    Remove(PackageArgs),
    #[command(about = "Install the packages listed in package.json")]
    Install,
    #[command(about = "Install NullScript and a fast runtime for your user account")]
    Setup(SetupArgs),
    #[command(name = "self", about = "Update or remove NullScript itself")]
    Manage(ManageArgs),
}

#[derive(Args)]
pub struct TestArgs {
    #[arg(help = "Directory with .test.ns files", default_value = "tests")]
    pub path: PathBuf,

    #[arg(long = "runtime", value_enum, help = "What runs the tests")]
    pub runtime: Option<RuntimeChoice>,
}

#[derive(Args)]
pub struct PackageArgs {
    #[arg(required = true, help = "Package names, such as chalk or chalk@5")]
    pub names: Vec<String>,
}

#[derive(Args)]
pub struct SetupArgs {
    #[arg(long = "no-runtime", help = "Do not install Bun")]
    pub no_runtime: bool,

    #[arg(long = "no-path", help = "Do not change your PATH")]
    pub no_path: bool,
}

#[derive(Args)]
pub struct ManageArgs {
    #[command(subcommand)]
    pub command: SelfCommand,
}

#[derive(Subcommand)]
pub enum SelfCommand {
    #[command(about = "Install the newest version")]
    Update,
    #[command(about = "Remove NullScript and its runtime")]
    Uninstall,
}

#[derive(Args)]
pub struct BuildArgs {
    #[arg(help = "File or directory to build (defaults to rootDir from nsconfig.json)")]
    pub path: Option<PathBuf>,

    #[arg(
        short = 'o',
        long = "outDir",
        visible_alias = "out-dir",
        help = "Output directory (defaults to outDir from nsconfig.json)"
    )]
    pub out_dir: Option<PathBuf>,

    #[arg(
        long = "source-map",
        help = "Write a source map next to every output file"
    )]
    pub source_map: bool,
}

#[derive(Args)]
pub struct CheckArgs {
    #[arg(help = "File or directory to check (defaults to rootDir from nsconfig.json)")]
    pub path: Option<PathBuf>,

    #[arg(long = "strict", help = "Fail when there are warnings")]
    pub strict: bool,

    #[arg(long = "format", value_enum, default_value_t = DataFormat::Text, help = "Output format")]
    pub format: DataFormat,
}

#[derive(Args)]
pub struct RunArgs {
    #[arg(
        long = "runtime",
        value_enum,
        help = "What runs the program (defaults to Bun when it is installed, otherwise Node.js)"
    )]
    pub runtime: Option<RuntimeChoice>,

    #[arg(help = "NullScript file to run")]
    pub file: PathBuf,

    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        help = "Arguments passed to the program"
    )]
    pub args: Vec<String>,
}

#[derive(Args)]
pub struct KeywordsArgs {
    #[arg(
        short = 'c',
        long = "category",
        help = "Show one category, for example \"Control Flow\""
    )]
    pub category: Option<String>,

    #[arg(long = "format", value_enum, default_value_t = DataFormat::Text, help = "Output format")]
    pub format: DataFormat,
}

#[derive(Args)]
pub struct SystemArgs {
    #[arg(short = 'i', long = "info", help = "Show system information")]
    pub info: bool,
}

#[derive(Args)]
pub struct InfoArgs {
    pub path: PathBuf,

    #[arg(
        short = 'd',
        long = "detailed",
        help = "Show detailed file information"
    )]
    pub detailed: bool,
}

#[derive(Args)]
pub struct ConfigArgs {
    #[arg(short = 's', long = "show", help = "Show current configuration")]
    pub show: bool,

    #[arg(
        short = 'g',
        long = "generate",
        help = "Generate default configuration file"
    )]
    pub generate: bool,

    #[arg(short = 'v', long = "validate", help = "Validate configuration file")]
    pub validate: bool,
}

#[derive(Args)]
pub struct InitArgs {
    #[arg(
        help = "Project name; creates a directory with this name (defaults to the current directory)"
    )]
    pub name: Option<String>,

    #[arg(short = 't', long = "template", value_enum, default_value_t = Template::Basic, help = "Project template")]
    pub template: Template,

    #[arg(
        long = "force",
        help = "Initialize a non-empty directory; existing files are kept"
    )]
    pub force: bool,
}

#[derive(Args)]
pub struct CompleteArgs {
    #[arg(help = "File path")]
    pub file: PathBuf,

    #[arg(short = 'l', long = "line", help = "Line number (1-based)")]
    pub line: u32,

    #[arg(short = 'c', long = "column", help = "Column number (1-based)")]
    pub column: u32,

    #[arg(
        long = "format",
        default_value = "json",
        help = "Output format (json, text)"
    )]
    pub format: String,
}

#[derive(Args)]
pub struct DevArgs {
    #[arg(help = "Directory to watch", default_value = "src")]
    pub path: PathBuf,

    #[arg(
        short = 'o',
        long = "outDir",
        visible_alias = "out-dir",
        help = "Output directory (defaults to outDir from nsconfig.json)"
    )]
    pub out_dir: Option<PathBuf>,

    #[arg(
        short = 'w',
        long = "watch",
        help = "Accepted for compatibility; dev always watches"
    )]
    pub watch: bool,

    #[arg(long = "run-on-save", help = "Execute the file when it changes")]
    pub run_on_save: bool,
}

#[derive(Args)]
pub struct AnalyzeArgs {
    #[arg(help = "Input directory to analyze", default_value = "src")]
    pub path: PathBuf,

    #[arg(
        short = 'o',
        long = "output",
        help = "Output directory for reports (defaults to nsconfig.json)"
    )]
    pub output: Option<PathBuf>,

    #[arg(
        long = "format",
        value_enum,
        help = "Report format (defaults to nsconfig.json)"
    )]
    pub format: Option<ReportFormat>,

    #[arg(
        long = "bundle-size-limit",
        help = "Fail when total output exceeds this many bytes"
    )]
    pub bundle_size_limit: Option<u64>,

    #[arg(
        long = "build-time-budget",
        help = "Fail when compilation takes longer than this many milliseconds"
    )]
    pub build_time_budget: Option<u64>,
}

#[derive(Args)]
pub struct DebugArgs {
    #[arg(help = "NullScript file to debug")]
    pub file: PathBuf,

    #[arg(
        long = "breakpoint",
        conflicts_with = "profile",
        help = "Pause at this line"
    )]
    pub breakpoint: Option<u32>,

    #[arg(long = "profile", help = "Record a CPU profile instead of debugging")]
    pub profile: bool,
}

#[derive(Args)]
pub struct ConvertArgs {
    #[arg(help = "JavaScript file to convert to NullScript")]
    pub file: PathBuf,

    #[arg(short = 'o', long = "output", help = "Output file path")]
    pub output: Option<PathBuf>,

    #[arg(long = "format", help = "Re-indent the output code")]
    pub format: bool,

    #[arg(long = "report", help = "Show conversion report")]
    pub report: bool,

    #[arg(
        short = 'f',
        long = "force",
        help = "Overwrite an existing output file"
    )]
    pub force: bool,
}

#[derive(Args)]
pub struct UpgradeArgs {
    #[arg(help = "File or directory to upgrade", default_value = ".")]
    pub path: PathBuf,

    #[arg(long = "check", help = "List outdated files without changing them")]
    pub check: bool,
}

#[derive(Args)]
pub struct AnalyticsArgs {
    #[arg(help = "Project directory to analyze", default_value = ".")]
    pub path: PathBuf,

    #[arg(
        long = "days",
        help = "Only include files modified within this many days"
    )]
    pub days: Option<u32>,

    #[arg(long = "format", value_enum, default_value_t = DataFormat::Text, help = "Output format")]
    pub format: DataFormat,
}

#[derive(Args)]
pub struct AnalyzeCleanArgs {
    #[arg(
        long = "reports-dir",
        help = "Reports directory to clean (defaults to nsconfig.json)"
    )]
    pub reports_dir: Option<PathBuf>,

    #[arg(
        short = 'f',
        long = "force",
        help = "Force removal without confirmation"
    )]
    pub force: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum DataFormat {
    Text,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ReportFormat {
    Html,
    Json,
    Markdown,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Template {
    Basic,
}
