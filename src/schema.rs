use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlagKind {
    Bool,
    Value,
    Repeatable,
}

#[derive(Clone, Copy, Debug)]
pub struct FlagSpec {
    pub long: &'static str,
    pub short: Option<&'static str>,
    pub kind: FlagKind,
    pub required: bool,
    pub persistent: bool,
    pub help: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct PositionalSpec {
    pub name: &'static str,
    pub required: bool,
    pub help: &'static str,
}

#[derive(Clone)]
pub struct CommandSpec {
    pub name: &'static str,
    pub short: &'static str,
    pub long: &'static str,
    pub subcommands: Vec<CommandSpec>,
    pub flags: Vec<FlagSpec>,
    pub positionals: Vec<PositionalSpec>,
}

impl CommandSpec {
    pub fn new(name: &'static str, short: &'static str, long: &'static str) -> Self {
        Self { name, short, long, subcommands: vec![], flags: vec![], positionals: vec![] }
    }
    pub fn subcommand(mut self, c: CommandSpec) -> Self { self.subcommands.push(c); self }
    pub fn flag(
        mut self, long: &'static str, short: Option<&'static str>,
        kind: FlagKind, required: bool, persistent: bool, help: &'static str,
    ) -> Self {
        self.flags.push(FlagSpec { long, short, kind, required, persistent, help });
        self
    }
    pub fn positional(mut self, name: &'static str, required: bool, help: &'static str) -> Self {
        self.positionals.push(PositionalSpec { name, required, help });
        self
    }
    pub fn find_sub(&self, name: &str) -> Option<&CommandSpec> {
        self.subcommands.iter().find(|c| c.name == name)
    }
}

impl fmt::Debug for CommandSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandSpec")
            .field("name", &self.name)
            .field("subcommands", &self.subcommands.len())
            .field("flags", &self.flags.len())
            .field("positionals", &self.positionals.len())
            .finish()
    }
}