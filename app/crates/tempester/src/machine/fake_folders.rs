//! The fake machine's folders, as the stock receivers fill them and as Tempester Main 1.7.1.0 reports them
//! (`tempest_proto::machine_files`, `tempest_proto::folder_codes`): a `63` stores its sound under `/S/<folder>/<name>`,
//! a `62` or `61` its file under `/B/...` or `/P/...` (an existing name is replaced, as on the author's Tempest). From
//! 1.7.1.0 the machine answers a `63` with a status, lists any folder (`49`), sends a file back by name (`4B`: the
//! `63`, or the `62` / `61` as it was stored) and counts every folder (`4D`). The top level of `/B` holds
//! « Init Beat », as on the machine. From 1.7.2.0 it deletes one file of a user folder (`48`, n°85) and answers its
//! status, the refusals in the machine's order: the folder (`01`), the name (`06`), then « not now » (`05`).

use std::collections::BTreeMap;

use tempest_proto::beat::{self, PADS};
use tempest_proto::flash_file::{self, decode_file, CMD_BEAT_FILE, CMD_PROJECT_FILE};
use tempest_proto::folder_codes::{
    counted_codes, file_path, folder_at, split_file_path, FolderKind, COUNTED,
};
use tempest_proto::machine_files::{
    self, decode_delete_request, decode_file_request, encode_counts, encode_list, FilesError,
    FolderChunk, BAD_FOLDER, BAD_HEADER_OR_OPEN, BAD_PATH_OR_NAME, CHUNK, CMD_COUNT_REQUEST,
    CMD_DELETE_REQUEST, CMD_FILE_REQUEST, CMD_LIST_REQUEST, REFUSED_NOW, STORED,
};
use tempest_proto::sound::Sound;
use tempest_proto::sound_message::{self, CMD_SOUND_FILE};

/// The longest path the 1.7.1.0 receiver takes (n°77): 63 bytes.
const MAX_PATH: usize = 63;

/// What a folder holds: a sound, or a beat or project file message as received.
#[derive(Debug, Clone)]
enum Content {
    Sound(Sound),
    File(Vec<u8>),
}

/// The files of each folder code, in the order they were stored.
#[derive(Debug)]
pub(super) struct FakeFolders {
    folders: BTreeMap<u8, Vec<(Vec<u8>, Content)>>,
}

impl Default for FakeFolders {
    fn default() -> Self {
        let mut folders = Self {
            folders: counted_codes().map(|code| (code, Vec::new())).collect(),
        };
        let sounds: [Sound; PADS] = std::array::from_fn(|_| Sound::with_defaults());
        let init = beat::synthetic_beat_data("Init Beat", &[], 0, &sounds);
        if let Ok(message) = flash_file::file_message(CMD_BEAT_FILE, "/B/Init Beat", &init) {
            folders.store_file(&message);
        }
        folders
    }
}

impl FakeFolders {
    /// Stores the sound of a received `63` file named `path`; returns its status code (what 1.7.1.0 answers).
    pub(super) fn store(&mut self, path: &str, sound: Sound) -> u8 {
        if path.is_empty() || path.len() > MAX_PATH {
            return BAD_PATH_OR_NAME;
        }
        if let Some((code, name)) =
            split_file_path(path).filter(|(c, _)| kind_of(*c) == Some(FolderKind::Sound))
        {
            self.put(code, name.as_bytes(), Content::Sound(sound));
        }
        STORED
    }

    /// Stores a received `62` or `61` under the path it names; true when `message` is one (the machine answers
    /// nothing either way).
    pub(super) fn store_file(&mut self, message: &[u8]) -> bool {
        let Ok(file) = decode_file(message) else {
            return false;
        };
        let wanted = match file.command {
            CMD_PROJECT_FILE => FolderKind::Project,
            _ => FolderKind::Beat,
        };
        let path = String::from_utf8_lossy(&file.path).to_string();
        if let Some((code, name)) =
            split_file_path(&path).filter(|(c, _)| kind_of(*c) == Some(wanted))
        {
            self.put(code, name.as_bytes(), Content::File(message.to_vec()));
        }
        true
    }

    fn put(&mut self, code: u8, name: &[u8], content: Content) {
        let Some(files) = self.folders.get_mut(&code) else {
            return;
        };
        match files.iter_mut().find(|(n, _)| n == name) {
            Some(file) => file.1 = content,
            None => files.push((name.to_vec(), content)),
        }
    }

    /// The answer of 1.7.1.0 to `sysex` when it is a `49`, a `4B` or a `4D`; `None` for any other message.
    pub(super) fn answer(&self, sysex: &[u8]) -> Option<Vec<u8>> {
        match sysex.get(3).copied() {
            Some(CMD_LIST_REQUEST) => Some(self.list(sysex)),
            Some(CMD_FILE_REQUEST) => Some(self.file(sysex)),
            Some(CMD_COUNT_REQUEST) => Some(self.counts(sysex)),
            _ => None,
        }
    }

    /// The status 1.7.2.0 answers to the delete request `sysex`, the file removed when it says `00`. `busy`: the
    /// sequencer plays or a screen other than a main page is up, which the machine tells (`05`) after its checks of
    /// the folder and of the name and before it looks for the file. Names match without case, as on the machine.
    pub(super) fn delete(&mut self, sysex: &[u8], busy: bool) -> Vec<u8> {
        let code = match decode_delete_request(sysex) {
            Err(FilesError::BadName) => BAD_PATH_OR_NAME,
            Err(_) => BAD_FOLDER,
            Ok(_) if busy => REFUSED_NOW,
            Ok((folder, name)) => {
                let files = self.folders.get_mut(&folder);
                let at = files
                    .as_ref()
                    .and_then(|f| f.iter().position(|(n, _)| n.eq_ignore_ascii_case(&name)));
                match (files, at) {
                    (Some(files), Some(at)) => {
                        files.remove(at);
                        STORED
                    }
                    _ => BAD_HEADER_OR_OPEN,
                }
            }
        };
        machine_files::status(CMD_DELETE_REQUEST, code)
    }

    fn list(&self, sysex: &[u8]) -> Vec<u8> {
        let [_, _, _, _, code, s1, s0, 0xF7] = sysex else {
            return machine_files::status(CMD_LIST_REQUEST, BAD_FOLDER);
        };
        let Some(files) = self.folders.get(code) else {
            return machine_files::status(CMD_LIST_REQUEST, BAD_FOLDER);
        };
        let start = usize::from(*s1) << 7 | usize::from(*s0);
        encode_list(&FolderChunk {
            folder: *code,
            total: files.len(),
            start,
            names: files
                .iter()
                .skip(start)
                .take(CHUNK)
                .map(|(n, _)| n.clone())
                .collect(),
        })
    }

    fn file(&self, sysex: &[u8]) -> Vec<u8> {
        let Ok((code, name)) = decode_file_request(sysex) else {
            return machine_files::status(CMD_FILE_REQUEST, BAD_PATH_OR_NAME);
        };
        let found = self
            .folders
            .get(&code)
            .and_then(|files| files.iter().find(|(n, _)| *n == name));
        match found {
            Some((name, Content::Sound(sound))) => {
                let text = String::from_utf8_lossy(name);
                file_path(code, &text)
                    .and_then(|path| sound_message::encode_file(&path, sound).ok())
                    .unwrap_or_else(|| machine_files::status(CMD_FILE_REQUEST, BAD_PATH_OR_NAME))
            }
            Some((_, Content::File(message))) => message.clone(),
            None => machine_files::status(CMD_FILE_REQUEST, BAD_HEADER_OR_OPEN),
        }
    }

    fn counts(&self, sysex: &[u8]) -> Vec<u8> {
        if sysex.get(4..) != Some(&[0x00, 0xF7][..]) {
            return machine_files::status(CMD_COUNT_REQUEST, BAD_FOLDER);
        }
        let mut counts = [None; COUNTED];
        for (slot, code) in counts.iter_mut().zip(counted_codes()) {
            *slot = self.folders.get(&code).map(Vec::len);
        }
        encode_counts(&counts)
    }
}

fn kind_of(code: u8) -> Option<FolderKind> {
    folder_at(code).map(|(kind, _)| kind)
}

/// The status 1.7.1.0 sends after a received `63`.
pub(super) fn stored_status(code: u8) -> Vec<u8> {
    machine_files::status(CMD_SOUND_FILE, code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempest_proto::flash_file::beat_file;
    use tempest_proto::machine_files::{
        count_request, decode_counts, decode_list, delete_request, file_request, list_request,
        FolderCount,
    };

    fn beat_data(name: &str) -> Vec<u8> {
        let sounds: [Sound; PADS] = std::array::from_fn(|_| Sound::with_defaults());
        beat::synthetic_beat_data(name, &[], 0, &sounds)
    }

    #[test]
    fn test_store_file_when_a_62_names_a_beat_folder_returns_it_listed_and_sent_back_as_stored() {
        let mut folders = FakeFolders::default();
        let first = beat_file("Beats 4", "Groove", &beat_data("Groove")).unwrap();
        let second = beat_file("Beats 4", "Groove", &beat_data("Second")).unwrap();

        assert!(folders.store_file(&first));
        assert!(folders.store_file(&second));

        let list = folders.answer(&list_request(0x14, 0).unwrap()).unwrap();
        assert_eq!(decode_list(&list).unwrap().names, vec![b"Groove".to_vec()]);
        let sent = folders.answer(&file_request(0x14, b"Groove").unwrap());
        assert_eq!(sent, Some(second), "the same name is replaced");
    }

    #[test]
    fn test_store_file_when_a_62_names_a_project_path_returns_it_kept_nowhere() {
        let mut folders = FakeFolders::default();
        let wrong =
            flash_file::file_message(CMD_BEAT_FILE, "/P/Projects 1/x", &beat_data("x")).unwrap();

        assert!(folders.store_file(&wrong));

        let counts = decode_counts(&folders.answer(&count_request()).unwrap()).unwrap();
        assert!(counts
            .iter()
            .all(|(code, count)| *count == FolderCount::Files(usize::from(*code == 0x1A))));
        // counter-proof: a sound is no file message
        assert!(!folders.store_file(&stored_status(0)));
    }

    #[test]
    fn test_answer_when_a_folder_code_is_out_of_the_tables_returns_status_01() {
        let folders = FakeFolders::default();
        let mut request = list_request(0x19, 0).unwrap();
        request[4] = 0x1B;

        assert_eq!(
            folders.answer(&request),
            Some(machine_files::status(CMD_LIST_REQUEST, BAD_FOLDER))
        );
        assert_eq!(
            folders.answer(&[0xF0, 0x01, 0x28, 0x4D, 0x01, 0xF7]),
            Some(machine_files::status(CMD_COUNT_REQUEST, BAD_FOLDER))
        );
    }

    fn names(folders: &FakeFolders, code: u8) -> Vec<Vec<u8>> {
        let list = folders.answer(&list_request(code, 0).unwrap()).unwrap();
        decode_list(&list).unwrap().names
    }

    fn deleted(folders: &mut FakeFolders, code: u8, name: &[u8], busy: bool) -> Vec<u8> {
        let mut request = file_request(code, name).unwrap();
        request[3] = CMD_DELETE_REQUEST;
        folders.delete(&request, busy)
    }

    #[test]
    fn test_delete_when_the_file_is_there_returns_00_and_only_that_file_is_gone() {
        let mut folders = FakeFolders::default();
        for name in ["Groove", "Funk", "Slow"] {
            folders.store_file(&beat_file("Beats 4", name, &beat_data(name)).unwrap());
        }

        let first = folders.delete(&delete_request(0x14, b"funk").unwrap(), false);
        let second = folders.delete(&delete_request(0x14, b"Funk").unwrap(), false);

        assert_eq!(
            first,
            machine_files::status(CMD_DELETE_REQUEST, STORED),
            "without case"
        );
        assert_eq!(
            second,
            machine_files::status(CMD_DELETE_REQUEST, BAD_HEADER_OR_OPEN),
            "already gone: 02"
        );
        assert_eq!(
            names(&folders, 0x14),
            vec![b"Groove".to_vec(), b"Slow".to_vec()]
        );
        assert_eq!(names(&folders, 0x1A), vec![b"Init Beat".to_vec()]);
    }

    #[test]
    fn test_delete_when_refused_returns_01_then_06_then_05_and_removes_nothing() {
        let mut folders = FakeFolders::default();
        folders.store_file(&beat_file("Beats 4", "Groove", &beat_data("Groove")).unwrap());
        let status = |code| machine_files::status(CMD_DELETE_REQUEST, code);

        // the root holds « Init Beat »: asked there, it stays
        assert_eq!(
            deleted(&mut folders, 0x1A, b"Init Beat", false),
            status(BAD_FOLDER)
        );
        assert_eq!(
            deleted(&mut folders, 0x10, b"a\\b", true),
            status(BAD_FOLDER)
        );
        assert_eq!(
            deleted(&mut folders, 0x14, b"a\\b", true),
            status(BAD_PATH_OR_NAME)
        );
        assert_eq!(
            deleted(&mut folders, 0x14, b"Groove", true),
            status(REFUSED_NOW)
        );
        assert_eq!(names(&folders, 0x14), vec![b"Groove".to_vec()]);
        assert_eq!(names(&folders, 0x1A), vec![b"Init Beat".to_vec()]);
        // counter-proof: the same request once the machine is at rest
        assert_eq!(
            deleted(&mut folders, 0x14, b"Groove", false),
            status(STORED)
        );
        assert!(names(&folders, 0x14).is_empty());
    }
}
