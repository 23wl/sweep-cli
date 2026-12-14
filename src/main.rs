#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(unsafe_code)]
mod background;
mod gui;
#[cfg(windows)]
mod tray;
use clap::Parser;
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(
    version,
    about,
    after_help = "Run sweep without arguments to open the desktop dashboard."
)]
struct Cli {
    /// Directory to scan (top level only)
    #[arg(long, value_name = "DIR", default_value = ".")]
    path: PathBuf,
    /// Preview without writing anything (default)
    #[arg(long, conflicts_with = "execute")]
    dry_run: bool,
    /// Apply moves, including when undoing
    #[arg(long)]
    execute: bool,
    /// Group by modification month in UTC (YYYY-MM)
    #[arg(long, conflicts_with = "undo")]
    by_date: bool,
    /// Restore the last sweep in this directory
    #[arg(long)]
    undo: bool,
}

fn main() -> ExitCode {
    if std::env::args_os().nth(1).is_none() {
        return match gui::launch() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                rfd::MessageDialog::new()
                    .set_title("Sweep")
                    .set_description(err.to_string())
                    .show();
                ExitCode::FAILURE
            }
        };
    }
    #[cfg(windows)]
    #[allow(unsafe_code)]
    // SAFETY: AttachConsole accepts this documented sentinel and no pointers.
    unsafe {
        use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
    let args = Cli::parse();
    match sweep::run(&args.path, args.by_date, args.undo, args.execute) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("sweep failed in {:?}: {err}", args.path);
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_defaults_and_conflicts() {
        let args = Cli::try_parse_from(["sweep"]).unwrap();
        assert_eq!(args.path, PathBuf::from("."));
        assert!(!args.execute);
        assert!(Cli::try_parse_from(["sweep", "--execute", "--dry-run"]).is_err());
        assert!(Cli::try_parse_from(["sweep", "--undo", "--by-date"]).is_err());
        assert!(Cli::try_parse_from(["sweep", "--undo", "--execute"]).is_ok());
    }
}
