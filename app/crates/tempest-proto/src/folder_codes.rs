//! The folder codes of Tempester Main 1.7.1.0 (n°78-n°82, `refs/firmware-main.md`; public issue #10): the one byte
//! that names a folder of the machine in the requests `49` and `4B` and in the counts of `4E`.
//!
//! - `00`-`0D`: the 14 Sound folders (`/S/<folder>`), Kicks first, User 4 last;
//! - `10` Factory, `11`-`19` Beats 1-9, `1A` the root of `/B` (where the machine keeps « Init Beat »);
//! - `20` Factory, `21`-`29` Projects 1-9, `2A` the root of `/P`.
//!
//! The counts of `4E` come in this order: the Sound codes, then the Beat codes, then the Project codes.

/// The 14 Sound folders of the machine's file system, in the order of its table (`refs/firmware-main.md` 3.3).
pub const SOUND_FOLDERS: [&str; 14] = [
    "Kicks",
    "Snares",
    "HiHats",
    "Toms",
    "Cymbals",
    "Percussion",
    "Noise",
    "Bass",
    "Lead",
    "Misc",
    "User 1",
    "User 2",
    "User 3",
    "User 4",
];
/// The machine's own beats and projects (read-only for the app).
pub const FACTORY: &str = "Factory";
/// The name the app gives to the root of `/B` and of `/P`, which holds files besides the folders.
pub const TOP_LEVEL: &str = "Top level";
/// The Beat folders, in code order from `10`.
pub const ALL_BEAT_FOLDERS: [&str; 11] = [
    FACTORY, "Beats 1", "Beats 2", "Beats 3", "Beats 4", "Beats 5", "Beats 6", "Beats 7",
    "Beats 8", "Beats 9", TOP_LEVEL,
];
/// The Project folders, in code order from `20`.
pub const ALL_PROJECT_FOLDERS: [&str; 11] = [
    FACTORY,
    "Projects 1",
    "Projects 2",
    "Projects 3",
    "Projects 4",
    "Projects 5",
    "Projects 6",
    "Projects 7",
    "Projects 8",
    "Projects 9",
    TOP_LEVEL,
];
/// Folders the counts of `4E` cover: 14 + 11 + 11.
pub const COUNTED: usize = SOUND_FOLDERS.len() + ALL_BEAT_FOLDERS.len() + ALL_PROJECT_FOLDERS.len();

const BEAT_BASE: u8 = 0x10;
const PROJECT_BASE: u8 = 0x20;

/// What a folder holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderKind {
    Sound,
    Beat,
    Project,
}

impl FolderKind {
    /// The folders of this kind, in code order.
    pub fn folders(self) -> &'static [&'static str] {
        match self {
            Self::Sound => &SOUND_FOLDERS,
            Self::Beat => &ALL_BEAT_FOLDERS,
            Self::Project => &ALL_PROJECT_FOLDERS,
        }
    }

    fn base(self) -> u8 {
        match self {
            Self::Sound => 0,
            Self::Beat => BEAT_BASE,
            Self::Project => PROJECT_BASE,
        }
    }

    /// The volume letter of its paths: `/S`, `/B`, `/P`.
    fn volume(self) -> char {
        match self {
            Self::Sound => 'S',
            Self::Beat => 'B',
            Self::Project => 'P',
        }
    }
}

const KINDS: [FolderKind; 3] = [FolderKind::Sound, FolderKind::Beat, FolderKind::Project];

/// The code of folder `name` of `kind`; `None` for a name that is not one of its folders.
pub fn folder_code(kind: FolderKind, name: &str) -> Option<u8> {
    let index = kind.folders().iter().position(|f| *f == name)?;
    u8::try_from(index).ok().map(|i| kind.base() + i)
}

/// The kind and name of folder `code`; `None` for a code the machine refuses (`4F 49 01`).
pub fn folder_at(code: u8) -> Option<(FolderKind, &'static str)> {
    KINDS.iter().find_map(|kind| {
        let index = usize::from(code.checked_sub(kind.base())?);
        kind.folders().get(index).map(|name| (*kind, *name))
    })
}

/// Every folder code, in the order of the counts of `4E`.
pub fn counted_codes() -> impl Iterator<Item = u8> {
    KINDS.iter().flat_map(|kind| {
        let base = kind.base();
        (0..kind.folders().len()).map(move |i| base + i as u8)
    })
}

/// The path of file `name` in folder `code`, as the machine builds it: `/S/Kicks/<name>`, `/B/Beats 3/<name>`, or
/// `/B/<name>` at the root.
pub fn file_path(code: u8, name: &str) -> Option<String> {
    let (kind, folder) = folder_at(code)?;
    let volume = kind.volume();
    Some(if folder == TOP_LEVEL {
        format!("/{volume}/{name}")
    } else {
        format!("/{volume}/{folder}/{name}")
    })
}

/// The folder code and the file name of `path` (the inverse of `file_path`); `None` for any other path.
pub fn split_file_path(path: &str) -> Option<(u8, &str)> {
    let kind = KINDS
        .iter()
        .find(|k| path.starts_with(&format!("/{}/", k.volume())))?;
    let rest = &path[3..];
    let (code, name) = match rest.split_once('/') {
        Some((folder, name)) => (
            folder_code(*kind, folder).filter(|_| folder != TOP_LEVEL)?,
            name,
        ),
        None => (folder_code(*kind, TOP_LEVEL)?, rest),
    };
    (!name.is_empty() && !name.contains('/')).then_some((code, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_folder_code_when_each_kind_asked_returns_the_firmware_codes() {
        assert_eq!(folder_code(FolderKind::Sound, "Kicks"), Some(0x00));
        assert_eq!(folder_code(FolderKind::Sound, "User 4"), Some(0x0D));
        assert_eq!(folder_code(FolderKind::Beat, FACTORY), Some(0x10));
        assert_eq!(folder_code(FolderKind::Beat, "Beats 9"), Some(0x19));
        assert_eq!(folder_code(FolderKind::Beat, TOP_LEVEL), Some(0x1A));
        assert_eq!(folder_code(FolderKind::Project, FACTORY), Some(0x20));
        assert_eq!(folder_code(FolderKind::Project, "Projects 1"), Some(0x21));
        assert_eq!(folder_code(FolderKind::Project, TOP_LEVEL), Some(0x2A));
        // counter-proof: a folder of another kind has no code there
        assert_eq!(folder_code(FolderKind::Beat, "Kicks"), None);
        assert_eq!(folder_code(FolderKind::Sound, FACTORY), None);
    }

    #[test]
    fn test_folder_at_when_codes_between_the_tables_returns_none() {
        for code in [0x0E, 0x0F, 0x1B, 0x1F, 0x2B, 0x30, 0x7F, 0xFF] {
            assert_eq!(folder_at(code), None, "{code:02X}");
        }
        assert_eq!(folder_at(0x1A), Some((FolderKind::Beat, TOP_LEVEL)));
        assert_eq!(folder_at(0x0D), Some((FolderKind::Sound, "User 4")));
    }

    #[test]
    fn test_counted_codes_when_listed_returns_36_codes_in_the_answer_order() {
        let codes: Vec<u8> = counted_codes().collect();

        assert_eq!(codes.len(), COUNTED);
        assert_eq!(COUNTED, 36);
        assert_eq!(&codes[12..16], &[0x0C, 0x0D, 0x10, 0x11]);
        assert_eq!(&codes[23..27], &[0x19, 0x1A, 0x20, 0x21]);
        assert_eq!(codes[35], 0x2A);
        assert!(codes.iter().all(|c| folder_at(*c).is_some()));
    }

    #[test]
    fn test_file_path_when_built_returns_the_machine_path_and_splits_back() {
        for (code, name, path) in [
            (0x02, "Hat 1", "/S/HiHats/Hat 1"),
            (0x13, "TPTEST B", "/B/Beats 3/TPTEST B"),
            (0x1A, "Init Beat", "/B/Init Beat"),
            (0x20, "Demo", "/P/Factory/Demo"),
            (0x2A, "Song", "/P/Song"),
        ] {
            assert_eq!(file_path(code, name).as_deref(), Some(path));
            assert_eq!(split_file_path(path), Some((code, name)), "{path}");
        }
    }

    #[test]
    fn test_split_file_path_when_not_a_machine_file_returns_none() {
        for path in [
            "/S/Kicks/",
            "/S/Nowhere/x",
            "/S/x",
            "/B/Top level/x",
            "/B/Beats 1/a/b",
            "/X/Beats 1/x",
            "B/Beats 1/x",
            "",
        ] {
            assert_eq!(split_file_path(path), None, "{path:?}");
        }
    }
}
