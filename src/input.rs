use std::collections::{HashMap, HashSet};
use std::fmt;
use std::str::FromStr;

use crate::error::CliError;

#[derive(Debug, Default)]
pub struct CommandInput {
    pub command_path: Vec<String>,
    pub positional_args: Vec<String>,
    pub flags: HashSet<String>,
    pub flag_vals: HashMap<String, String>,
    pub repeatable: HashMap<String, Vec<String>>,
}

impl CommandInput {
    pub fn has_flag(&self, name: &str) -> bool { self.flags.contains(name) }
    pub fn get_flag(&self, name: &str) -> Option<&str> {
        self.flag_vals.get(name).map(String::as_str)
    }
    pub fn get_flag_as<T>(&self, name: &str) -> Result<Option<T>, CliError>
    where
        T: FromStr,
        T::Err: fmt::Display,
    {
        match self.flag_vals.get(name) {
            Some(v) => v.parse::<T>().map(Some).map_err(|e| CliError::InvalidFlagValue {
                flag: name.into(), value: v.clone(), reason: e.to_string(),
            }),
            None => Ok(None),
        }
    }
    pub fn require_flag_as<T>(&self, name: &str) -> Result<T, CliError>
    where
        T: FromStr,
        T::Err: fmt::Display,
    {
        self.get_flag_as::<T>(name)?
            .ok_or_else(|| CliError::MissingRequiredFlag(name.into()))
    }
    pub fn require_arg(&self, i: usize, name: &str) -> Result<&str, CliError> {
        self.positional_args.get(i).map(String::as_str)
            .ok_or_else(|| CliError::MissingArg { index: i, name: name.into() })
    }
    pub fn command_name(&self) -> String { self.command_path.join(" ") }
}