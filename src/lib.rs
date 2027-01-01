//! Declarative schema-driven CLI parser.
//!
//! # Quick start
//! ```
//! use schema_cli::{CommandSpec, FlagKind, parse, split_args};
//!
//! let root = CommandSpec::new("demo", "Demo CLI", "A demo")
//!     .flag("--verbose", Some("-v"), FlagKind::Bool, false, true, "Verbose")
//!     .subcommand(
//!         CommandSpec::new("greet", "Greet", "Say hello")
//!             .positional("name", true, "Person to greet"),
//!     );
//!
//! let parts = split_args("greet world").unwrap();
//! let input = parse(&root, &parts).unwrap();
//! assert_eq!(input.positional_args, vec!["world"]);
//! ```

pub mod error;
pub mod schema;
pub mod input;
pub mod parser;
pub mod help;
pub mod demo;

pub use error::CliError;
pub use schema::{FlagKind, FlagSpec, PositionalSpec, CommandSpec};
pub use input::CommandInput;
pub use parser::{parse, split_args};
pub use help::{print_root_help, print_command_help};