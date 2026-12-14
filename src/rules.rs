use super::category;
use std::{collections::BTreeMap, fs, io, path::PathBuf};
use tempfile::NamedTempFile;

#[derive(Clone, Default, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
pub struct Rules(BTreeMap<String, String>);

pub(crate) fn validate_folder(folder: &str) -> io::Result<()> {
    let upper = folder.to_ascii_uppercase();
    if folder.is_empty()
        || folder.trim() != folder
        || !folder
            .chars()
            .all(|c| c.is_alphanumeric() || " _-".contains(c))
        || matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            upper
                .strip_prefix(prefix)
                .is_some_and(|n| n.chars().count() == 1 && n.starts_with(char::is_numeric))
        })
    {
        return Err(io::Error::other(
            "Use a single folder name with letters, digits, spaces, - or _",
        ));
    }
    Ok(())
}

impl Rules {
    pub fn entries(&self) -> impl Iterator<Item = (&String, &String)> {
        self.0.iter()
    }
    pub fn remove(&mut self, ext: &str) {
        self.0.remove(ext);
    }
    pub fn set(&mut self, ext: &str, folder: &str) -> io::Result<()> {
        let ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
        if ext.is_empty()
            || !ext
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_+-".contains(c))
            || category(&format!("x.{ext}")).is_none()
        {
            return Err(io::Error::other("Enter a valid, non-temporary extension"));
        }
        validate_folder(folder)?;
        self.0.insert(ext, folder.into());
        Ok(())
    }
    pub(crate) fn lookup(&self, path: &std::path::Path) -> Option<String> {
        self.0
            .get(&path.extension()?.to_str()?.to_ascii_lowercase())
            .cloned()
    }
    pub fn path() -> io::Result<PathBuf> {
        Ok(dirs::config_dir()
            .ok_or_else(|| io::Error::other("Config directory unavailable"))?
            .join("sweep")
            .join("sweep-rules.json"))
    }
    pub fn load() -> io::Result<Self> {
        let file = match fs::File::open(Self::path()?) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let raw: BTreeMap<String, String> = serde_json::from_reader(file)?;
        let mut rules = Self::default();
        for (e, f) in raw {
            rules.set(&e, &f)?;
        }
        Ok(rules)
    }
    pub fn save(&self) -> io::Result<()> {
        let path = Self::path()?;
        let dir = path.parent().unwrap();
        fs::create_dir_all(dir)?;
        let mut file = NamedTempFile::new_in(dir)?;
        serde_json::to_writer_pretty(&mut file, self)?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    }
}
