use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FORBIDDEN: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const RESERVED: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

/// Why a new folder name is refused (SRS-FR-229).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    Empty,
    Taken,
    BadChar,
    BadEnd,
    Reserved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateError {
    Name(NameError),
    Disk(String),
}

/// The reason codes the window maps to its messages; a disk error is the system's own text.
impl fmt::Display for CreateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CreateError::Name(NameError::Empty) => "empty_name",
            CreateError::Name(NameError::Taken) => "name_taken",
            CreateError::Name(NameError::BadChar) => "bad_char",
            CreateError::Name(NameError::BadEnd) => "bad_end",
            CreateError::Name(NameError::Reserved) => "reserved_name",
            CreateError::Disk(message) => message,
        })
    }
}

/// The same rule on every system, so a folder made on a Mac stays usable on Windows.
pub fn check_name(name: &str) -> Result<(), NameError> {
    if name.is_empty() {
        Err(NameError::Empty)
    } else if name.contains(FORBIDDEN) {
        Err(NameError::BadChar)
    } else if name.ends_with(['.', ' ']) {
        Err(NameError::BadEnd)
    } else if is_reserved(name.split('.').next().unwrap_or(name)) {
        Err(NameError::Reserved)
    } else {
        Ok(())
    }
}

fn is_reserved(stem: &str) -> bool {
    let upper = stem.to_ascii_uppercase();
    RESERVED.contains(&upper.as_str())
        || ((upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.len() == 4
            && matches!(upper.as_bytes()[3], b'1'..=b'9'))
}

/// `create_dir` never overwrites: any entry of that name fails as `AlreadyExists`.
pub fn create_folder(parent: &Path, name: &str) -> Result<PathBuf, CreateError> {
    check_name(name).map_err(CreateError::Name)?;
    let folder = parent.join(name);
    fs::create_dir(&folder).map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => CreateError::Name(NameError::Taken),
        _ => CreateError::Disk(e.to_string()),
    })?;
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn an_empty_name_is_refused() {
        assert_eq!(check_name(""), Err(NameError::Empty));
    }

    #[test]
    fn each_forbidden_character_is_refused() {
        for name in [
            "a/b", "a\\b", "a:b", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b",
        ] {
            assert_eq!(check_name(name), Err(NameError::BadChar), "{name:?}");
        }
    }

    #[test]
    fn a_trailing_dot_or_space_is_refused() {
        for name in ["x.", "x ", "   ", "..", "a.b."] {
            assert_eq!(check_name(name), Err(NameError::BadEnd), "{name:?}");
        }
    }

    #[test]
    fn reserved_windows_names_are_refused_in_any_case_and_with_an_extension() {
        for name in [
            "CON",
            "con",
            "Prn",
            "AUX",
            "nul",
            "COM1",
            "com9",
            "LPT1",
            "lpt9",
            "CON.txt",
            "nul.tar.gz",
        ] {
            assert_eq!(check_name(name), Err(NameError::Reserved), "{name:?}");
        }
    }

    #[test]
    fn ordinary_names_pass() {
        for name in [
            "demo", "a.b", "dự án", "CONsole", "COM10", "LPT0", "my app", ".config", " lead",
        ] {
            assert_eq!(check_name(name), Ok(()), "{name:?}");
        }
    }

    #[test]
    fn creates_the_folder_inside_the_parent() {
        let dir = tempdir().unwrap();
        let made = create_folder(dir.path(), "demo").unwrap();
        assert_eq!(made, dir.path().join("demo"));
        assert!(made.is_dir());
    }

    #[test]
    fn a_taken_name_is_refused_and_the_entry_is_unchanged() {
        let dir = tempdir().unwrap();
        std::fs::create_dir(dir.path().join("folder")).unwrap();
        std::fs::create_dir(dir.path().join("folder").join("inside")).unwrap();
        std::fs::write(dir.path().join("file"), "keep").unwrap();
        for name in ["folder", "file"] {
            assert_eq!(
                create_folder(dir.path(), name),
                Err(CreateError::Name(NameError::Taken)),
                "{name}"
            );
        }
        assert!(dir.path().join("folder").join("inside").is_dir());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("file")).unwrap(),
            "keep"
        );
    }

    #[test]
    fn a_bad_name_creates_nothing() {
        let dir = tempdir().unwrap();
        assert_eq!(
            create_folder(dir.path(), "CON"),
            Err(CreateError::Name(NameError::Reserved))
        );
        assert_eq!(
            create_folder(dir.path(), "x."),
            Err(CreateError::Name(NameError::BadEnd))
        );
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_missing_parent_is_a_disk_error() {
        let dir = tempdir().unwrap();
        assert!(matches!(
            create_folder(&dir.path().join("gone"), "demo"),
            Err(CreateError::Disk(_))
        ));
    }

    #[test]
    fn reason_codes_match_what_the_window_reads() {
        let codes: Vec<String> = [
            NameError::Empty,
            NameError::Taken,
            NameError::BadChar,
            NameError::BadEnd,
            NameError::Reserved,
        ]
        .into_iter()
        .map(|e| CreateError::Name(e).to_string())
        .collect();
        assert_eq!(
            codes,
            [
                "empty_name",
                "name_taken",
                "bad_char",
                "bad_end",
                "reserved_name"
            ]
        );
    }
}
