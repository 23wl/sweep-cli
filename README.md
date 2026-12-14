# Sweep

Sweep organizes the top-level files in one folder by type and optionally by modification month. Double-click **Sweep** to open the desktop dashboard. Pass flags to the same executable for command-line use.

![Sweep dashboard with a sample Downloads folder](docs/dashboard.png)

## Windows x64

Open **dist/sweep.exe** or run **dist/sweep-setup.exe** after building locally. Published builds are listed under **Assets** on [GitHub Releases](https://github.com/23wl/sweep-cli/releases/latest). Older releases may still use the console menu.

- **sweep-setup.exe** adds a Start menu shortcut, an optional desktop shortcut and CLI access in new terminals. Choose a per-user installation to install without administrator access.
- **sweep.exe** runs directly without installation. The release build opens without a console window.

## Dashboard

1. Choose Downloads, Desktop, Documents or **Browse Folder...**, or drop a folder anywhere on Sweep. The dashboard starts with a read-only preview.
2. Review the category counts and planned moves. **Group by Date** adds a YYYY-MM subfolder using the modification time in UTC. Hover a row to see its full destination. **Preview** refreshes the list.
3. Search by filename or destination. Clear the search before selecting **Sweep Now**, which applies the entire preview. Files arriving after preview stay in place until the next scan unless Auto-Watch is enabled.
4. **Undo Last Sweep** immediately restores the most recent batch in this folder. Hover the status bar to see recent messages.

## Advanced & Rules

![Default categories and a custom rule for JAR files](docs/rules.png)

Enter an extension such as **jar** and a folder such as **Mods**, then choose **Save rule**. The rule applies to the dashboard, Auto-Watch and CLI. Saving the same extension replaces its mapping. **Delete** restores the default. Folder names may contain letters, digits, spaces, underscores and hyphens. Rules are stored in %APPDATA%\sweep\sweep-rules.json on Windows. Changing a rule leaves earlier moves undoable.

## Auto-Watch and the Windows tray

Enable **Auto-Watch Folder** to move new or changed files automatically. Sweep takes a snapshot when enabled or resumed, leaving existing unchanged files alone. It polls every half second and waits for two seconds of stable size and modification time. It retries busy files and skips partial downloads. A long pause in an unlocked download can look like completion.

Minimize to keep watching from the Windows tray. Use **Open Sweep**, **Pause/Resume Auto-Watch** or **Quit** from the tray menu. Changing folders or undoing stops the watcher. Closing the window exits Sweep. Watching starts off each time the app launches.

**Each automatic batch replaces the previous undo record.** Pause watching before reviewing an undo.

## Command line

Any flag selects CLI mode. The default path is the current directory. Sort and undo both preview unless you pass --execute. For Windows shells that return immediately for GUI executables, pipe output to Out-Host in PowerShell to wait for completion.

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

## Build locally

Use a recent stable Rust MSVC toolchain with the Windows SDK. Install Inno Setup 6.3 or newer to build the installer.

~~~powershell
cargo fmt --check
cargo check --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --release --locked
.\build-installer.ps1 -RequireInstaller
~~~

The Rust desktop app uses eframe and egui, the native rfd picker and tray-icon on Windows. The build script copies the release binary into dist and compiles installer/sweep.iss locally.
