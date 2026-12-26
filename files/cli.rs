//! Minimal command-line interface for the Adobe Xd Starter Plan helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Adobe Xd Starter Plan v1.3.3 - Windows helper\n\
     \n\
     USAGE:\n\
         adobe-xd-starter-plan-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Adobe Xd Starter Plan\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Adobe Xd Starter Plan and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
