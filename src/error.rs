use std::fmt;

#[derive(Debug)]
pub enum CliError {
    InputError(String),
    CommandNotFound(String),
    SubCommandNotFound { parent: String, given: String, available: Vec<String> },
    MissingSubCommand { parent: String, available: Vec<String> },
    UnknownFlag { flag: String, command: String },
    MissingFlagValue(String),
    MissingRequiredFlag(String),
    InvalidFlagValue { flag: String, value: String, reason: String },
    MissingArg { index: usize, name: String },
    TooManyArgs { expected: usize, got: usize },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::InputError(m) => write!(f, "input error: {m}"),
            CliError::CommandNotFound(c) => write!(f, "command not found: '{c}'"),
            CliError::SubCommandNotFound { parent, given, available } => write!(
                f,
                "unknown subcommand '{given}' for '{parent}'. Available: {}",
                available.join(", ")
            ),
            CliError::MissingSubCommand { parent, available } => write!(
                f,
                "'{parent}' requires a subcommand: {}",
                available.join(", ")
            ),
            CliError::UnknownFlag { flag, command } => {
                write!(f, "unknown flag '{flag}' for '{command}'")
            }
            CliError::MissingFlagValue(f_) => write!(f, "flag '{f_}' requires a value"),
            CliError::MissingRequiredFlag(f_) => write!(f, "missing required flag '{f_}'"),
            CliError::InvalidFlagValue { flag, value, reason } => {
                write!(f, "invalid value '{value}' for flag '{flag}': {reason}")
            }
            CliError::MissingArg { index, name } => {
                write!(f, "missing positional argument '{name}' (index {index})")
            }
            CliError::TooManyArgs { expected, got } => {
                write!(f, "too many positional arguments: expected {expected}, got {got}")
            }
        }
    }
}
impl std::error::Error for CliError {}