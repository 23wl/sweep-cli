# sweep

Sort the top-level files in one folder by extension and optionally by modification month. **Every command previews changes unless you pass `--execute`**, including undo.

## Install

From the project directory with a recent stable Rust toolchain and Cargo installed, run

~~~sh
cargo install --path .
sweep --help
~~~

For a preview without installing, use `cargo run -- --path ./Downloads`. Omit `--path` to scan the current directory. Check the working directory before executing, especially inside a source checkout.

## Example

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

- Previews create no directories, locks or logs. Execution scans again, so changes between runs can affect the plan.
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
