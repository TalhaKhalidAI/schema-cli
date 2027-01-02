# schema-cli

`schema-cli` is a Rust CLI framework where the command tree is runtime data.

Instead of defining a CLI with proc-macro derive structs, you create a
`CommandSpec` tree:

```text
CommandSpec
├── name, short description, long description
├── subcommands: Vec<CommandSpec>
├── flags: Vec<FlagSpec>
└── positionals: Vec<PositionalSpec>
```

The parser reads that tree, resolves commands, parses flags and positionals,
validates required values, and returns a `CommandInput`.

```text
CommandSpec schema
       ↓
parse(root, parts)
       ↓
CommandInput
       ↓
your handler / application logic
```

This guide covers the current `0.1.0` API.

---

## 1. Add the crate

For a published crate:

```toml
[dependencies]
schema-cli = "0.1"
```

For local development:

```toml
[dependencies]
schema-cli = { path = "../schema-cli" }
```

The public modules and exports are:

```rust
schema_cli::schema
schema_cli::input
schema_cli::parser
schema_cli::error
schema_cli::help
schema_cli::demo

schema_cli::CommandSpec
schema_cli::FlagSpec
schema_cli::PositionalSpec
schema_cli::FlagKind
schema_cli::CommandInput
schema_cli::CliError
schema_cli::parse
schema_cli::split_args
schema_cli::print_root_help
schema_cli::print_command_help
schema_cli::demo::run
```

---

## 2. Build a schema

`CommandSpec::new` takes:

```rust
CommandSpec::new(name, short_description, long_description)
```

Example:

```rust
use schema_cli::CommandSpec;

let root = CommandSpec::new(
    "demo",
    "Demo CLI",
    "A schema-driven demo command",
);
```

The schema currently uses `&'static str`, so names and descriptions should be
static string literals.

### Add a subcommand

```rust
use schema_cli::CommandSpec;

let root = CommandSpec::new("demo", "Demo CLI", "A demo")
    .subcommand(
        CommandSpec::new("greet", "Greet", "Say hello")
    );
```

Subcommands are resolved by exact name:

```text
demo greet
```

The parser stores the command path in `CommandInput::command_path`.

For `demo greet`, the command path is:

```rust
vec!["greet".to_string()]
```

The command name is:

```rust
"greet"
```

For nested commands:

```rust
let root = CommandSpec::new("demo", "Demo CLI", "A demo")
    .subcommand(
        CommandSpec::new("board", "Board commands", "Board operations")
            .subcommand(
                CommandSpec::new("list", "List boards", "List connected boards")
            )
    );
```

The command path for `demo board list` is:

```rust
vec!["board".to_string(), "list".to_string()]
```

and `command_name()` returns:

```rust
"board list"
```

---

## 3. Add flags

Flags are added with:

```rust
.flag(
    long,
    short,
    kind,
    required,
    persistent,
    help,
)
```

Example:

```rust
use schema_cli::{CommandSpec, FlagKind};

let root = CommandSpec::new("demo", "Demo CLI", "A demo")
    .subcommand(
        CommandSpec::new("greet", "Greet", "Say hello")
            .flag(
                "--name",
                Some("-n"),
                FlagKind::Value,
                true,
                false,
                "Person to greet",
            )
            .flag(
                "--verbose",
                Some("-v"),
                FlagKind::Bool,
                false,
                false,
                "Verbose output",
            )
    );
```

### Flag kinds

`FlagKind::Bool`

- no value
- stored in `CommandInput::flags`
- check with `input.has_flag("--verbose")`

```text
--verbose
-v
```

`FlagKind::Value`

- consumes one value
- stored in `CommandInput::flag_vals`
- read with `input.get_flag("--name")`
- converted with `input.get_flag_as::<T>("--name")`

```text
--name Talha
-n Talha
--name=Talha
-nTalha
```

`FlagKind::Repeatable`

- can appear multiple times
- stored in `CommandInput::repeatable`
- read with `input.repeatable.get("--tag")`

```text
--tag rust --tag avr
```

Example:

```rust
use schema_cli::{CommandSpec, FlagKind};

let root = CommandSpec::new("demo", "Demo CLI", "A demo")
    .subcommand(
        CommandSpec::new("build", "Build", "Build project")
            .flag(
                "--property",
                None,
                FlagKind::Repeatable,
                false,
                false,
                "Build property",
            )
    );
```

### Required flags

Set `required` to `true`:

```rust
.flag(
    "--fqbn",
    Some("-b"),
    FlagKind::Value,
    true,
    false,
    "Board FQBN",
)
```

If the flag is missing, parsing returns:

```rust
CliError::MissingRequiredFlag("--fqbn".to_string())
```

Required flags are checked after all arguments are parsed.

### Persistent flags

Set `persistent` to `true` when a flag should remain available in child
subcommands.

```rust
use schema_cli::{CommandSpec, FlagKind};

let root = CommandSpec::new("demo", "Demo CLI", "A demo")
    .flag(
        "--config",
        None,
        FlagKind::Value,
        false,
        true,
        "Config file",
    )
    .subcommand(
        CommandSpec::new("build", "Build", "Build project")
    );
```

This flag can be used before the command:

```text
--config config.toml build
```

It can also be used after the command if the flag was marked persistent:

```text
build --config config.toml
```

Persistent flags are collected while walking the command tree.

### Pre-command flags

The parser accepts root persistent flags before the first command:

```text
--config config.toml build
--config=config.toml build
```

These flags are stored in `pre_flags` and injected into `CommandInput`.

The current generic parser also contains hardcoded `--log-level` validation:

```text
trace | debug | info | warn | error
```

That validation is demo-specific and should eventually move to a generic
validator or to the application.

---

## 4. Add positional arguments

Positionals are added with:

```rust
.positional(name, required, help)
```

Example:

```rust
use schema_cli::CommandSpec;

let root = CommandSpec::new("demo", "Demo CLI", "A demo")
    .subcommand(
        CommandSpec::new("greet", "Greet", "Say hello")
            .positional("name", true, "Person to greet")
    );
```

Input:

```text
greet Talha
```

The parser stores:

```rust
input.positional_args[0] == "Talha"
```

Read it safely with:

```rust
let name = input.require_arg(0, "name")?;
```

`require_arg` returns:

```rust
CliError::MissingArg {
    index: 0,
    name: "name".to_string(),
}
```

if the argument is missing.

### Optional positionals

Set `required` to `false`:

```rust
.positional("sketch", false, "Path to sketch")
```

The parser currently calculates required positional count and validates:

- too few arguments for required positionals
- too many arguments beyond the schema positional count

The current required-position validation has one limitation:

```rust
required_count = number of required positionals
```

It checks the total required count, not every required positional's exact
position when optional positionals appear before required ones.

For most CLI schemas, keep required positionals before optional positionals.

---

## 5. Parse input

From a shell argument vector:

```rust
use schema_cli::{CommandSpec, FlagKind, parse};

let root = CommandSpec::new("demo", "Demo CLI", "A demo")
    .subcommand(
        CommandSpec::new("greet", "Greet", "Say hello")
            .flag(
                "--name",
                Some("-n"),
                FlagKind::Value,
                true,
                false,
                "Name",
            )
            .positional("target", true, "Target"),
    );

let parts = vec![
    "greet".to_string(),
    "--name".to_string(),
    "Talha".to_string(),
    "world".to_string(),
];

let input = parse(&root, &parts)?;
```

`parse` expects `Vec<String>` parts.

For interactive text, use `split_args`:

```rust
use schema_cli::{parse, split_args};

let parts = split_args(r#"greet --name "Talha Khan" world"#)?;
let input = parse(&root, &parts)?;
```

`split_args` supports:

- whitespace separation
- single quotes
- double quotes
- backslash escaping
- trailing-backslash error
- unterminated-quote error

Example:

```text
greet --name "Talha Khan" world
```

becomes:

```rust
vec![
    "greet",
    "--name",
    "Talha Khan",
    "world",
]
```

---

## 6. Read `CommandInput`

`CommandInput` contains:

```rust
pub struct CommandInput {
    pub command_path: Vec<String>,
    pub positional_args: Vec<String>,
    pub flags: HashSet<String>,
    pub flag_vals: HashMap<String, String>,
    pub repeatable: HashMap<String, Vec<String>>,
}
```

### Command path

```rust
input.command_path
input.command_name()
```

Example:

```text
board list
```

```rust
input.command_path == vec!["board", "list"]
input.command_name() == "board list"
```

### Boolean flags

```rust
input.has_flag("--verbose")
```

### Value flags

```rust
input.get_flag("--name")
```

Returns `Option<&str>`.

Convert to a number:

```rust
let n1 = input.get_flag_as::<f64>("--n1")?;
```

This returns `Option<f64>`.

Require a converted flag:

```rust
let fqbn: String = input.require_flag_as("--fqbn")?;
```

This returns `T` or `CliError::MissingRequiredFlag`.

Invalid conversion returns:

```rust
CliError::InvalidFlagValue {
    flag,
    value,
    reason,
}
```

### Repeatable flags

```rust
let properties = input.repeatable
    .get("--build-property")
    .cloned()
    .unwrap_or_default();
```

### Positionals

```rust
let sketch = input.require_arg(0, "sketch")?;
```

Or inspect the vector:

```rust
input.positional_args
```

---

## 7. Supported flag forms

The parser supports:

### Long flag

```text
--name Talha
```

### Long flag with equals

```text
--name=Talha
```

### Short flag

```text
-n Talha
```

### Attached short value

```text
-nTalha
```

The parser takes the first two characters as the short flag and uses the
remaining characters as the value.

### Bundled short booleans

```text
-abc
```

If `-a`, `-b`, and `-c` are boolean flags, all three become active.

### Bundled short flags with a value at the end

```text
-vp /dev/ttyUSB0
```

If `-v` is boolean and `-p` is a value flag, `-v` becomes active and `-p`
consumes `/dev/ttyUSB0`.

### Boolean with equals is rejected

```text
--verbose=true
```

returns `CliError::InvalidFlagValue` because boolean flags do not take values.

### Empty inline value is rejected

```text
--name=
```

returns `CliError::MissingFlagValue`.

### Terminator

```text
-- -weird
```

After `--`, all tokens are positional arguments, even if they begin with `-`.

Example:

```text
board attach -- -weird
```

stores:

```rust
input.positional_args == vec!["-weird"]
```

---

## 8. Subcommand behavior

The parser walks the command tree until it reaches a command with no
subcommands.

If a command has subcommands and no subcommand is provided:

```rust
CliError::MissingSubCommand {
    parent,
    available,
}
```

Example:

```text
board
```

If an unknown subcommand is provided:

```rust
CliError::SubCommandNotFound {
    parent,
    given,
    available,
}
```

Example:

```text
board bogus
```

If the root command is unknown:

```rust
CliError::CommandNotFound("bogus".to_string())
```

The parser stops command walking when:

- the current command has no subcommands
- a token starts with `-`

Positionals are then parsed by the leaf command.

---

## 9. Validation

The parser validates:

- unknown root command
- unknown subcommand
- missing subcommand
- unknown flag
- missing flag value
- missing required flag
- invalid converted flag value
- missing positional
- too many positionals
- boolean flag with a value
- empty inline value
- unterminated quote
- trailing backslash

`CliError` variants are:

```rust
InputError(String)
CommandNotFound(String)
SubCommandNotFound {
    parent: String,
    given: String,
    available: Vec<String>,
}
MissingSubCommand {
    parent: String,
    available: Vec<String>,
}
UnknownFlag {
    flag: String,
    command: String,
}
MissingFlagValue(String)
MissingRequiredFlag(String)
InvalidFlagValue {
    flag: String,
    value: String,
    reason: String,
}
MissingArg {
    index: usize,
    name: String,
}
TooManyArgs {
    expected: usize,
    got: usize,
}
```

All variants implement `Display` and `std::error::Error`.

Application-specific validation should be performed by handlers or helper
functions.

Example:

```rust
fn calculate(input: &CommandInput) -> Result<String, CliError> {
    let n1 = input.get_flag_as::<f64>("--n1")?;
    let n2 = input.get_flag_as::<f64>("--n2")?;

    match (n1, n2) {
        (Some(n1), Some(n2)) => Ok(format!("{}", n1 + n2)),
        _ => Err(CliError::InputError(
            "both -n1 and -n2 are required".into(),
        )),
    }
}
```

---

## 10. Generate help

Root help:

```rust
use schema_cli::print_root_help;

print_root_help(&root);
```

Command help:

```rust
use schema_cli::print_command_help;

let command = root.find_sub("greet").unwrap();
print_command_help(command);
```

The help functions print to stdout.

Root help displays:

- root name and long description
- usage
- available commands
- global flags
- help hint

Command help displays:

- command name and long description
- usage
- subcommands
- flags
- required flag marker
- positionals
- required/optional marker

The current help functions use `println!`, so they are not writer-injectable.
For library integrations that need to capture help, a future API should accept
`Write`.

---

## 11. Write a handler

A handler receives `&CommandInput` and returns `Result<String, CliError>`:

```rust
use schema_cli::{CliError, CommandInput};

fn greet(input: &CommandInput) -> Result<String, CliError> {
    let name = input.require_arg(0, "name")?;
    let verbose = input.has_flag("--verbose");

    if verbose {
        Ok(format!("Hello, {name}! (verbose)"))
    } else {
        Ok(format!("Hello, {name}!"))
    }
}
```

Dispatch is application-specific. The crate does not currently provide a
handler registry or `run_once`.

The included Arduino demo has its own private registry and handler map.

Example dispatch:

```rust
use std::collections::HashMap;
use schema_cli::{CliError, CommandInput};

type Handler = fn(&CommandInput) -> Result<String, CliError>;

let mut handlers: HashMap<String, Handler> = HashMap::new();
handlers.insert("greet".to_string(), greet);

let key = input.command_name();
let handler = handlers.get(&key).unwrap();
let output = handler(&input)?;
println!("{output}");
```

---

## 12. Complete calculator example

The current `main.rs` contains a simple Talha calculator.

The schema is built with:

```rust
use schema_cli::{CommandSpec, FlagKind};

fn build_talha_root() -> CommandSpec {
    let operation = |name: &'static str,
                     short: &'static str,
                     long: &'static str| {
        CommandSpec::new(name, short, long)
            .flag(
                "--n1",
                Some("-n1"),
                FlagKind::Value,
                false,
                false,
                "First number",
            )
            .flag(
                "--n2",
                Some("-n2"),
                FlagKind::Value,
                false,
                false,
                "Second number",
            )
            .positional("n1", false, "First number")
            .positional("n2", false, "Second number")
    };

    CommandSpec::new("talha", "Talha CLI", "Simple Talha example")
        .subcommand(operation("add", "Add numbers", "Add two numbers"))
        .subcommand(operation(
            "subtract",
            "Subtract numbers",
            "Subtract two numbers",
        ))
        .subcommand(operation(
            "multiply",
            "Multiply numbers",
            "Multiply two numbers",
        ))
}
```

The calculator accepts two positional numbers:

```text
add 1 1
subtract 5 2
multiply 3 4
```

or two value flags:

```text
add -n1 1 -n2 1
subtract -n1 5 -n2 2
multiply -n1 3 -n2 4
```

The handler conversion uses:

```rust
let n1 = input.get_flag_as::<f64>("--n1")?;
let n2 = input.get_flag_as::<f64>("--n2")?;
```

When both flags are absent, it reads two positionals:

```rust
let n1 = input.positional_args[0].parse::<f64>()?;
let n2 = input.positional_args[1].parse::<f64>()?;
```

The operation is selected by:

```rust
match input.command_name().as_str() {
    "add" => n1 + n2,
    "subtract" => n1 - n2,
    "multiply" => n1 * n2,
    _ => unreachable!(),
}
```

The current `main.rs` behavior is:

- no arguments → Talha interactive loop
- `talha ...` → Talha prefixed command
- `add`, `subtract`, `multiply` → direct Talha operation
- everything else → Arduino demo fallback

Interactive loop:

```text
talha$ add 1 1
add 2

talha$ add -n1 1 -n2 1
add 2

talha$ subtract 5 2
subtract 3

talha$ multiply -n1 3 -n2 4
multiply 12

talha$ quit
```

The loop uses `split_args`, so quoted text can also be tokenized.

---

## 13. Arduino-shaped demo

`schema_cli::demo::run()` runs the included Arduino-CLI-shaped demo.

The demo has:

```text
compile
upload
board list
board attach
core install
core list
lib install
config set
version
```

Commands:

```bash
cargo run --bin schema-cli -- version
cargo run --bin schema-cli -- compile --fqbn arduino:avr:uno ./sketch
cargo run --bin schema-cli -- board list --format json
cargo run --bin schema-cli -- core install arduino:avr
```

The demo handlers are currently stubs.

They return strings rather than invoking:

- `arduino-cli`
- `avr-gcc`
- `avr-objcopy`
- `avrdude`

A real Arduino/AVR application should replace handlers with process calls.

Example process-call shape:

```rust
use std::process::Command;

let output = Command::new("arduino-cli")
    .args([
        "compile",
        "--fqbn",
        "arduino:avr:uno",
        "./sketch",
    ])
    .output()?;
```

The parser and schema remain reusable; only handlers and process errors
change.

---

## 14. Runtime schema architecture

The important architectural difference from `clap` is:

```text
clap:
    derive/builders → compile-time static command model

schema-cli:
    CommandSpec value → runtime data command tree
```

This means a `CommandSpec` can be:

- inspected
- mutated
- constructed by a program
- stored in a variable
- embedded in another application

Current limitations:

- schema strings require `&'static str`
- JSON/YAML/config loading is not implemented
- runtime-owned strings are not yet supported
- there is no schema serializer/deserializer
- public API is not frozen

To fully support JSON/YAML-loaded schemas, schema strings should eventually
be owned strings or `Cow<'static, str>`.

Example future shape:

```rust
pub struct CommandSpec {
    pub name: String,
    pub short: String,
    pub long: String,
    pub subcommands: Vec<CommandSpec>,
    pub flags: Vec<FlagSpec>,
    pub positionals: Vec<PositionalSpec>,
}
```

That change would be a breaking API change.

---

## 15. Current limitations

`0.1.0` is an API-preview prototype.

Not implemented:

- runtime-owned schema strings
- JSON/YAML/config schema loading
- schema serialization
- shell completions
- colored help/errors
- did-you-mean suggestions
- environment-variable fallback
- value enum parser
- writer-injectable help
- real Arduino/AVR handlers
- handler registry in the library
- generic validation callbacks
- extensive fuzzing
- stable API guarantee

The generic parser contains demo-specific `--log-level` validation.

The demo handlers are stubs.

The current parser is usable for experiments, examples, and external
integration tests, but should not yet be marketed as a stable production
framework.

---

## 16. Version plan

Current version:

```text
0.1.0
```

Roadmap:

- `0.1.0`: parser, schema, help, Arduino demo, library/binary structure
- `0.2.0`: runtime-owned schemas, removal of demo-specific parser behavior,
  JSON/YAML/config loading if delivered
- `0.3.0`: completions, colored errors, suggestions, environment fallback,
  validation callbacks
- `0.4.0`: real `arduino-cli` and AVR subprocess handlers
- `1.0.0`: stable API after external use and feedback

These version numbers are a roadmap, not releases that already exist.

---

## 17. Why use `schema-cli`?

Use `schema-cli` when:

- the command tree must live in runtime data
- a CLI is generated, inspected, or mutated
- schemas may eventually be loaded from config
- you want a simple Arduino-CLI-shaped example
- you want to understand parser architecture

Use `clap` when:

- the CLI is static
- derive macros are preferred
- shell completions are required
- colored errors and suggestions are required
- mature validation and ecosystem support are required

`clap` is the practical choice for most static Rust CLIs.

`schema-cli` is the specialized experiment: a runtime-data schema parser with
an Arduino-CLI-shaped demo.

---

## License

Licensed under either:

- MIT
- Apache-2.0

---

IoTNOob — Talha creator
