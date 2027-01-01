use std::collections::HashMap;
use std::io::{self, Write};
use std::process::ExitCode;

use crate::{
    CliError, CommandInput, CommandSpec, FlagKind,
    parse, split_args, print_root_help, print_command_help,
};

// ─────────────────────────────────────────────────────────────
// Handlers
// ─────────────────────────────────────────────────────────────
type Handler = fn(&CommandInput) -> Result<String, CliError>;

fn cmd_compile(input: &CommandInput) -> Result<String, CliError> {
    let fqbn: String = input.require_flag_as("--fqbn")?;
    let sketch = input.require_arg(0, "sketch")?;
    let verbose = input.has_flag("--verbose");
    let props = input.repeatable.get("--build-property").cloned().unwrap_or_default();
    Ok(format!(
        "compile sketch={sketch} fqbn={fqbn} verbose={verbose} props={props:?}"
    ))
}

fn cmd_upload(input: &CommandInput) -> Result<String, CliError> {
    let port = input.get_flag("--port").unwrap_or("auto");
    let fqbn: String = input.require_flag_as("--fqbn")?;
    Ok(format!("upload port={port} fqbn={fqbn}"))
}

fn cmd_board_list(input: &CommandInput) -> Result<String, CliError> {
    let fmt = input.get_flag("--format").unwrap_or("text");
    Ok(format!("board list format={fmt}"))
}

fn cmd_board_attach(input: &CommandInput) -> Result<String, CliError> {
    let port = input.get_flag("--port").unwrap_or("auto");
    let fqbn = input.require_arg(0, "fqbn")?;
    Ok(format!("board attach port={port} fqbn={fqbn}"))
}

fn cmd_core_install(input: &CommandInput) -> Result<String, CliError> {
    let core = input.require_arg(0, "core")?;
    let upgrade = input.has_flag("--upgrade");
    Ok(format!("core install core={core} upgrade={upgrade}"))
}

fn cmd_core_list(_input: &CommandInput) -> Result<String, CliError> {
    Ok("arduino:avr 1.8.6\narduino:samd 1.8.13".into())
}

fn cmd_lib_install(input: &CommandInput) -> Result<String, CliError> {
    let lib = input.require_arg(0, "library")?;
    Ok(format!("lib install library={lib}"))
}

fn cmd_config_set(input: &CommandInput) -> Result<String, CliError> {
    let key = input.require_arg(0, "key")?;
    let value = input.require_arg(1, "value")?;
    Ok(format!("config set {key}={value}"))
}

fn cmd_version(_input: &CommandInput) -> Result<String, CliError> {
    Ok(format!("schema-cli v{}", env!("CARGO_PKG_VERSION")))
}

// ─────────────────────────────────────────────────────────────
// Registry
// ─────────────────────────────────────────────────────────────
struct Registry {
    root: CommandSpec,
    handlers: HashMap<String, Handler>,
}

fn build_registry() -> Registry {
    let compile = CommandSpec::new("compile", "Compile a sketch", "Compile an Arduino sketch")
        .flag("--fqbn", Some("-b"), FlagKind::Value, true, false, "Board FQBN")
        .flag("--build-path", None, FlagKind::Value, false, false, "Build directory")
        .flag("--build-property", None, FlagKind::Repeatable, false, false, "Build property")
        .flag("--warnings", None, FlagKind::Value, false, false, "none|default|all")
        .flag("--verbose", Some("-v"), FlagKind::Bool, false, true, "Verbose")
        .flag("--export-binaries", None, FlagKind::Bool, false, false, "Export binaries")
        .flag("--clean", None, FlagKind::Bool, false, false, "Clean build")
        .positional("sketch", true, "Path to sketch");

    let upload = CommandSpec::new("upload", "Upload a sketch", "Upload compiled sketch")
        .flag("--port", Some("-p"), FlagKind::Value, false, false, "Serial port")
        .flag("--fqbn", Some("-b"), FlagKind::Value, true, false, "Board FQBN")
        .flag("--input-dir", None, FlagKind::Value, false, false, "Input dir")
        .flag("--verify", None, FlagKind::Bool, false, false, "Verify first")
        .flag("--verbose", Some("-v"), FlagKind::Bool, false, true, "Verbose")
        .positional("sketch", false, "Path to sketch");

    let board = CommandSpec::new("board", "Board commands", "Board operations")
        .subcommand(CommandSpec::new("list", "List boards", "List connected boards")
            .flag("--format", None, FlagKind::Value, false, false, "text|json"))
        .subcommand(CommandSpec::new("attach", "Attach board", "Attach board to sketch")
            .flag("--port", Some("-p"), FlagKind::Value, false, false, "Serial port")
            .positional("fqbn", true, "Board FQBN"));

    let core = CommandSpec::new("core", "Core commands", "Core operations")
        .subcommand(CommandSpec::new("install", "Install core", "Install an Arduino core")
            .flag("--upgrade", None, FlagKind::Bool, false, false, "Upgrade if present")
            .positional("core", true, "Core name"))
        .subcommand(CommandSpec::new("list", "List cores", "List installed cores"));

    let lib = CommandSpec::new("lib", "Library commands", "Library operations")
        .subcommand(CommandSpec::new("install", "Install library", "Install a library")
            .positional("library", true, "Library name"));

    let config = CommandSpec::new("config", "Config commands", "Config operations")
        .subcommand(CommandSpec::new("set", "Set config", "Set a config key")
            .positional("key", true, "Key")
            .positional("value", true, "Value"));

    let version = CommandSpec::new("version", "Print version", "Print CLI version");

    let root = CommandSpec::new("schema-cli", "Schema CLI", "Declarative schema-driven CLI")
        .flag("--config-file", None, FlagKind::Value, false, true, "Config file path")
        .flag("--log-level", None, FlagKind::Value, false, true, "trace|debug|info|warn|error")
        .subcommand(compile)
        .subcommand(upload)
        .subcommand(board)
        .subcommand(core)
        .subcommand(lib)
        .subcommand(config)
        .subcommand(version);

    let mut handlers: HashMap<String, Handler> = HashMap::new();
    handlers.insert("compile".into(), cmd_compile);
    handlers.insert("upload".into(), cmd_upload);
    handlers.insert("board list".into(), cmd_board_list);
    handlers.insert("board attach".into(), cmd_board_attach);
    handlers.insert("core install".into(), cmd_core_install);
    handlers.insert("core list".into(), cmd_core_list);
    handlers.insert("lib install".into(), cmd_lib_install);
    handlers.insert("config set".into(), cmd_config_set);
    handlers.insert("version".into(), cmd_version);

    Registry { root, handlers }
}

// ─────────────────────────────────────────────────────────────
// Main
// ─────────────────────────────────────────────────────────────
fn run_once(reg: &Registry, parts: &[String]) -> ExitCode {
    if parts.is_empty() {
        print_root_help(&reg.root);
        return ExitCode::from(0);
    }

    if parts.iter().any(|p| p == "--help" || p == "-h") {
        let mut cmd = &reg.root;
        for tok in parts {
            if tok.starts_with('-') { break; }
            if let Some(s) = cmd.find_sub(tok) { cmd = s; } else { break; }
        }
        if cmd.name == reg.root.name { print_root_help(&reg.root); }
        else { print_command_help(cmd); }
        return ExitCode::from(0);
    }

    if parts.len() == 1 && (parts[0] == "--version" || parts[0] == "-V") {
        println!("schema-cli v{}", env!("CARGO_PKG_VERSION"));
        return ExitCode::from(0);
    }

    let input = match parse(&reg.root, parts) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("Error: {e}");
            return ExitCode::from(2);
        }
    };

    let key = input.command_name();
    let handler = match reg.handlers.get(&key) {
        Some(h) => *h,
        None => {
            eprintln!("Error: no handler registered for '{key}'");
            return ExitCode::from(2);
        }
    };

    match handler(&input) {
        Ok(out) => { println!("{out}"); ExitCode::from(0) }
        Err(e) => { eprintln!("Error: {e}"); ExitCode::from(1) }
    }
}

pub fn run() -> ExitCode {
    let reg = build_registry();
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        loop {
            print!("schema-cli$ ");
            let _ = io::stdout().flush();
            let mut line = String::new();
            match io::stdin().read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {}
                Err(e) => { eprintln!("Error: {e}"); return ExitCode::from(1); }
            }
            let trimmed = line.trim();
            if trimmed.is_empty() { continue; }
            if trimmed == "exit" || trimmed == "quit" { break; }
            if trimmed == "--help" || trimmed == "help" {
                print_root_help(&reg.root);
                continue;
            }
            match split_args(trimmed) {
                Ok(parts) => { let _ = run_once(&reg, &parts); }
                Err(e) => eprintln!("Error: {e}"),
            }
        }
        return ExitCode::from(0);
    }

    run_once(&reg, &args)
}

// ─────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Result<CommandInput, CliError> {
        let reg = build_registry();
        let parts = split_args(s)?;
        parse(&reg.root, &parts)
    }

    #[test] fn unknown_command() {
        assert!(matches!(p("nope").unwrap_err(), CliError::CommandNotFound(_)));
    }
    #[test] fn compile_minimal() {
        let i = p("compile -b arduino:avr:uno ./sketch").unwrap();
        assert_eq!(i.flag_vals.get("--fqbn").map(String::as_str), Some("arduino:avr:uno"));
        assert_eq!(i.positional_args, vec!["./sketch"]);
    }
    #[test] fn compile_inline_equals() {
        let i = p("compile --fqbn=arduino:avr:uno --verbose ./sketch").unwrap();
        assert!(i.has_flag("--verbose"));
    }
    #[test] fn compile_repeatable() {
        let i = p("compile --fqbn x --build-property a=b --build-property c=d ./s").unwrap();
        assert_eq!(i.repeatable.get("--build-property").unwrap().len(), 2);
    }
    #[test] fn compile_missing_required_flag() {
        assert!(matches!(p("compile ./sketch").unwrap_err(), CliError::MissingRequiredFlag(_)));
    }
    #[test] fn compile_missing_positional() {
        assert!(matches!(p("compile -b x").unwrap_err(), CliError::MissingArg { index: 0, .. }));
    }
    #[test] fn bool_flag_with_value_rejected() {
        assert!(matches!(p("compile --verbose=true -b x ./s").unwrap_err(), CliError::InvalidFlagValue { .. }));
    }
    #[test] fn empty_inline_value_rejected() {
        assert!(matches!(p("compile --fqbn= ./s").unwrap_err(), CliError::MissingFlagValue(_)));
    }
    #[test] fn attached_short_value() {
        let i = p("upload -b arduino:avr:uno -p/dev/ttyUSB0 ./s").unwrap();
        assert_eq!(i.flag_vals.get("--port").map(String::as_str), Some("/dev/ttyUSB0"));
    }
    #[test] fn bundled_with_last_value() {
        let i = p("upload -b arduino:avr:uno -vp /dev/ttyUSB0 ./s").unwrap();
        assert!(i.has_flag("--verbose"));
        assert_eq!(i.flag_vals.get("--port").map(String::as_str), Some("/dev/ttyUSB0"));
    }
    #[test] fn leaf_command_takes_positionals() {
        let i = p("core install arduino:avr --upgrade").unwrap();
        assert_eq!(i.positional_args, vec!["arduino:avr"]);
        assert!(i.has_flag("--upgrade"));
    }
    #[test] fn board_requires_subcommand() {
        assert!(matches!(p("board").unwrap_err(), CliError::MissingSubCommand { .. }));
    }
    #[test] fn board_unknown_subcommand() {
        assert!(matches!(p("board bogus").unwrap_err(), CliError::SubCommandNotFound { .. }));
    }
    #[test] fn board_list_leaf() {
        let i = p("board list --format json").unwrap();
        assert_eq!(i.flag_vals.get("--format").map(String::as_str), Some("json"));
    }
    #[test] fn terminator_passes_flags_as_positionals() {
        let i = p("board attach -- -weird").unwrap();
        assert_eq!(i.positional_args, vec!["-weird"]);
    }
    #[test] fn too_many_positionals() {
        assert!(matches!(p("board attach a b").unwrap_err(), CliError::TooManyArgs { .. }));
    }
    #[test] fn log_level_validation() {
        assert!(matches!(p("--log-level banana version").unwrap_err(), CliError::InvalidFlagValue { .. }));
    }
    #[test] fn log_level_valid_pre_command() {
        let i = p("--log-level debug version").unwrap();
        assert_eq!(i.flag_vals.get("--log-level").map(String::as_str), Some("debug"));
        assert_eq!(i.command_path, vec!["version"]);
    }
    #[test] fn pre_command_persistent_with_subcommand() {
        let i = p("--log-level debug compile -b x ./s").unwrap();
        assert_eq!(i.flag_vals.get("--log-level").map(String::as_str), Some("debug"));
        assert_eq!(i.command_path, vec!["compile"]);
    }
    #[test] fn pre_command_unknown_flag() {
        assert!(matches!(p("--nope version").unwrap_err(), CliError::UnknownFlag { .. }));
    }
    #[test] fn split_args_quotes() {
        let v = split_args(r#"compile -m "fix login" ./s"#).unwrap();
        assert_eq!(v, vec!["compile", "-m", "fix login", "./s"]);
    }
}