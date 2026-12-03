use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

fn deneb_stem(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .take(80)
        .map(|character| {
            if r#"<>:"/\|?*"#.contains(character) || character.is_control() {
                '-'
            } else {
                character
            }
        })
        .collect();
    let stem =
        cleaned.trim_matches(|character: char| character == '.' || character.is_whitespace());
    let device = stem.split('.').next().unwrap_or("").to_ascii_uppercase();
    if stem.is_empty() {
        "Modèle Deneb".into()
    } else if matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((device.starts_with("COM") || device.starts_with("LPT"))
            && matches!(
                device.get(3..),
                Some("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")
            ))
    {
        format!("Modèle {stem}")
    } else {
        stem.to_owned()
    }
}

pub fn save_deneb(folder: &Path, title: &str, contents: &str) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let stem = deneb_stem(title);
    for attempt in 1..=999 {
        let name = if attempt == 1 {
            stem.clone()
        } else {
            format!("{stem} ({attempt})")
        };
        let path = folder.join(format!("{name}.deneb.json"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                if let Err(error) = file.write_all(contents.as_bytes()) {
                    drop(file);
                    let _ = fs::remove_file(&path);
                    return Err(error);
                }
                return Ok(path);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "trop de fichiers portent ce nom",
    ))
}

/// A GitHub release link made only of URL-safe characters: `https://github.com/<owner>/<repo>/releases/...`.
pub fn is_release_link(url: &str) -> bool {
    let Some(path) = url.strip_prefix("https://github.com/") else {
        return false;
    };
    let mut segments = path.split('/');
    let named = |segment: Option<&str>| {
        segment.is_some_and(|name| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || "-_.".contains(character))
        })
    };
    named(segments.next())
        && named(segments.next())
        && segments.next() == Some("releases")
        && url.len() <= 512
        && !url.contains("..")
        && url
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_.~/%:+".contains(character))
}

/// Opens a release link in the default browser, without a shell.
pub fn open_release(url: &str) -> io::Result<()> {
    if !is_release_link(url) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "lien de mise à jour refusé",
        ));
    }
    std::process::Command::new("explorer.exe")
        .arg(url)
        .spawn()
        .map(drop)
}

/// The author's public pages, the only other addresses the app may open.
pub const AUTHOR_LINKS: [(&str, &str); 3] = [
    ("github", "https://github.com/7ehsaCodes/najm-studio"),
    ("linkedin", "https://www.linkedin.com/in/hichamabbouz/"),
    ("instagram", "https://www.instagram.com/7ehsa/"),
];

/// Opens one of the author's pages by name; any other name is refused.
pub fn open_author_link(name: &str) -> io::Result<()> {
    let (_, url) = AUTHOR_LINKS
        .iter()
        .find(|(key, _)| *key == name)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "lien inconnu"))?;
    std::process::Command::new("explorer.exe")
        .arg(url)
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_author_links_can_be_opened() {
        assert!(open_author_link("https://evil.example").is_err());
        assert!(open_author_link("").is_err());
        assert!(
            AUTHOR_LINKS
                .iter()
                .all(|(_, url)| url.starts_with("https://"))
        );
    }

    #[test]
    fn only_plain_github_release_links_are_opened() {
        assert!(is_release_link(
            "https://github.com/najm/studio/releases/download/v0.2.0/NAJM.Studio_0.2.0_x64-setup.exe"
        ));
        assert!(is_release_link(
            "https://github.com/najm/studio/releases/tag/v0.2.0"
        ));
        assert!(!is_release_link("https://github.com/najm/studio/issues/1"));
        assert!(!is_release_link(
            "https://github.com.evil/najm/studio/releases/x"
        ));
        assert!(!is_release_link(
            "https://github.com/najm/studio/releases/x\" & calc"
        ));
        assert!(!is_release_link(
            "https://github.com/najm/studio/releases/x?y=1&z=2"
        ));
        assert!(!is_release_link("file:///C:/Windows/System32/calc.exe"));
        assert!(!is_release_link("https://github.com//studio/releases/x"));
        assert!(!is_release_link(
            "https://github.com/najm/studio/releases/../../evil/repo"
        ));
    }

    #[test]
    fn deneb_file_names_are_safe_and_existing_exports_stay_untouched() {
        let folder = std::env::temp_dir().join(format!("najm-deneb-{}", std::process::id()));
        let first = save_deneb(&folder, "Budget / réel", "{}").unwrap();
        let next = save_deneb(&folder, "Budget / réel", "{\"v\":1}").unwrap();
        assert_eq!(first.file_name().unwrap(), "Budget - réel.deneb.json");
        assert_eq!(next.file_name().unwrap(), "Budget - réel (2).deneb.json");
        assert_eq!(fs::read_to_string(&first).unwrap(), "{}");
        assert_eq!(deneb_stem("CON"), "Modèle CON");
        assert_eq!(deneb_stem("..."), "Modèle Deneb");
        fs::remove_file(first).unwrap();
        fs::remove_file(next).unwrap();
        fs::remove_dir(folder).unwrap();
    }
}
