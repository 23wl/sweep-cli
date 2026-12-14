use super::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn collision_numbering_preserves_extension() {
    assert_eq!(numbered("photo.jpg", 0), "photo.jpg");
    assert_eq!(numbered("photo.jpg", 1), "photo_1.jpg");
    assert_eq!(numbered("README", 2), "README_2");
    assert_eq!(numbered("archive.tar.gz", 1), "archive.tar_1.gz");
}

#[test]
fn category_detection_is_case_insensitive_and_skips_partials() {
    assert_eq!(category("a.JpG"), Some("Images"));
    assert_eq!(category("a.PDF"), Some("Documents"));
    assert_eq!(category("a.zip"), Some("Archives"));
    assert_eq!(category("a.crdownload"), None);
    assert_eq!(category(".hidden.jpg"), None);
}

#[test]
fn dry_run_does_not_modify_files_or_create_dirs() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("photo.jpg");
    fs::write(&file, b"x").unwrap();
    run(dir.path(), false, false, false).unwrap();
    assert!(file.exists());
    assert!(!dir.path().join("Images").exists());
    assert!(!dir.path().join(LOG).exists());
}

#[test]
fn execute_and_undo_round_trip() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("report.pdf");
    fs::write(&file, b"x").unwrap();
    run(dir.path(), false, false, true).unwrap();
    assert!(!file.exists());
    assert!(dir.path().join("Documents/report.pdf").exists());
    run(dir.path(), false, true, true).unwrap();
    assert!(file.exists());
    assert!(!dir.path().join(LOG).exists());
}
#[test]
fn collisions_in_both_directions_keep_existing_contents() -> io::Result<()> {
    let temp = tempdir()?;
    let root = temp.path();
    fs::create_dir(root.join("Images"))?;
    fs::write(root.join("Images/a.jpg"), "first")?;
    fs::write(root.join("Images/a_1.jpg"), "second")?;
    fs::write(root.join("a.jpg"), "third")?;
    run(root, false, false, true)?;
    assert_eq!(fs::read(root.join("Images/a_2.jpg"))?, b"third");
    run(root, false, false, true)?;
    fs::write(root.join("a.jpg"), "new")?;
    run(root, false, true, false)?;
    assert!(!root.join("a_1.jpg").exists());
    run(root, false, true, true)?;
    for (name, contents) in [
        ("Images/a.jpg", "first"),
        ("Images/a_1.jpg", "second"),
        ("a.jpg", "new"),
        ("a_1.jpg", "third"),
    ] {
        assert_eq!(fs::read_to_string(root.join(name))?, contents);
    }
    Ok(())
}

#[test]
fn dated_move_uses_mtime_and_skips_hidden_and_partial_files() -> io::Result<()> {
    let temp = tempdir()?;
    let root = temp.path();
    let skipped = [".git", ".secret", "a.tmp", "x.PART", "movie.crdownload"];
    for name in skipped {
        fs::write(root.join(name), "ignored")?;
    }
    File::create(root.join("a.rs"))?.set_modified(std::time::UNIX_EPOCH)?;
    run(root, true, false, true)?;
    assert!(root.join("Code/1970-01/a.rs").exists());
    for name in skipped {
        assert!(root.join(name).exists());
    }
    run(root, false, true, true)?;
    assert!(root.join("a.rs").exists());
    assert_eq!(month(-1)?, "1969-12");
    assert_eq!(month(951_782_400_000_000_000)?, "2000-02");
    assert_eq!(month(951_868_800_000_000_000)?, "2000-03");
    Ok(())
}

#[test]
fn undo_rejects_changes_before_restoring_any_file() -> io::Result<()> {
    let temp = tempdir()?;
    let root = temp.path();
    fs::write(root.join("a.txt"), "a")?;
    fs::write(root.join("b.txt"), "b")?;
    run(root, false, false, true)?;
    fs::write(root.join("Documents/b.txt"), "changed")?;
    assert!(run(root, false, true, true).is_err());
    assert!(root.join("Documents/a.txt").exists());
    assert!(root.join(LOG).exists());
    Ok(())
}

#[test]
fn manifest_paths_are_restricted_to_single_names() {
    for name in [
        "../escape",
        "sub/file",
        "/absolute",
        ".sweep-manifest.json",
        ".",
        "..",
    ] {
        assert_eq!(category(name), None);
    }
}

#[test]
fn custom_plan_survives_rule_removal_and_excludes_late_files() -> io::Result<()> {
    let d = tempdir()?;
    let root = d.path();
    fs::write(root.join("game.JAR"), "new")?;
    let mut rules = Rules::default();
    rules.set(".Jar", "Mods")?;
    let plan = Plan::scan(root, false, &rules)?;
    assert_eq!(plan.rows().next().unwrap().1, Path::new("Mods/game.JAR"));
    fs::write(root.join("late.jpg"), "late")?;
    assert_eq!(plan.execute()?, 1);
    assert!(root.join("late.jpg").exists());
    rules.remove("jar");
    assert_eq!(undo(root)?, 1);
    assert!(root.join("game.JAR").exists());
    Ok(())
}

#[test]
fn unsafe_custom_folders_and_partial_overrides_are_rejected() {
    let mut rules = Rules::default();
    for folder in [
        "..",
        "C:/escape",
        "a/b",
        r"a\b",
        ".hidden",
        "NUL",
        "COM1",
        "",
    ] {
        assert!(rules.set("jar", folder).is_err());
    }
    for ext in ["tmp", "PART", "partial", "download", "crdownload"] {
        assert!(rules.set(ext, "Mods").is_err());
    }
}

#[test]
fn stale_preview_cannot_overwrite_a_new_destination() -> io::Result<()> {
    let d = tempdir()?;
    let root = d.path();
    fs::write(root.join("a.jpg"), "original")?;
    let plan = Plan::scan(root, false, &Rules::default())?;
    fs::create_dir(root.join("Images"))?;
    fs::write(root.join("Images/a.jpg"), "late")?;
    assert!(plan.execute().is_err());
    assert_eq!(fs::read(root.join("Images/a.jpg"))?, b"late");
    assert!(root.join("a.jpg").exists());
    assert!(!root.join(LOG).exists());
    Ok(())
}
