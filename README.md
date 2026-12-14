# sweep

Sort the top-level files in one folder by extension and optionally by modification month. Run `sweep` for the interactive menu or pass flags for a noninteractive command.

## Download & Install (Windows)

Open [GitHub Releases](https://github.com/23wl/sweep-cli/releases/latest) and choose one download under **Assets** for 64-bit Windows. Neither download requires Rust.

- **Recommended — `sweep-setup.exe`**. Double-click the installer and choose **Install for me only** to install without administrator access. You can also install for all users with administrator approval. Open **Sweep CLI** from Start or the optional desktop shortcut. To run `sweep` by name, open a new terminal.
- **Portable — `sweep-windows-x64.exe`**. Save the file anywhere and double-click it to open the same menu. You can rename it to `sweep.exe`. It leaves PATH and shortcuts unchanged.

Paste the folder you want to organize and press Enter. Choose **1** to preview the moves before confirming.

### Install with Cargo (Rust developers)

From the project directory with a recent stable Rust toolchain and Cargo installed, run

~~~sh
cargo install --path .
sweep --help
~~~

For a preview without installing, use `cargo run -- --path ./Downloads`. Omit `--path` to scan the current directory. Check the working directory before executing, especially inside a source checkout.

## SWEEP-CLI interactive menu

Double-click `sweep.exe` in Explorer or run `sweep` without arguments. The ASCII banner shows **SWEEP-CLI** with `developed by 23wl` centered below it.

Paste a folder path using Explorer's **Copy as path**, type it, or press Enter for the current directory. Sweep strips surrounding double quotes and whitespace and asks again if the path is missing or points to a file. Check the displayed folder before choosing an action.

| Key | Action |
| --- | --- |
| 1 | Preview & Sort by File Type (recommended) |
| 2 | Preview & Sort by File Type + Date (`YYYY-MM` subfolders) |
| 3 | Instant Sort by File Type |
| 4 | Instant Sort by File Type + Date |
| 5 | Undo Last Sweep using `.sweep-manifest.json` |
| 6 | Exit |

Type a number and press Enter. For options 1 and 2, enter **Y** to apply the displayed moves or **N** or Enter to cancel. New files that arrive during confirmation stay put. Options 3 through 5 run immediately without confirmation.

Sweep shows how many files it previewed or moved, then pauses. Type **M** and press Enter to return to the menu for the same folder, or just press Enter to exit.

## Direct CLI flags

Any flag skips the menu. Use `--path DIR` to select a folder and `--by-date` for monthly grouping. Both sort and `--undo` preview by default. Use `--dry-run` to request that explicitly or `--execute` to apply changes. For scripts that previously ran bare `sweep`, use `sweep --dry-run`.

~~~sh
sweep --path ./Downloads --by-date --dry-run
sweep --path ./Downloads --by-date --execute
sweep --path ./Downloads --undo
sweep --path ./Downloads --undo --execute
~~~

A photo modified in March 2026 goes to `Images/2026-03/photo.jpg` with `--by-date` or `Images/photo.jpg` without it. Months use UTC. Extension matching ignores case.

| Folder | Examples |
| --- | --- |
| Images | JPG, PNG, HEIC |
| Documents | PDF, DOCX, TXT |
| Archives | ZIP, TAR, GZ |
| Installers | MSI, EXE, DMG |
| Code | RS, PY, JS |
| Media | MP4, MP3, WAV |
| Other | Unknown extensions and extensionless files |

## Safety and recovery

- Previews create no directories, locks or logs. Separate CLI invocations scan again, so changes between runs can affect the plan. Sweep skips its own running executable.
- Sweep skips subdirectories, dotfiles, symbolic links, non-Unicode filenames and partial downloads ending in `.crdownload`, `.part`, `.tmp`, `.partial` or `.download`. On Windows it also skips hidden files, system files and reparse points.
- Occupied names become `photo_1.jpg`, `photo_2.jpg` and so on, including during undo. Moves require hard links on the same filesystem. Sweep creates the new link before removing the old name. A destination created after planning causes an error without overwriting it.
- Use a trusted folder and avoid concurrent changes. Sweep checks file size and modification time before moving. These checks cannot detect all replacements. A changed file can block undo.
- Each nonempty execution replaces `.sweep-manifest.json` in the selected folder before moving files. Only the latest plan is retained. A successful undo removes the log and leaves empty folders in place. Undo reads the date setting from the log.
- A batch can stop partway through. Inspect the log and preview undo before another sweep. An interruption between linking and unlinking can leave both names present. If `.sweep.lock` remains after a crash, remove it only after confirming no sweep is running in that folder.

## Development

~~~sh
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
~~~

### Build and release for Windows

On x64 Windows, run `.\build-installer.ps1` in PowerShell. It builds `target/release/sweep.exe` and copies it to `dist/sweep-windows-x64.exe`. With Inno Setup 6.3 or newer installed, it also creates `dist/sweep-setup.exe`. Pass `-RequireInstaller` to fail if the compiler is missing.

Push a version tag such as `v0.1.0` to test, build and publish both files on GitHub Releases. To rebuild an existing tag, select **Actions → Windows release → Run workflow** and enter the tag name.
