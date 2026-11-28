//! Files sent to a folder of the machine's flash, as its Save/Load « send over MIDI » emits them (public issue #10,
//! `Docs/analyses/study-beat-project-files.md`): `F0 01 28 62 L <packed: path NUL, 24-bit word count, the file> F7`.
//! `L` is one raw byte, the path length with its NUL; the stream is one standard 7-bit packing; the count is the file
//! size in 16-bit words, big-endian; the file is the data the beat or project dump carries, words high byte first.
//!
//! The stock receiver reads a fixed first block of 512 words inside its first 1,250 bytes, so the path holds at most
//! 64 characters and the file at least 512 words; it copies the path without a bound (study §4), which the limits here
//! keep far away from. It answers nothing.
//!
//! Tempester Main 1.7.1.0 (n°81) sends such a message back for request `4B` on a Beat or Project folder: `decode_file`
//! reads it (path and data), `decode_beat_file` and `decode_project_file` check that the data is a whole beat or a
//! whole project, the inverse of `beat_file` and `project_file`.

use std::fmt;

use crate::beat::{self, BeatError};
use crate::pack7::{pack_padded, unpack};
use crate::project::{self, Project, ProjectError};
use crate::DSI_PREFIX;

/// Command byte of a beat file.
pub const CMD_BEAT_FILE: u8 = 0x62;
/// Command byte of a project file.
pub const CMD_PROJECT_FILE: u8 = 0x61;
/// The project folders a library project may go to (`Factory` is the machine's own).
pub const PROJECT_FOLDERS: [&str; 9] = [
    "Projects 1",
    "Projects 2",
    "Projects 3",
    "Projects 4",
    "Projects 5",
    "Projects 6",
    "Projects 7",
    "Projects 8",
    "Projects 9",
];
/// Longest path the stock receiver takes whole in its first block.
pub const MAX_PATH: usize = 64;
/// The receiver's first block: a shorter file never ends.
pub const MIN_WORDS: usize = 512;
/// The beat folders a library beat may go to (`Factory` is the machine's own).
pub const BEAT_FOLDERS: [&str; 9] = [
    "Beats 1", "Beats 2", "Beats 3", "Beats 4", "Beats 5", "Beats 6", "Beats 7", "Beats 8",
    "Beats 9",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlashFileError {
    /// Not one of `BEAT_FOLDERS`.
    UnknownFolder(String),
    /// Empty, not printable ASCII, a `/`, or a path longer than `MAX_PATH`.
    BadName(String),
    /// The beat data does not read as a whole beat.
    Beat(BeatError),
    /// A pad without its sound: a beat file always holds 32.
    MissingSounds(usize),
    /// Fewer words than the receiver's first block.
    TooShort(usize),
    /// A project without all its 16 beats.
    IncompleteProject(usize),
    /// Not a whole `62` or `61` message: framing, path, word count or padding.
    NotAFile,
    /// A `61` whose data is not a whole project.
    Project(ProjectError),
}

impl fmt::Display for FlashFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFolder(folder) => {
                write!(f, "\"{folder}\" is not one of the machine's beat folders")
            }
            Self::BadName(name) => write!(f, "\"{name}\" cannot be a file name on the machine"),
            Self::Beat(error) => write!(f, "not a whole beat: {error}"),
            Self::MissingSounds(count) => {
                write!(f, "{count} pad(s) carry no sound: a beat file holds all 32")
            }
            Self::TooShort(words) => {
                write!(f, "{words} words: shorter than the machine's first block")
            }
            Self::IncompleteProject(beats) => {
                write!(f, "{beats} of the 16 beats: a project file holds all 16")
            }
            Self::NotAFile => write!(f, "not a whole beat or project file message"),
            Self::Project(error) => write!(f, "not a whole project: {error}"),
        }
    }
}

impl std::error::Error for FlashFileError {}

/// The `62` message that stores beat `data` (the unpacked body of a `5F`) as `/B/<folder>/<name>`.
pub fn beat_file(folder: &str, name: &str, data: &[u8]) -> Result<Vec<u8>, FlashFileError> {
    if !BEAT_FOLDERS.contains(&folder) {
        return Err(FlashFileError::UnknownFolder(folder.to_string()));
    }
    check_name(&format!("/B/{folder}/{name}"), name)?;
    let dump = beat::read_unpacked(data).map_err(FlashFileError::Beat)?;
    let missing = dump.sounds.iter().filter(|s| s.is_none()).count();
    if missing > 0 {
        return Err(FlashFileError::MissingSounds(missing));
    }
    file_message(CMD_BEAT_FILE, &format!("/B/{folder}/{name}"), data)
}

/// The `61` message that stores a complete `project` (its header data, then its 16 beats' data) as
/// `/P/<folder>/<name>`. Every beat must carry its 32 sounds, as a project file does.
pub fn project_file(
    folder: &str,
    name: &str,
    project: &Project,
) -> Result<Vec<u8>, FlashFileError> {
    if !PROJECT_FOLDERS.contains(&folder) {
        return Err(FlashFileError::UnknownFolder(folder.to_string()));
    }
    let path = format!("/P/{folder}/{name}");
    check_name(&path, name)?;
    if !project.is_complete() {
        return Err(FlashFileError::IncompleteProject(project.beats.len()));
    }
    let mut data = project.header_data().to_vec();
    for beat in &project.beats {
        let missing = beat.dump.sounds.iter().filter(|s| s.is_none()).count();
        if missing > 0 {
            return Err(FlashFileError::MissingSounds(missing));
        }
        data.extend(beat.data());
    }
    file_message(CMD_PROJECT_FILE, &path, &data)
}

fn check_name(path: &str, name: &str) -> Result<(), FlashFileError> {
    let printable = name.bytes().all(|b| (0x20..0x7F).contains(&b));
    if name.trim().is_empty() || !printable || name.contains('/') || path.len() > MAX_PATH {
        return Err(FlashFileError::BadName(name.to_string()));
    }
    Ok(())
}

/// `F0 01 28 cmd L <packed: path NUL, 24-bit word count, data> F7` for any path, unchecked: what the machine sends
/// back (the fake machine's files, Factory and the root included, and the tests). The app stores files with
/// `beat_file` and `project_file`, which check the folder and the name.
pub fn file_message(command: u8, path: &str, data: &[u8]) -> Result<Vec<u8>, FlashFileError> {
    let words = data.len() / 2;
    if words < MIN_WORDS {
        return Err(FlashFileError::TooShort(words));
    }
    let mut stream = path.as_bytes().to_vec();
    stream.push(0);
    let length =
        u8::try_from(stream.len()).map_err(|_| FlashFileError::BadName(path.to_string()))?;
    stream.extend([(words >> 16) as u8, (words >> 8) as u8, words as u8]);
    stream.extend(&data[..words * 2]);
    let mut message = DSI_PREFIX.to_vec();
    message.extend([command, length]);
    message.extend(pack_padded(&stream));
    message.push(0xF7);
    Ok(message)
}

/// A `62` or `61` message as read: its command, the path it names and the file's data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMessage {
    pub command: u8,
    /// Bytes, not text: a name on the machine may hold any byte.
    pub path: Vec<u8>,
    pub data: Vec<u8>,
}

impl FileMessage {
    /// The file's name: the path after its last `/`.
    pub fn name(&self) -> &[u8] {
        let start = self
            .path
            .iter()
            .rposition(|b| *b == b'/')
            .map_or(0, |at| at + 1);
        &self.path[start..]
    }
}

/// Reads a `62` or `61` message: `L`, then one standard packing of the path and its NUL (`L` bytes), the word count
/// and the data, completed by zeros to a whole group. Anything else, a cut message above all, is `NotAFile`.
pub fn decode_file(message: &[u8]) -> Result<FileMessage, FlashFileError> {
    let framed = message.len() >= 6
        && message[..3] == DSI_PREFIX
        && [CMD_BEAT_FILE, CMD_PROJECT_FILE].contains(&message[3])
        && message[message.len() - 1] == 0xF7
        && message[4..message.len() - 1].iter().all(|b| *b < 0x80);
    if !framed {
        return Err(FlashFileError::NotAFile);
    }
    let length = usize::from(message[4]);
    let stream = unpack(&message[5..message.len() - 1]);
    let count = stream
        .get(length..length + 3)
        .filter(|_| length >= 2 && stream[length - 1] == 0)
        .ok_or(FlashFileError::NotAFile)?;
    let words = usize::from(count[0]) << 16 | usize::from(count[1]) << 8 | usize::from(count[2]);
    let end = length + 3 + 2 * words;
    let padding = stream.get(end..).ok_or(FlashFileError::NotAFile)?;
    let path = &stream[..length - 1];
    if path.contains(&0) || padding.len() >= 7 || padding.iter().any(|b| *b != 0) {
        return Err(FlashFileError::NotAFile);
    }
    Ok(FileMessage {
        command: message[3],
        path: path.to_vec(),
        data: stream[length + 3..end].to_vec(),
    })
}

/// A `62` whose data is one whole beat (`beat::read_unpacked`): the beat the library keeps as `beat::standard_dump`.
pub fn decode_beat_file(message: &[u8]) -> Result<FileMessage, FlashFileError> {
    let file = decode_file(message)?;
    if file.command != CMD_BEAT_FILE {
        return Err(FlashFileError::NotAFile);
    }
    beat::read_unpacked(&file.data).map_err(FlashFileError::Beat)?;
    Ok(file)
}

/// A `61` whose data is one whole project (`project::from_file_data`), with that project.
pub fn decode_project_file(message: &[u8]) -> Result<(FileMessage, Project), FlashFileError> {
    let file = decode_file(message)?;
    if file.command != CMD_PROJECT_FILE {
        return Err(FlashFileError::NotAFile);
    }
    let project = project::from_file_data(&file.data).map_err(FlashFileError::Project)?;
    Ok((file, project))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack7::unpack;
    use crate::sound::Sound;

    fn beat_data() -> Vec<u8> {
        let sounds = std::array::from_fn(|_| Sound::with_defaults());
        beat::synthetic_beat_data("Groove", &[(0, 1)], 100, &sounds)
    }

    #[test]
    fn test_beat_file_when_a_whole_beat_returns_path_word_count_and_body_in_one_packed_stream() {
        let data = beat_data();

        let message = beat_file("Beats 9", "Groove", &data).unwrap();

        assert_eq!(message[..5], [0xF0, 0x01, 0x28, 0x62, 18]);
        assert_eq!(message[4], b"/B/Beats 9/Groove".len() as u8 + 1);
        assert_eq!(*message.last().unwrap(), 0xF7);
        let stream = unpack(&message[5..message.len() - 1]);
        let path_end = 18;
        assert_eq!(&stream[..path_end], b"/B/Beats 9/Groove\0");
        let words =
            usize::from(stream[18]) << 16 | usize::from(stream[19]) << 8 | usize::from(stream[20]);
        assert_eq!(words * 2, data.len());
        assert_eq!(&stream[21..21 + data.len()], &data[..]);
    }

    #[test]
    fn test_beat_file_when_folder_or_name_is_wrong_returns_an_error() {
        let data = beat_data();

        assert!(matches!(
            beat_file("Factory", "x", &data),
            Err(FlashFileError::UnknownFolder(_))
        ));
        assert!(matches!(
            beat_file("Beats 10", "x", &data),
            Err(FlashFileError::UnknownFolder(_))
        ));
        for name in ["", "  ", "a/b", "caf\u{e9}", &"x".repeat(60)] {
            assert!(
                matches!(
                    beat_file("Beats 1", name, &data),
                    Err(FlashFileError::BadName(_))
                ),
                "{name:?}"
            );
        }
        // counter-proof: the longest name that fits
        let longest = "x".repeat(MAX_PATH - "/B/Beats 1/".len());
        assert!(beat_file("Beats 1", &longest, &data).is_ok());
    }

    #[test]
    fn test_beat_file_when_the_data_is_not_a_whole_beat_returns_an_error() {
        let data = beat_data();

        assert!(matches!(
            beat_file("Beats 1", "x", &data[..data.len() - 2]),
            Err(FlashFileError::Beat(_))
        ));
        assert!(matches!(
            beat_file("Beats 1", "x", &data[..100]),
            Err(FlashFileError::Beat(_))
        ));
    }

    fn project(beats: u8) -> Project {
        let mut assembler = crate::project::ProjectAssembler::new();
        assembler
            .accept(&crate::project::header_message(1))
            .unwrap();
        for n in 0..beats {
            assembler
                .accept(&crate::project::beat_message(n, &beat_data()))
                .unwrap();
        }
        assembler.finish().unwrap()
    }

    #[test]
    fn test_project_file_when_complete_returns_header_then_16_beats_in_one_packed_stream() {
        let whole = project(16);

        let message = project_file("Projects 9", "My Song", &whole).unwrap();

        assert_eq!(message[..5], [0xF0, 0x01, 0x28, 0x61, 22]);
        let stream = unpack(&message[5..message.len() - 1]);
        assert_eq!(&stream[..22], b"/P/Projects 9/My Song\0");
        let words =
            usize::from(stream[22]) << 16 | usize::from(stream[23]) << 8 | usize::from(stream[24]);
        let mut data = whole.header_data().to_vec();
        for beat in &whole.beats {
            data.extend(beat.data());
        }
        assert_eq!(words * 2, data.len());
        assert_eq!(&stream[25..25 + data.len()], &data[..]);
    }

    #[test]
    fn test_project_file_when_incomplete_or_wrong_folder_returns_an_error() {
        assert!(matches!(
            project_file("Projects 1", "x", &project(15)),
            Err(FlashFileError::IncompleteProject(15))
        ));
        assert!(matches!(
            project_file("Factory", "x", &project(16)),
            Err(FlashFileError::UnknownFolder(_))
        ));
        assert!(project_file("Projects 1", "x", &project(16)).is_ok());
    }

    #[test]
    fn test_decode_beat_file_when_built_by_beat_file_returns_its_path_and_data() {
        let data = beat_data();
        let message = beat_file("Beats 9", "TPTEST B", &data).unwrap();

        let file = decode_beat_file(&message).unwrap();

        assert_eq!(file.command, CMD_BEAT_FILE);
        assert_eq!(file.path, b"/B/Beats 9/TPTEST B");
        assert_eq!(file.name(), b"TPTEST B");
        assert_eq!(file.data, data);
        assert_eq!(
            file_message(file.command, "/B/Beats 9/TPTEST B", &file.data).unwrap(),
            message,
            "read back, it builds the same bytes"
        );
    }

    #[test]
    fn test_decode_project_file_when_built_by_project_file_returns_the_same_project() {
        let whole = project(16);
        let message = project_file("Projects 9", "TPTEST P", &whole).unwrap();

        let (file, read) = decode_project_file(&message).unwrap();

        assert_eq!(file.path, b"/P/Projects 9/TPTEST P");
        assert_eq!(read.beats, whole.beats);
        assert_eq!(read.header_data(), whole.header_data());
        assert_eq!(read.standard(), whole.standard());
        assert_eq!(
            project_file("Projects 9", "TPTEST P", &read).unwrap(),
            message,
            "the project read stores the same file again"
        );
    }

    #[test]
    fn test_decode_file_when_the_root_or_a_high_byte_name_returns_them_whole() {
        let data = beat_data();
        let mut message = file_message(CMD_BEAT_FILE, "/B/Init Beat", &data).unwrap();

        assert_eq!(decode_beat_file(&message).unwrap().name(), b"Init Beat");
        // A name byte of 0x80 or more: the packing carries it (head bit set), the path keeps it.
        let at = 5 + 1 + 3; // "/B/I" -> 'I' is stream byte 3, in the first group
        message[at] = b'I';
        message[5] |= 1 << 3;
        assert_eq!(decode_beat_file(&message).unwrap().path, b"/B/\xC9nit Beat");
    }

    #[test]
    fn test_decode_file_when_cut_or_damaged_returns_not_a_file() {
        let good = beat_file("Beats 1", "Groove", &beat_data()).unwrap();
        let mut cut = good[..good.len() - 9].to_vec();
        cut.push(0xF7);
        let mut long_path = good.clone();
        long_path[4] = 19; // the NUL of the path falls inside it
        let mut no_nul = good.clone();
        no_nul[4] = 17;
        let mut more_words = good.clone();
        let high_count = 5 + 8 * (18 / 7) + 1 + 18 % 7; // stream byte 18, the high byte of the word count
        more_words[high_count] = 1;
        let mut high = good.clone();
        high[10] = 0x80;
        let no_end = good[..good.len() - 1].to_vec();
        let mut sound = good.clone();
        sound[3] = 0x63;

        for bad in [cut, long_path, no_nul, more_words, high, no_end, sound] {
            assert_eq!(decode_file(&bad), Err(FlashFileError::NotAFile));
        }
        assert!(decode_file(&good).is_ok());
    }

    #[test]
    fn test_decode_beat_or_project_file_when_the_other_kind_or_bad_data_returns_an_error() {
        let beat = beat_file("Beats 1", "Groove", &beat_data()).unwrap();
        let whole = project_file("Projects 1", "Song", &project(16)).unwrap();
        let mut odd = beat_data();
        odd.extend([0, 0]);
        let trailing = file_message(CMD_BEAT_FILE, "/B/Beats 1/x", &odd).unwrap();

        assert_eq!(decode_project_file(&beat), Err(FlashFileError::NotAFile));
        assert_eq!(decode_beat_file(&whole), Err(FlashFileError::NotAFile));
        assert!(matches!(
            decode_beat_file(&trailing),
            Err(FlashFileError::Beat(_))
        ));
        let not_project = file_message(CMD_PROJECT_FILE, "/P/Projects 1/x", &odd).unwrap();
        assert!(matches!(
            decode_project_file(&not_project),
            Err(FlashFileError::Project(_))
        ));
    }

    #[test]
    fn test_folder_lists_when_compared_returns_the_writable_folders_of_the_code_table() {
        use crate::folder_codes::{ALL_BEAT_FOLDERS, ALL_PROJECT_FOLDERS};

        assert_eq!(&ALL_BEAT_FOLDERS[1..10], &BEAT_FOLDERS);
        assert_eq!(&ALL_PROJECT_FOLDERS[1..10], &PROJECT_FOLDERS);
    }
}
