//! What Tempester Main 1.7.1.0 says about the files it stores (public issue #10, `Docs/analyses/study-indexed-sysex.md`
//! §4.2-§4.5; n°76, n°78, n°79 in `refs/firmware-main.md`):
//!
//! - `F0 01 28 49 ff s1 s0 F7`: the names of Sound folder `ff` (0-13) from index `s1 << 7 | s0`;
//! - `F0 01 28 4A ff t1 t0 s1 s0 k <packed names> F7`: its answer, `t` files in the folder, `k` (at most 16) names from
//!   `s`, each ended by a NUL, the whole one standard 7-bit packing, so any byte of a name is safe;
//! - `F0 01 28 4B ff <28 name bytes, NUL-padded> F7`: the stock `63` of `/S/<folder>/<name>` (`sound_message`);
//! - `F0 01 28 4C nn F7`: the `5C nn` message of beat `nn`;
//! - `F0 01 28 4D 00 F7`: the file count of every folder; `F0 01 28 4E 24 <36 x (c >> 7, c & 7F)> F7`, its answer
//!   (n°82), in the order of `folder_codes::counted_codes`;
//! - `F0 01 28 4F <command> <code> F7`: the status of a request, and of a received `5C` or `63`;
//! - `F0 01 28 48 ff <28 name bytes, NUL-padded> F7` (Tempester Main 1.7.2.0, n°85, public issue #12): the file `name`
//!   of user folder `ff` is deleted; the answer is the status `4F 48 <code>` (`DeleteStatus`).
//!
//! The folder byte `ff` is a code of `folder_codes`: the 14 Sound folders, and from n°80-n°81 the Beat and Project
//! folders, whose `4B` is answered with the stock `62` or `61` file message (`flash_file::decode_file`).
//!
//! A request can only carry a name of 7-bit bytes, at most 27 of them: a name the machine lists with a byte of 0x80 or
//! more is shown, never requested. Older versions answer none of these.

use std::fmt;

use crate::folder_codes::{counted_codes, folder_at, COUNTED, FACTORY, TOP_LEVEL};
use crate::pack7::{pack_padded, unpack};
use crate::DSI_PREFIX;

pub const CMD_DELETE_REQUEST: u8 = 0x48;
pub const CMD_LIST_REQUEST: u8 = 0x49;
pub const CMD_LIST: u8 = 0x4A;
pub const CMD_FILE_REQUEST: u8 = 0x4B;
pub const CMD_BEAT_REQUEST: u8 = 0x4C;
pub const CMD_COUNT_REQUEST: u8 = 0x4D;
pub const CMD_COUNTS: u8 = 0x4E;
pub const CMD_STATUS: u8 = 0x4F;

/// The count `7F 7E`: that many files or more.
pub const MANY: usize = 0x3FFE;
/// The count `7F 7F`: a folder the machine could not open.
const NOT_OPENED: usize = 0x3FFF;
/// Names in one answer, at most.
pub const CHUNK: usize = 16;
/// The bytes a request gives to a name, its NUL padding included.
pub const NAME_FIELD: usize = 28;
/// Longest name a request can carry: one byte stays for the NUL.
pub const MAX_NAME: usize = NAME_FIELD - 1;
/// Longest name the machine's file system takes, so the longest `48` deletes (n°85 answers `06` above it).
pub const MAX_DELETE_NAME: usize = 24;
/// The start index is two 7-bit bytes.
pub const MAX_START: usize = 0x3FFF;
/// Beats of a project.
pub const BEATS: u8 = 16;

/// Status codes of `4F`. `02` means a bad beat header after a `5C` or `63`, an open failure after `4B`.
pub const STORED: u8 = 0x00;
pub const BAD_FOLDER: u8 = 0x01;
pub const BAD_HEADER_OR_OPEN: u8 = 0x02;
pub const FAILED: u8 = 0x04;
/// After `48` only: the sequencer is not stopped, or the machine is not on one of its main pages.
pub const REFUSED_NOW: u8 = 0x05;
pub const BAD_PATH_OR_NAME: u8 = 0x06;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilesError {
    /// Not a folder code of the machine (`folder_codes`).
    BadFolder(u8),
    /// A start index of 2^14 or more.
    BadStart(usize),
    /// A beat number above 15.
    BadBeat(u8),
    /// Empty, longer than 27, a byte of 0x80 or more, a NUL or a `/`; for a delete, also what `is_deletable` refuses.
    BadName,
    /// A Factory folder or a root: the machine deletes nothing there.
    FolderNotAllowed(u8),
    /// Not the message it should be.
    BadMessage,
}

impl fmt::Display for FilesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadFolder(folder) => {
                write!(f, "folder code {folder:02X} is not a folder of the machine")
            }
            Self::BadStart(start) => write!(f, "start index {start} is out of range"),
            Self::BadBeat(beat) => write!(f, "beat {beat} is not one of the 16 beats"),
            Self::BadName => write!(f, "not a name the machine can be asked for"),
            Self::FolderNotAllowed(folder) => {
                write!(f, "the machine deletes no file of folder code {folder:02X}")
            }
            Self::BadMessage => write!(f, "not a message of the machine's file listing"),
        }
    }
}

impl std::error::Error for FilesError {}

/// One chunk of a folder's listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderChunk {
    pub folder: u8,
    /// Files in the whole folder.
    pub total: usize,
    /// Index of the first name of this chunk.
    pub start: usize,
    /// The names as the machine holds them: bytes, not text.
    pub names: Vec<Vec<u8>>,
}

/// The count of one folder in the answer `4E`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderCount {
    Files(usize),
    /// `MANY` files or more.
    Many,
    /// The machine could not open the folder.
    NotOpened,
}

/// A status the machine answers: the command it is about and the outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    pub command: u8,
    pub code: u8,
}

/// True when a request can carry `name`: 1 to 27 bytes, all of 7 bits, no NUL, no `/`.
pub fn is_requestable(name: &[u8]) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME
        && name.iter().all(|b| (1..0x80).contains(b) && *b != b'/')
}

/// What the machine answers to a delete request (`4F 48 <code>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteStatus {
    /// `00`: the file is removed.
    Removed,
    /// `01`: not a user folder (a Factory folder, a root, a code out of the tables).
    FolderNotAllowed,
    /// `02`: no file of that name in the folder.
    NotFound,
    /// `04`: the machine's file system failed.
    FileSystem,
    /// `05`: the sequencer is not stopped, or the machine is not on one of its main pages.
    RefusedNow,
    /// `06`: a name the machine refuses.
    BadName,
    /// A code this app does not know.
    Other(u8),
}

impl DeleteStatus {
    pub fn from_code(code: u8) -> Self {
        match code {
            STORED => Self::Removed,
            BAD_FOLDER => Self::FolderNotAllowed,
            BAD_HEADER_OR_OPEN => Self::NotFound,
            FAILED => Self::FileSystem,
            REFUSED_NOW => Self::RefusedNow,
            BAD_PATH_OR_NAME => Self::BadName,
            other => Self::Other(other),
        }
    }
}

/// The bytes of 0x20 and above that the machine's file system refuses in a name.
const REFUSED_IN_A_NAME: &[u8] = b"?*|<>/\\:";

/// True when `48` can delete in folder `code`: a Sound folder, Beats 1-9 or Projects 1-9 (`00`-`0D`, `11`-`19`,
/// `21`-`29`); never a Factory folder nor a root, which the machine answers with `01`.
pub fn is_delete_folder(code: u8) -> bool {
    folder_at(code).is_some_and(|(_, name)| name != FACTORY && name != TOP_LEVEL)
}

/// True when `48` can delete a file called `name`: a name `4B` can ask for and that the machine does not answer
/// with `06`: at most 24 bytes, no control byte, none of `REFUSED_IN_A_NAME`, not only dots and spaces, no trailing
/// space (the machine's path parser strips it: the request would name another file).
pub fn is_deletable(name: &[u8]) -> bool {
    is_requestable(name)
        && name.len() <= MAX_DELETE_NAME
        && name
            .iter()
            .all(|b| *b >= 0x20 && !REFUSED_IN_A_NAME.contains(b))
        && name.iter().any(|b| *b != b'.' && *b != b' ')
        && name.last() != Some(&b' ')
}

fn check_folder(folder: u8) -> Result<(), FilesError> {
    if folder_at(folder).is_some() {
        Ok(())
    } else {
        Err(FilesError::BadFolder(folder))
    }
}

fn framed(command: u8, body: &[u8]) -> Vec<u8> {
    let mut out = DSI_PREFIX.to_vec();
    out.push(command);
    out.extend_from_slice(body);
    out.push(0xF7);
    out
}

/// `49`: the names of `folder` from index `start`.
pub fn list_request(folder: u8, start: usize) -> Result<Vec<u8>, FilesError> {
    check_folder(folder)?;
    if start > MAX_START {
        return Err(FilesError::BadStart(start));
    }
    Ok(framed(
        CMD_LIST_REQUEST,
        &[folder, (start >> 7) as u8, (start & 0x7F) as u8],
    ))
}

/// `4B`: the file `name` of `folder` (a Sound, Beat or Project folder code).
pub fn file_request(folder: u8, name: &[u8]) -> Result<Vec<u8>, FilesError> {
    check_folder(folder)?;
    if !is_requestable(name) {
        return Err(FilesError::BadName);
    }
    let mut body = vec![folder];
    body.extend_from_slice(name);
    body.resize(1 + NAME_FIELD, 0);
    Ok(framed(CMD_FILE_REQUEST, &body))
}

/// `48`: deletes the file `name` of user folder `folder`. The folder byte and the name field are those of `4B`.
pub fn delete_request(folder: u8, name: &[u8]) -> Result<Vec<u8>, FilesError> {
    check_folder(folder)?;
    if !is_delete_folder(folder) {
        return Err(FilesError::FolderNotAllowed(folder));
    }
    if !is_deletable(name) {
        return Err(FilesError::BadName);
    }
    let mut body = vec![folder];
    body.extend_from_slice(name);
    body.resize(1 + NAME_FIELD, 0);
    Ok(framed(CMD_DELETE_REQUEST, &body))
}

/// `48` as the machine reads it, its refusals in the machine's order: the folder first (`FolderNotAllowed`, its
/// `01`), then the name (`BadName`, its `06`). The fake machine's reading of the request.
pub fn decode_delete_request(message: &[u8]) -> Result<(u8, Vec<u8>), FilesError> {
    let body = body_of(message, CMD_DELETE_REQUEST)?;
    if body.len() != 1 + NAME_FIELD {
        return Err(FilesError::BadMessage);
    }
    if !is_delete_folder(body[0]) {
        return Err(FilesError::FolderNotAllowed(body[0]));
    }
    let field = &body[1..];
    let end = field
        .iter()
        .position(|b| *b == 0)
        .ok_or(FilesError::BadName)?;
    if !is_deletable(&field[..end]) {
        return Err(FilesError::BadName);
    }
    Ok((body[0], field[..end].to_vec()))
}

/// `4F 48 <code>`: the answer to a delete request; `None` for any other message.
pub fn decode_delete_status(message: &[u8]) -> Option<DeleteStatus> {
    decode_status(message)
        .filter(|status| status.command == CMD_DELETE_REQUEST)
        .map(|status| DeleteStatus::from_code(status.code))
}

/// `4C`: beat `beat` (0-15) as a `5C` message.
pub fn beat_request(beat: u8) -> Result<Vec<u8>, FilesError> {
    if beat >= BEATS {
        return Err(FilesError::BadBeat(beat));
    }
    Ok(framed(CMD_BEAT_REQUEST, &[beat]))
}

/// `4D 00`: the file count of every folder.
pub fn count_request() -> Vec<u8> {
    framed(CMD_COUNT_REQUEST, &[0])
}

/// `4E`: the count of each folder, with its code, in the order of `folder_codes::counted_codes`.
pub fn decode_counts(message: &[u8]) -> Result<Vec<(u8, FolderCount)>, FilesError> {
    let body = body_of(message, CMD_COUNTS)?;
    let [announced, pairs @ ..] = body else {
        return Err(FilesError::BadMessage);
    };
    if usize::from(*announced) != COUNTED || pairs.len() != 2 * COUNTED {
        return Err(FilesError::BadMessage);
    }
    let counts = pairs.as_chunks::<2>().0.iter().map(|[high, low]| {
        match usize::from(*high) << 7 | usize::from(*low) {
            NOT_OPENED => FolderCount::NotOpened,
            MANY => FolderCount::Many,
            n => FolderCount::Files(n),
        }
    });
    Ok(counted_codes().zip(counts).collect())
}

/// The `4E` the machine sends for `counts` (in the order of `counted_codes`; `None`: not opened), as n°82 writes
/// them: `MANY` or more as `7F 7E`. The fake machine's answer, and the test's reference.
pub fn encode_counts(counts: &[Option<usize>; COUNTED]) -> Vec<u8> {
    let mut body = vec![COUNTED as u8];
    for count in counts {
        let c = count.map_or(NOT_OPENED, |n| n.min(MANY));
        body.extend([(c >> 7) as u8, (c & 0x7F) as u8]);
    }
    framed(CMD_COUNTS, &body)
}

/// The body of a message with command `command`: what lies between the command byte and the `F7`.
fn body_of(message: &[u8], command: u8) -> Result<&[u8], FilesError> {
    let valid = message.len() >= 5
        && message[..3] == DSI_PREFIX
        && message[3] == command
        && message[message.len() - 1] == 0xF7
        && message[4..message.len() - 1].iter().all(|b| *b < 0x80);
    if valid {
        Ok(&message[4..message.len() - 1])
    } else {
        Err(FilesError::BadMessage)
    }
}

/// `4A`: one chunk of a folder's listing.
pub fn decode_list(message: &[u8]) -> Result<FolderChunk, FilesError> {
    let body = body_of(message, CMD_LIST)?;
    let [folder, t1, t0, s1, s0, count, packed @ ..] = body else {
        return Err(FilesError::BadMessage);
    };
    check_folder(*folder).map_err(|_| FilesError::BadMessage)?;
    if usize::from(*count) > CHUNK {
        return Err(FilesError::BadMessage);
    }
    let data = unpack(packed);
    let mut parts = data.split(|b| *b == 0);
    let names: Vec<Vec<u8>> = parts
        .by_ref()
        .take(usize::from(*count))
        .map(<[u8]>::to_vec)
        .collect();
    // A name the data does not end with a NUL is cut: the last part of the split is what follows the last NUL. A file
    // name is never empty: an empty part is the padding of the last packed group, not a name the machine sent.
    let ended = data.iter().filter(|b| **b == 0).count() >= names.len();
    if names.len() != usize::from(*count) || !ended || names.iter().any(Vec::is_empty) {
        return Err(FilesError::BadMessage);
    }
    Ok(FolderChunk {
        folder: *folder,
        total: usize::from(*t1) << 7 | usize::from(*t0),
        start: usize::from(*s1) << 7 | usize::from(*s0),
        names,
    })
}

/// The `4A` the machine sends for `chunk` (the fake machine's answer, and the test's reference).
pub fn encode_list(chunk: &FolderChunk) -> Vec<u8> {
    let mut data = Vec::new();
    for name in &chunk.names {
        data.extend_from_slice(name);
        data.push(0);
    }
    let mut body = vec![
        chunk.folder,
        (chunk.total >> 7) as u8 & 0x7F,
        (chunk.total & 0x7F) as u8,
        (chunk.start >> 7) as u8 & 0x7F,
        (chunk.start & 0x7F) as u8,
        chunk.names.len() as u8,
    ];
    body.extend(pack_padded(&data));
    framed(CMD_LIST, &body)
}

/// `4B` as the machine reads it: the folder and the name (its first NUL ends it).
pub fn decode_file_request(message: &[u8]) -> Result<(u8, Vec<u8>), FilesError> {
    let body = body_of(message, CMD_FILE_REQUEST)?;
    if body.len() != 1 + NAME_FIELD {
        return Err(FilesError::BadMessage);
    }
    check_folder(body[0])?;
    let field = &body[1..];
    let end = field
        .iter()
        .position(|b| *b == 0)
        .ok_or(FilesError::BadName)?;
    if !is_requestable(&field[..end]) {
        return Err(FilesError::BadName);
    }
    Ok((body[0], field[..end].to_vec()))
}

/// `4F`: the status of a request or of a received file.
pub fn status(command: u8, code: u8) -> Vec<u8> {
    framed(CMD_STATUS, &[command, code])
}

/// `4F <command> <code>`; `None` for any other message.
pub fn decode_status(message: &[u8]) -> Option<Status> {
    match body_of(message, CMD_STATUS).ok()? {
        [command, code] => Some(Status {
            command: *command,
            code: *code,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seen on the author's machine (1.7.1.0-a): User 4 holding one file, "TPTEST A".
    const REAL_LIST: [u8; 27] = [
        0xF0, 0x01, 0x28, 0x4A, 0x0D, 0x00, 0x01, 0x00, 0x00, 0x01, 0x00, 0x54, 0x50, 0x54, 0x45,
        0x53, 0x54, 0x20, 0x00, 0x41, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF7,
    ];

    fn chunk(names: &[&[u8]]) -> FolderChunk {
        FolderChunk {
            folder: 2,
            total: 200,
            start: 130,
            names: names.iter().map(|n| n.to_vec()).collect(),
        }
    }

    #[test]
    fn test_list_request_when_folder_and_start_given_returns_the_49_message() {
        assert_eq!(
            list_request(13, 300).unwrap(),
            [0xF0, 0x01, 0x28, 0x49, 13, 2, 44, 0xF7]
        );
    }

    #[test]
    fn test_list_request_when_folder_or_start_out_of_range_returns_error() {
        assert_eq!(list_request(14, 0), Err(FilesError::BadFolder(14)));
        assert_eq!(list_request(0, 0x4000), Err(FilesError::BadStart(0x4000)));
        assert!(list_request(0, 0x3FFF).is_ok());
    }

    #[test]
    fn test_file_request_when_name_given_returns_28_nul_padded_bytes() {
        let message = file_request(10, b"Kick 1").unwrap();

        assert_eq!(&message[..5], &[0xF0, 0x01, 0x28, 0x4B, 10]);
        assert_eq!(message.len(), 5 + NAME_FIELD + 1);
        assert_eq!(&message[5..11], b"Kick 1");
        assert!(message[11..message.len() - 1].iter().all(|b| *b == 0));
        assert_eq!(decode_file_request(&message), Ok((10, b"Kick 1".to_vec())));
    }

    #[test]
    fn test_file_request_when_name_cannot_be_asked_returns_bad_name() {
        let longest = [b'x'; MAX_NAME];
        assert!(file_request(0, &longest).is_ok());
        for bad in [
            &b""[..],
            &[b'x'; MAX_NAME + 1][..],
            b"a/b",
            b"Caf\xE9",
            b"a\0b",
        ] {
            assert_eq!(file_request(0, bad), Err(FilesError::BadName), "{bad:?}");
        }
        assert_eq!(file_request(14, b"x"), Err(FilesError::BadFolder(14)));
    }

    #[test]
    fn test_decode_file_request_when_name_not_ended_returns_bad_name() {
        let mut message = file_request(0, b"x").unwrap();
        for byte in &mut message[6..5 + NAME_FIELD] {
            *byte = b'y';
        }

        assert_eq!(decode_file_request(&message), Err(FilesError::BadName));
    }

    #[test]
    fn test_beat_request_when_beat_given_returns_4c_and_refuses_16() {
        assert_eq!(
            beat_request(15).unwrap(),
            [0xF0, 0x01, 0x28, 0x4C, 15, 0xF7]
        );
        assert_eq!(beat_request(16), Err(FilesError::BadBeat(16)));
    }

    #[test]
    fn test_decode_list_when_real_answer_returns_tptest_a() {
        let decoded = decode_list(&REAL_LIST).unwrap();

        assert_eq!(decoded.folder, 13);
        assert_eq!((decoded.total, decoded.start), (1, 0));
        assert_eq!(decoded.names, vec![b"TPTEST A".to_vec()]);
    }

    #[test]
    fn test_encode_list_when_real_answer_rebuilt_returns_the_same_bytes() {
        let decoded = decode_list(&REAL_LIST).unwrap();

        assert_eq!(encode_list(&decoded), REAL_LIST);
    }

    #[test]
    fn test_decode_list_when_names_hold_high_bytes_returns_them_whole() {
        let sent = chunk(&[b"Caf\xE9 1", b"\xFF\xFE", b"plain"]);

        assert_eq!(decode_list(&encode_list(&sent)), Ok(sent));
    }

    #[test]
    fn test_decode_list_when_sixteen_long_names_returns_all_in_order() {
        let long: Vec<Vec<u8>> = (0..16)
            .map(|n| format!("{n:02} twenty-seven chars name").into_bytes())
            .collect();
        let sent = FolderChunk {
            folder: 0,
            total: 16,
            start: 0,
            names: long,
        };

        assert_eq!(decode_list(&encode_list(&sent)), Ok(sent));
    }

    #[test]
    fn test_decode_list_when_empty_chunk_returns_no_names() {
        let sent = FolderChunk {
            folder: 5,
            total: 0,
            start: 0,
            names: vec![],
        };

        assert_eq!(decode_list(&encode_list(&sent)), Ok(sent));
    }

    #[test]
    fn test_decode_list_when_message_is_not_a_listing_returns_bad_message() {
        let mut short_of_names = REAL_LIST.to_vec();
        short_of_names[9] = 3; // announces 3 names, holds 1
        let mut folder_14 = REAL_LIST.to_vec();
        folder_14[4] = 14;
        let mut seventeen = REAL_LIST.to_vec();
        seventeen[9] = 17;
        let mut high = REAL_LIST.to_vec();
        high[12] = 0x80;
        let no_end: Vec<u8> = REAL_LIST[..REAL_LIST.len() - 1].to_vec();

        for bad in [
            short_of_names,
            folder_14,
            seventeen,
            high,
            no_end,
            status(0x49, 1),
            vec![],
        ] {
            assert_eq!(decode_list(&bad), Err(FilesError::BadMessage), "{bad:02X?}");
        }
    }

    #[test]
    fn test_decode_status_when_4f_returns_command_and_code() {
        assert_eq!(
            decode_status(&[0xF0, 0x01, 0x28, 0x4F, 0x63, 0x06, 0xF7]),
            Some(Status {
                command: 0x63,
                code: BAD_PATH_OR_NAME
            })
        );
        assert_eq!(
            decode_status(&status(0x49, BAD_FOLDER)).map(|s| s.code),
            Some(1)
        );
    }

    #[test]
    fn test_decode_status_when_other_message_returns_none() {
        assert_eq!(decode_status(&REAL_LIST), None);
        assert_eq!(decode_status(&[0xF0, 0x01, 0x28, 0x4F, 0x63, 0xF7]), None);
        assert_eq!(
            decode_status(&[0xF0, 0x01, 0x28, 0x4F, 0x63, 0x00, 0x00, 0xF7]),
            None
        );
    }

    #[test]
    fn test_requests_when_beat_and_project_codes_given_returns_them_and_refuses_the_gaps() {
        assert_eq!(
            list_request(0x29, 0).unwrap(),
            [0xF0, 0x01, 0x28, 0x49, 0x29, 0, 0, 0xF7]
        );
        assert!(list_request(0x1A, 0).is_ok());
        let message = file_request(0x19, b"TPTEST B").unwrap();
        assert_eq!(
            decode_file_request(&message),
            Ok((0x19, b"TPTEST B".to_vec()))
        );
        // counter-proof: the codes between the tables are refused, as the firmware's `4F 49 01`
        for code in [0x0E, 0x0F, 0x1B, 0x2B] {
            assert_eq!(list_request(code, 0), Err(FilesError::BadFolder(code)));
            assert_eq!(file_request(code, b"x"), Err(FilesError::BadFolder(code)));
        }
    }

    #[test]
    fn test_delete_request_when_folder_and_name_given_returns_the_48_message_with_the_4b_fields() {
        let message = delete_request(0x0D, b"TPTEST A").unwrap();

        assert_eq!(&message[..5], &[0xF0, 0x01, 0x28, 0x48, 0x0D]);
        assert_eq!(message.len(), 5 + NAME_FIELD + 1);
        assert_eq!(&message[5..13], b"TPTEST A");
        assert!(message[13..message.len() - 1].iter().all(|b| *b == 0));
        assert_eq!(message[message.len() - 1], 0xF7);
        // the folder byte and the name field are those of `4B`: only the command byte differs
        let asked = file_request(0x0D, b"TPTEST A").unwrap();
        assert_eq!(message[4..], asked[4..]);
        assert_eq!(
            decode_delete_request(&message),
            Ok((0x0D, b"TPTEST A".to_vec()))
        );
        assert!(delete_request(0x19, b"B").is_ok() && delete_request(0x21, b"P").is_ok());
    }

    #[test]
    fn test_delete_request_when_factory_root_or_unknown_folder_returns_error() {
        for code in [0x10, 0x1A, 0x20, 0x2A] {
            assert_eq!(
                delete_request(code, b"x"),
                Err(FilesError::FolderNotAllowed(code)),
                "{code:02X}"
            );
            assert!(!is_delete_folder(code));
        }
        for code in [0x0E, 0x1B, 0x2B, 0x7F] {
            assert_eq!(delete_request(code, b"x"), Err(FilesError::BadFolder(code)));
            assert!(!is_delete_folder(code));
        }
        // counter-proof: every user folder is allowed
        let allowed = counted_codes().filter(|c| is_delete_folder(*c)).count();
        assert_eq!(allowed, 14 + 9 + 9);
    }

    #[test]
    fn test_delete_request_when_the_machine_would_refuse_the_name_returns_bad_name() {
        let longest = [b'x'; MAX_DELETE_NAME];
        assert!(delete_request(0, &longest).is_ok());
        assert!(delete_request(0, b"Kick 1.b").is_ok());
        for bad in [
            &b""[..],
            &[b'x'; MAX_DELETE_NAME + 1][..],
            b"a/b",
            b"a\\b",
            b"a:b",
            b"what?",
            b"a*",
            b"a|b",
            b"<a>",
            b"tab\tbed",
            b"Caf\xE9",
            b"a\0b",
            b". .",
            b"..",
            b"Kick ",
        ] {
            assert_eq!(delete_request(0, bad), Err(FilesError::BadName), "{bad:?}");
        }
        // counter-proof: `4B` can ask for names a delete cannot carry, never the other way round
        assert!(is_requestable(b"Kick ") && is_requestable(&[b'x'; MAX_NAME]));
        assert!(!is_deletable(b"a/b") && !is_requestable(b"a/b"));
    }

    #[test]
    fn test_decode_delete_request_when_refused_returns_the_folder_before_the_name() {
        let mut both = file_request(0x10, b"a\\b").unwrap();
        both[3] = CMD_DELETE_REQUEST;
        let mut name = file_request(0x0D, b"a\\b").unwrap();
        name[3] = CMD_DELETE_REQUEST;
        let mut unended = delete_request(0x0D, b"x").unwrap();
        for byte in &mut unended[6..5 + NAME_FIELD] {
            *byte = b'y';
        }

        assert_eq!(
            decode_delete_request(&both),
            Err(FilesError::FolderNotAllowed(0x10))
        );
        assert_eq!(decode_delete_request(&name), Err(FilesError::BadName));
        assert_eq!(decode_delete_request(&unended), Err(FilesError::BadName));
        assert_eq!(
            decode_delete_request(&file_request(0x0D, b"x").unwrap()),
            Err(FilesError::BadMessage),
            "a 4B is no delete"
        );
    }

    #[test]
    fn test_decode_delete_status_when_each_code_returns_its_meaning() {
        for (code, meaning) in [
            (0x00, DeleteStatus::Removed),
            (0x01, DeleteStatus::FolderNotAllowed),
            (0x02, DeleteStatus::NotFound),
            (0x04, DeleteStatus::FileSystem),
            (0x05, DeleteStatus::RefusedNow),
            (0x06, DeleteStatus::BadName),
            (0x03, DeleteStatus::Other(0x03)),
        ] {
            assert_eq!(
                decode_delete_status(&[0xF0, 0x01, 0x28, 0x4F, 0x48, code, 0xF7]),
                Some(meaning)
            );
        }
        // counter-proof: the status of another command, and a message that is no status
        assert_eq!(decode_delete_status(&status(CMD_FILE_REQUEST, 0)), None);
        assert_eq!(decode_delete_status(&REAL_LIST), None);
    }

    /// The counts seen on the author's machine (1.7.1.0-a, 28/11/2026), the others left at zero.
    fn seen_counts() -> [Option<usize>; COUNTED] {
        let mut counts = [Some(0); COUNTED];
        counts[0] = Some(116); // Kicks
        counts[1] = Some(110); // Snares
        counts[23] = Some(1); // Beats 9
        counts[34] = Some(2); // Projects 9
        counts
    }

    #[test]
    fn test_count_request_when_built_returns_4d_00() {
        assert_eq!(count_request(), [0xF0, 0x01, 0x28, 0x4D, 0x00, 0xF7]);
    }

    #[test]
    fn test_decode_counts_when_the_machine_answers_returns_each_count_with_its_code() {
        let message = encode_counts(&seen_counts());

        let counts = decode_counts(&message).unwrap();

        assert_eq!(message.len(), 78);
        assert_eq!(&message[..5], &[0xF0, 0x01, 0x28, 0x4E, 0x24]);
        assert_eq!(&message[5..7], &[0x00, 0x74], "116 = 0 << 7 | 0x74");
        assert_eq!(counts.len(), COUNTED);
        assert_eq!(counts[0], (0x00, FolderCount::Files(116)));
        assert_eq!(counts[1], (0x01, FolderCount::Files(110)));
        assert_eq!(counts[23], (0x19, FolderCount::Files(1)));
        assert_eq!(counts[34], (0x29, FolderCount::Files(2)));
        assert_eq!(counts[35], (0x2A, FolderCount::Files(0)));
    }

    #[test]
    fn test_decode_counts_when_unopened_or_huge_returns_not_opened_and_many() {
        let mut counts = seen_counts();
        counts[3] = None;
        counts[4] = Some(MANY);
        counts[5] = Some(MANY + 9);
        counts[6] = Some(MANY - 1);

        let decoded = decode_counts(&encode_counts(&counts)).unwrap();

        assert_eq!(decoded[3].1, FolderCount::NotOpened);
        assert_eq!(decoded[4].1, FolderCount::Many);
        assert_eq!(decoded[5].1, FolderCount::Many);
        assert_eq!(
            decoded[6].1,
            FolderCount::Files(MANY - 1),
            "counter-proof: one below is a count"
        );
    }

    #[test]
    fn test_decode_counts_when_not_36_counts_returns_bad_message() {
        let good = encode_counts(&seen_counts());
        let mut announced = good.clone();
        announced[4] = 0x23;
        let mut short = good.clone();
        short.remove(6);
        let mut longer = good.clone();
        longer.splice(6..6, [0, 0]);
        let mut high = good.clone();
        high[6] = 0x80;

        for bad in [announced, short, longer, high, status(0x4D, BAD_FOLDER)] {
            assert_eq!(
                decode_counts(&bad),
                Err(FilesError::BadMessage),
                "{bad:02X?}"
            );
        }
        assert!(decode_counts(&good).is_ok());
    }
}
