//! The machine's folders seen from the library: the Library page sorts the computer's items into the same folders
//! as the Tempest (Kicks ... User 4, Beats 1-9, Projects 1-9), plus `Unsorted` for what comes from no machine folder.
//!
//! This is an index field (`Item::machine_folder`), not the library's own sub-folders (`Move to a folder`, which
//! moves files): a library of 500 sounds keeps every file where it is, and a project's batch keeps its folder. An
//! item nobody filed is shown where it most likely belongs: a sound in its Sound Type (read from its `63` path),
//! anything else in `Unsorted`. Filing is the user's action (`Sort into`, or a fetch into an open folder).

use tempest_proto::flash_file::{BEAT_FOLDERS, PROJECT_FOLDERS};

use super::inspect::SOUND_TYPES;
use super::model::Item;
use super::Library;
use crate::command::Kind;
use crate::error::AppError;

/// The folder of the items that come from no machine folder (the author's word, 28/11/2026).
pub const UNSORTED: &str = "Unsorted";

/// The machine's own folders of a kind, in its order (without Factory: nothing is stored there).
pub fn machine_folders(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Sounds => &SOUND_TYPES,
        Kind::Beats => &BEAT_FOLDERS,
        Kind::Projects => &PROJECT_FOLDERS,
    }
}

/// Whether `name` is a folder the library sorts items of `kind` into.
pub fn is_library_folder(kind: Kind, name: &str) -> bool {
    name == UNSORTED || machine_folders(kind).contains(&name)
}

/// The folder the page shows the item in: the one it was filed in, else its Sound Type, else `Unsorted`.
pub fn machine_folder_of(item: &Item) -> String {
    if let Some(folder) = item
        .machine_folder
        .as_deref()
        .filter(|f| is_library_folder(item.kind, f))
    {
        return folder.to_string();
    }
    let sound_type = item.facets.sound_type.as_str();
    if item.kind == Kind::Sounds && SOUND_TYPES.contains(&sound_type) {
        sound_type.to_string()
    } else {
        UNSORTED.to_string()
    }
}

impl Library {
    /// Files the items `ids` in `folder` (index only: no file moves). Refuses everything when one item cannot go
    /// there (another kind's folder, an auto backup).
    pub fn sort_into(&self, ids: &[String], folder: &str) -> Result<Vec<String>, AppError> {
        self.update(|index| {
            let mut lines = Vec::new();
            for id in ids {
                let item = index
                    .item(id)
                    .ok_or_else(|| AppError::Invalid(format!("no library item \"{id}\"")))?;
                if item.slot {
                    return Err(AppError::Invalid("auto backups are not filed".into()));
                }
                if !is_library_folder(item.kind, folder) {
                    return Err(AppError::Invalid(format!(
                        "\"{folder}\" is not a folder for \"{}\": nothing was sorted",
                        item.name
                    )));
                }
                lines.push(format!(
                    "Sorted \"{}\" into {folder} (was {}). Its file stays {}. To undo: sort it back.",
                    item.name,
                    machine_folder_of(item),
                    item.path
                ));
            }
            for id in ids {
                if let Some(item) = index.item_mut(id) {
                    item.machine_folder = Some(folder.to_string());
                }
            }
            Ok(lines)
        })?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::model::sample_item;

    #[test]
    fn test_machine_folder_of_when_nobody_filed_it_returns_the_sound_type_or_unsorted() {
        let mut kick = sample_item("s1", Kind::Sounds, "Kick.syx", "a");
        kick.facets.sound_type = "Kicks".into();
        let plain = sample_item("s2", Kind::Sounds, "Plain.syx", "b");
        let beat = sample_item("b1", Kind::Beats, "Groove.syx", "c");

        assert_eq!(machine_folder_of(&kick), "Kicks");
        assert_eq!(machine_folder_of(&plain), UNSORTED);
        assert_eq!(machine_folder_of(&beat), UNSORTED);
    }

    #[test]
    fn test_machine_folder_of_when_filed_returns_the_chosen_folder_over_the_sound_type() {
        let mut kick = sample_item("s1", Kind::Sounds, "Kick.syx", "a");
        kick.facets.sound_type = "Kicks".into();
        kick.machine_folder = Some("User 4".into());
        let mut beat = sample_item("b1", Kind::Beats, "Groove.syx", "c");
        beat.machine_folder = Some("Beats 9".into());
        // counter-proof: a folder of another kind (a hand-edited index) is not trusted
        let mut wrong = sample_item("b2", Kind::Beats, "Other.syx", "d");
        wrong.machine_folder = Some("Kicks".into());

        assert_eq!(machine_folder_of(&kick), "User 4");
        assert_eq!(machine_folder_of(&beat), "Beats 9");
        assert_eq!(machine_folder_of(&wrong), UNSORTED);
    }

    #[test]
    fn test_is_library_folder_when_asked_returns_only_the_folders_of_that_kind() {
        assert!(is_library_folder(Kind::Sounds, "User 1"));
        assert!(is_library_folder(Kind::Beats, "Beats 1"));
        assert!(is_library_folder(Kind::Projects, UNSORTED));
        assert!(!is_library_folder(Kind::Beats, "Kicks"));
        assert!(!is_library_folder(Kind::Sounds, "Factory"));
        assert!(!is_library_folder(Kind::Projects, "../x"));
    }
}
