use crate::schema::{CommandSpec, FlagKind};

pub fn print_root_help(root: &CommandSpec) {
    println!("{} — {}", root.name, root.long);
    println!("\nUsage: {} <command> [flags] [positionals]\n", root.name);
    println!("Available Commands:");
    for c in &root.subcommands {
        println!("  {:<14} {}", c.name, c.short);
    }
    if !root.flags.is_empty() {
        println!("\nGlobal Flags:");
        for f in &root.flags {
            let s = f.short.map(|x| format!("{}, ", x)).unwrap_or_default();
            println!("  {}{:<20} {}", s, f.long, f.help);
        }
    }
    println!("\nUse \"{} <command> --help\" for more information.", root.name);
}

pub fn print_command_help(cmd: &CommandSpec) {
    let pos = cmd.positionals.iter()
        .map(|p| if p.required { format!("<{}>", p.name) } else { format!("[{}]", p.name) })
        .collect::<Vec<_>>()
        .join(" ");
    let usage = if pos.is_empty() {
        format!("Usage: {} [flags]", cmd.name)
    } else {
        format!("Usage: {} [flags] {}", cmd.name, pos)
    };

    println!("{} — {}", cmd.name, cmd.long);
    println!("\n{}\n", usage);
    if !cmd.subcommands.is_empty() {
        println!("Available Commands:");
        for c in &cmd.subcommands {
            println!("  {:<14} {}", c.name, c.short);
        }
    }
    if !cmd.flags.is_empty() {
        println!("\nFlags:");
        for f in &cmd.flags {
            let s = f.short.map(|x| format!("{}, ", x)).unwrap_or_default();
            let kind = match f.kind {
                FlagKind::Bool => "",
                FlagKind::Value => " <value>",
                FlagKind::Repeatable => " <value>...",
            };
            let req = if f.required { " (required)" } else { "" };
            println!("  {}{:<20}{}{} {}", s, f.long, kind, req, f.help);
        }
    }
    if !cmd.positionals.is_empty() {
        println!("\nArguments:");
        for (i, p) in cmd.positionals.iter().enumerate() {
            let req = if p.required { " (required)" } else { " (optional)" };
            println!("  {}: {} — {}{}", i + 1, p.name, p.help, req);
        }
    }
}