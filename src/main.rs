use std::process::ExitCode;

use schema_cli::{CliError, CommandInput, CommandSpec, FlagKind};

fn build_talha_root() -> CommandSpec {
    let operation = |name: &'static str, short: &'static str, long: &'static str| {
        CommandSpec::new(name, short, long)
            .flag("--n1", Some("-n1"), FlagKind::Value, false, false, "First number")
            .flag("--n2", Some("-n2"), FlagKind::Value, false, false, "Second number")
            .positional("n1", false, "First number")
            .positional("n2", false, "Second number")
    };

    CommandSpec::new("talha", "Talha CLI", "Simple Talha example")
        .subcommand(operation("add", "Add numbers", "Add two numbers"))
        .subcommand(operation("subtract", "Subtract numbers", "Subtract two numbers"))
        .subcommand(operation("multiply", "Multiply numbers", "Multiply two numbers"))
}

fn calculate(input: &CommandInput) -> Result<String, CliError> {
    let n1 = input.get_flag_as::<f64>("--n1")?;
    let n2 = input.get_flag_as::<f64>("--n2")?;

    let (n1, n2) = match (n1, n2) {
        (Some(n1), Some(n2)) => (n1, n2),
        (None, None) => {
            if input.positional_args.len() != 2 {
                return Err(CliError::InputError(
                    "expected two numbers: add 1 1 or add -n1 1 -n2 1".into(),
                ));
            }
            let n1 = input.positional_args[0].parse::<f64>().map_err(|_| {
                CliError::InputError(format!("invalid number '{}'", input.positional_args[0]))
            })?;
            let n2 = input.positional_args[1].parse::<f64>().map_err(|_| {
                CliError::InputError(format!("invalid number '{}'", input.positional_args[1]))
            })?;
            (n1, n2)
        }
        _ => {
            return Err(CliError::InputError(
                "provide both -n1 and -n2, or provide two positional numbers".into(),
            ));
        }
    };

    let result = match input.command_name().as_str() {
        "add" => n1 + n2,
        "subtract" => n1 - n2,
        "multiply" => n1 * n2,
        command => return Err(CliError::CommandNotFound(command.into())),
    };
    Ok(format!("{result}"))
}

fn run_talha(root: &CommandSpec, args: &[String]) -> ExitCode {
    use schema_cli::parse;

    match parse(&root, args) {
        Ok(input) => match calculate(&input) {
            Ok(result) => {
                println!("{} {}", input.command_name(), result);
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("Error: {error}");
                ExitCode::from(1)
            }
        },
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::from(2)
        }
    }
}

fn run_talha_interactive() -> ExitCode {
    use std::io::{self, Write};
    use schema_cli::{print_root_help, split_args};

    let root = build_talha_root();
    loop {
        print!("talha$ ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("Error: {error}");
                return ExitCode::from(1);
            }
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "exit" || trimmed == "quit" {
            break;
        }
        if trimmed == "help" || trimmed == "--help" {
            print_root_help(&root);
            continue;
        }

        match split_args(trimmed) {
            Ok(parts) => {
                let slice = if parts.first().map(String::as_str) == Some("talha") {
                    &parts[1..]
                } else {
                    &parts[..]
                };
                let _ = run_talha(&root, slice);
            }
            Err(error) => eprintln!("Error: {error}"),
        }
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        run_talha_interactive()
    } else if args.first().map(String::as_str) == Some("talha") {
        let root = build_talha_root();
        run_talha(&root, &args[1..])
    } else if matches!(
        args.first().map(String::as_str),
        Some("add" | "subtract" | "multiply")
    ) {
        let root = build_talha_root();
        run_talha(&root, &args)
    } else {
        schema_cli::demo::run()
    }
}
