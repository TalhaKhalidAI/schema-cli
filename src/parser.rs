use std::collections::HashMap;

use crate::error::CliError;
use crate::input::CommandInput;
use crate::schema::{CommandSpec, FlagKind, FlagSpec};

pub fn parse(root: &CommandSpec, parts: &[String]) -> Result<CommandInput, CliError> {
    let mut input = CommandInput::default();
    let mut active_flags: Vec<&FlagSpec> = Vec::new();
    let mut cmd = root;
    let mut i = 0;

    let mut pre_flags: Vec<(String, Option<String>)> = Vec::new();
    while i < parts.len() && parts[i].starts_with('-') && parts[i].len() > 1 {
        let tok = &parts[i];
        let (flag_name, inline_val) = match tok.find('=') {
            Some(eq) => (tok[..eq].to_string(), Some(tok[eq + 1..].to_string())),
            None => (tok.clone(), None),
        };

        let Some(spec) = root.flags.iter().find(|f| {
            f.long == flag_name || f.short == Some(flag_name.as_str())
        }) else {
            return Err(CliError::UnknownFlag {
                flag: flag_name,
                command: root.name.into(),
            });
        };

        match spec.kind {
            FlagKind::Bool => {
                if inline_val.is_some() {
                    return Err(CliError::InvalidFlagValue {
                        flag: spec.long.into(),
                        value: inline_val.unwrap(),
                        reason: "boolean flag does not take a value".into(),
                    });
                }
                pre_flags.push((spec.long.into(), None));
                i += 1;
            }
            FlagKind::Value | FlagKind::Repeatable => {
                let val = match inline_val {
                    Some(v) => {
                        if v.is_empty() {
                            return Err(CliError::MissingFlagValue(spec.long.into()));
                        }
                        i += 1;
                        v
                    }
                    None => {
                        if i + 1 >= parts.len() {
                            return Err(CliError::MissingFlagValue(spec.long.into()));
                        }
                        let v = parts[i + 1].clone();
                        if v.is_empty() {
                            return Err(CliError::MissingFlagValue(spec.long.into()));
                        }
                        i += 2;
                        v
                    }
                };
                pre_flags.push((spec.long.into(), Some(val)));
            }
        }
    }

    while i < parts.len() && !parts[i].starts_with('-') {
        if cmd.subcommands.is_empty() {
            break;
        }

        let tok = &parts[i];
        if let Some(sub) = cmd.find_sub(tok) {
            for f in &cmd.flags {
                if f.persistent {
                    active_flags.push(f);
                }
            }
            input.command_path.push(sub.name.into());
            cmd = sub;
            i += 1;
        } else if input.command_path.is_empty() {
            return Err(CliError::CommandNotFound(tok.clone()));
        } else {
            return Err(CliError::SubCommandNotFound {
                parent: cmd.name.into(),
                given: tok.clone(),
                available: cmd.subcommands.iter().map(|c| c.name.into()).collect(),
            });
        }
    }

    for f in &cmd.flags {
        if f.persistent {
            active_flags.push(f);
        }
    }

    if !cmd.subcommands.is_empty() {
        return Err(CliError::MissingSubCommand {
            parent: cmd.name.into(),
            available: cmd.subcommands.iter().map(|c| c.name.into()).collect(),
        });
    }

    let mut lookup: HashMap<&str, &FlagSpec> = HashMap::new();
    for f in active_flags.iter().copied().chain(cmd.flags.iter()) {
        lookup.insert(f.long, f);
        if let Some(s) = f.short {
            lookup.insert(s, f);
        }
    }

    for (name, val) in pre_flags {
        match val {
            Some(v) => {
                let spec = root.flags.iter().find(|f| f.long == name).unwrap();
                if spec.kind == FlagKind::Repeatable {
                    input.repeatable.entry(name).or_default().push(v);
                } else {
                    input.flag_vals.insert(name, v);
                }
            }
            None => {
                input.flags.insert(name);
            }
        }
    }

    while i < parts.len() {
        let t = &parts[i];

        if t == "--" {
            i += 1;
            while i < parts.len() {
                input.positional_args.push(parts[i].clone());
                i += 1;
            }
            break;
        }

        if t.starts_with('-') && t.len() > 1 {
            if !t.starts_with("--") && !t.contains('=') && t.len() > 2 {
                let short = &t[..2];
                if let Some(spec) = lookup.get(short) {
                    if matches!(spec.kind, FlagKind::Value | FlagKind::Repeatable) {
                        let val = t[2..].to_string();
                        if val.is_empty() {
                            return Err(CliError::MissingFlagValue(spec.long.into()));
                        }
                        if spec.kind == FlagKind::Value {
                            input.flag_vals.insert(spec.long.into(), val);
                        } else {
                            input.repeatable.entry(spec.long.into()).or_default().push(val);
                        }
                        i += 1;
                        continue;
                    }
                }
            }

            let (name, inline_val) = match t.find('=') {
                Some(eq) => (t[..eq].to_string(), Some(t[eq + 1..].to_string())),
                None => (t.clone(), None),
            };

            if !name.starts_with("--")
                && !name.contains('=')
                && name.len() > 2
                && !lookup.contains_key(name.as_str())
            {
                let chars: Vec<char> = name.chars().skip(1).collect();
                let last_idx = chars.len() - 1;
                let mut bundled_ok = true;

                for (idx, ch) in chars.iter().enumerate() {
                    let short = format!("-{}", ch);
                    let Some(spec) = lookup.get(short.as_str()) else {
                        bundled_ok = false;
                        break;
                    };
                    match spec.kind {
                        FlagKind::Bool => {
                            input.flags.insert(spec.long.into());
                        }
                        FlagKind::Value | FlagKind::Repeatable => {
                            if idx != last_idx {
                                bundled_ok = false;
                                break;
                            }
                            if i + 1 >= parts.len() {
                                return Err(CliError::MissingFlagValue(spec.long.into()));
                            }
                            let val = parts[i + 1].clone();
                            if val.is_empty() {
                                return Err(CliError::MissingFlagValue(spec.long.into()));
                            }
                            if spec.kind == FlagKind::Value {
                                input.flag_vals.insert(spec.long.into(), val);
                            } else {
                                input.repeatable.entry(spec.long.into()).or_default().push(val);
                            }
                            i += 1;
                        }
                    }
                }

                if bundled_ok {
                    i += 1;
                    continue;
                }
            }

            let spec = lookup.get(name.as_str()).ok_or_else(|| CliError::UnknownFlag {
                flag: name.clone(),
                command: cmd.name.into(),
            })?;

            match spec.kind {
                FlagKind::Bool => {
                    if inline_val.is_some() {
                        return Err(CliError::InvalidFlagValue {
                            flag: spec.long.into(),
                            value: inline_val.unwrap(),
                            reason: "boolean flag does not take a value".into(),
                        });
                    }
                    input.flags.insert(spec.long.into());
                    i += 1;
                }
                FlagKind::Value => {
                    let val = match inline_val {
                        Some(v) => {
                            if v.is_empty() {
                                return Err(CliError::MissingFlagValue(spec.long.into()));
                            }
                            i += 1;
                            v
                        }
                        None => {
                            if i + 1 >= parts.len() {
                                return Err(CliError::MissingFlagValue(spec.long.into()));
                            }
                            let v = parts[i + 1].clone();
                            if v.is_empty() {
                                return Err(CliError::MissingFlagValue(spec.long.into()));
                            }
                            i += 2;
                            v
                        }
                    };
                    input.flag_vals.insert(spec.long.into(), val);
                }
                FlagKind::Repeatable => {
                    let val = match inline_val {
                        Some(v) => {
                            if v.is_empty() {
                                return Err(CliError::MissingFlagValue(spec.long.into()));
                            }
                            i += 1;
                            v
                        }
                        None => {
                            if i + 1 >= parts.len() {
                                return Err(CliError::MissingFlagValue(spec.long.into()));
                            }
                            let v = parts[i + 1].clone();
                            if v.is_empty() {
                                return Err(CliError::MissingFlagValue(spec.long.into()));
                            }
                            i += 2;
                            v
                        }
                    };
                    input.repeatable.entry(spec.long.into()).or_default().push(val);
                }
            }
        } else {
            input.positional_args.push(t.clone());
            i += 1;
        }
    }

    for f in cmd.flags.iter().chain(active_flags.iter().copied()) {
        if f.required && !input.flag_vals.contains_key(f.long) {
            return Err(CliError::MissingRequiredFlag(f.long.into()));
        }
    }

    if let Some(lvl) = input.get_flag("--log-level") {
        if !["trace", "debug", "info", "warn", "error"].contains(&lvl) {
            return Err(CliError::InvalidFlagValue {
                flag: "--log-level".into(),
                value: lvl.into(),
                reason: "expected trace|debug|info|warn|error".into(),
            });
        }
    }

    let required_count = cmd.positionals.iter().filter(|p| p.required).count();
    if input.positional_args.len() < required_count {
        let missing = cmd.positionals.iter().skip(input.positional_args.len())
            .find(|p| p.required).map(|p| p.name).unwrap_or("?");
        return Err(CliError::MissingArg {
            index: input.positional_args.len(),
            name: missing.into(),
        });
    }
    if input.positional_args.len() > cmd.positionals.len() {
        return Err(CliError::TooManyArgs {
            expected: cmd.positionals.len(),
            got: input.positional_args.len(),
        });
    }

    Ok(input)
}

pub fn split_args(input: &str) -> Result<Vec<String>, CliError> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut escape = false;

    for ch in input.chars() {
        if escape {
            cur.push(ch);
            escape = false;
            continue;
        }
        match ch {
            '\\' if !in_single => escape = true,
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            c if c.is_whitespace() && !in_single && !in_double => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if escape {
        return Err(CliError::InputError("trailing backslash".into()));
    }
    if in_single || in_double {
        return Err(CliError::InputError("unterminated quote".into()));
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::CliError;
    use crate::input::CommandInput;
    use crate::schema::{CommandSpec, FlagKind};

    fn root() -> CommandSpec {
        CommandSpec::new("test", "Test", "Test CLI")
            .flag("--verbose", Some("-v"), FlagKind::Bool, false, true, "Verbose")
            .subcommand(
                CommandSpec::new("run", "Run", "Run task")
                    .flag("--name", Some("-n"), FlagKind::Value, true, false, "Name")
                    .flag("--tag", None, FlagKind::Repeatable, false, false, "Tag")
                    .positional("target", true, "Target"),
            )
    }

    fn p(s: &str) -> Result<CommandInput, CliError> {
        let r = root();
        let parts = split_args(s)?;
        parse(&r, &parts)
    }

    #[test] fn basic_run() {
        let i = p("run -n foo ./target").unwrap();
        assert_eq!(i.command_name(), "run");
        assert_eq!(i.get_flag("--name"), Some("foo"));
        assert_eq!(i.positional_args, vec!["./target"]);
    }

    #[test] fn split_args_handles_quotes() {
        let v = split_args(r#"run -n "two words" ./target"#).unwrap();
        assert_eq!(v, vec!["run", "-n", "two words", "./target"]);
    }

    #[test] fn split_args_rejects_unterminated_quote() {
        assert!(split_args(r#"run -n "oops"#).is_err());
    }

    #[test] fn unknown_command_rejected() {
        assert!(matches!(p("nope").unwrap_err(), CliError::CommandNotFound(_)));
    }

    #[test] fn missing_required_flag() {
        assert!(matches!(p("run ./target").unwrap_err(), CliError::MissingRequiredFlag(_)));
    }

    #[test] fn missing_positional() {
        assert!(matches!(p("run -n foo").unwrap_err(), CliError::MissingArg { index: 0, .. }));
    }

    #[test] fn repeatable_collected() {
        let i = p("run -n foo --tag a --tag b ./t").unwrap();
        assert_eq!(i.repeatable.get("--tag").unwrap().len(), 2);
    }

    #[test] fn attached_short_value() {
        let i = p("run -nfoo ./t").unwrap();
        assert_eq!(i.get_flag("--name"), Some("foo"));
    }

    #[test] fn terminator() {
        let i = p("run -n foo -- -weird").unwrap();
        assert_eq!(i.positional_args, vec!["-weird"]);
    }
}