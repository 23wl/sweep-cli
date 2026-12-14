use std::{
    io::{self, BufRead, Write},
    path::PathBuf,
};

const BANNER: &str = " #####  ##   ##  ######  ######  #####           #####  ##      ######
##      ##   ##  ##      ##      ##  ##         ##      ##        ##
##      ##   ##  ##      ##      ##  ##         ##      ##        ##
 ####   ## # ##  #####   #####   #####   #####  ##      ##        ##
    ##  #######  ##      ##      ##             ##      ##        ##
    ##  ### ###  ##      ##      ##             ##      ##        ##
#####   ##   ##  ######  ######  ##              #####  ######  ######";

const MENU: &str = "[1] Preview & Sort by File Type
    (Recommended - Dry-run preview first, then Y/N prompt to execute)
[2] Preview & Sort by File Type + Date
    (YYYY-MM subfolders - Dry-run preview first, then Y/N prompt to execute)
[3] Instant Sort by File Type (Execute immediately without preview)
[4] Instant Sort by File Type + Date (Execute immediately without preview)
[5] Undo Last Sweep (Restore files from .sweep-manifest.json)
[6] Exit";

#[derive(Debug, PartialEq)]
enum Choice {
    Preview,
    PreviewDated,
    Instant,
    InstantDated,
    Undo,
    Exit,
}

fn parse_choice(line: &str) -> Option<Choice> {
    match line.trim() {
        "1" => Some(Choice::Preview),
        "2" => Some(Choice::PreviewDated),
        "3" => Some(Choice::Instant),
        "4" => Some(Choice::InstantDated),
        "5" => Some(Choice::Undo),
        "6" => Some(Choice::Exit),
        _ => None,
    }
}

fn folder(line: &str) -> PathBuf {
    let path = line.trim().trim_matches('"').trim();
    if path.is_empty() {
        PathBuf::from(".")
    } else {
        PathBuf::from(path)
    }
}

fn prompt(input: &mut impl BufRead, message: &str) -> io::Result<Option<String>> {
    print!("{message} ");
    io::stdout().flush()?;
    let mut line = String::new();
    Ok((input.read_line(&mut line)? != 0).then_some(line))
}

fn confirm(input: &mut impl BufRead) -> io::Result<bool> {
    while let Some(answer) = prompt(input, "Move these files? [y/N]")? {
        match answer.trim().to_ascii_lowercase().as_str() {
            "yes" | "y" => return Ok(true),
            "no" | "n" | "" => return Ok(false),
            _ => println!("Please enter Y or N."),
        }
    }
    Ok(false)
}

pub fn run(input: &mut impl BufRead) -> io::Result<()> {
    let width = BANNER.lines().map(str::len).max().unwrap_or_default();
    println!("{BANNER}\n{:^width$}\n", "developed by 23wl");
    let root = loop {
        let Some(line) = prompt(
            input,
            "Paste or enter folder path (press Enter for current directory):",
        )?
        else {
            return Ok(());
        };
        let path = folder(&line);
        if path.is_dir() {
            break std::path::absolute(path)?;
        }
        println!("Please enter an existing directory. That path is missing or isn't a folder.");
    };
    loop {
        println!("\nFolder: {}\n\n{MENU}\n", root.display());
        let choice = loop {
            let Some(line) = prompt(input, "Choose an action [1-6]:")? else {
                return Ok(());
            };
            if let Some(choice) = parse_choice(&line) {
                break choice;
            }
            println!("Please enter one number from 1 to 6.");
        };
        let result = match choice {
            Choice::Preview | Choice::PreviewDated => {
                sweep::preview_sort(&root, choice == Choice::PreviewDated, || confirm(input))
            }
            Choice::Instant | Choice::InstantDated => {
                sweep::run(&root, choice == Choice::InstantDated, false, true)
            }
            Choice::Undo => sweep::run(&root, false, true, true),
            Choice::Exit => return Ok(()),
        };
        if let Err(error) = result {
            println!("Sweep stopped: {error}");
        }
        loop {
            let Some(line) = prompt(input, "\n[M] Return to menu or press Enter to exit:")? else {
                return Ok(());
            };
            if line.trim().is_empty() {
                return Ok(());
            }
            if line.trim().eq_ignore_ascii_case("m") {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trims_pasted_paths() {
        assert_eq!(folder("  \"My Folder\"  \r\n"), PathBuf::from("My Folder"));
        assert_eq!(folder(r#""D:\My Files\""#), PathBuf::from(r"D:\My Files\"));
        assert_eq!(folder("  \n"), PathBuf::from("."));
    }
    #[test]
    fn accepts_only_single_menu_numbers() {
        use Choice::*;
        for (i, choice) in [Preview, PreviewDated, Instant, InstantDated, Undo, Exit]
            .into_iter()
            .enumerate()
        {
            assert_eq!(parse_choice(&format!(" {}\r\n", i + 1)), Some(choice));
        }
        for invalid in ["", "0", "7", "03", "1 2", "x"] {
            assert_eq!(parse_choice(invalid), None);
        }
    }
    #[test]
    fn cancel_and_eof_leave_files_untouched() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::write(dir.path().join("a.txt"), "test")?;
        for answer in ["n\n\n", "\n\n", ""] {
            let script = format!("{}\n1\n{answer}", dir.path().display());
            run(&mut script.as_bytes())?;
            assert_eq!(std::fs::read_dir(dir.path())?.count(), 1);
        }
        Ok(())
    }
}
