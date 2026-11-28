//! Files of a machine folder fetched by name into the library (public issue #10), from Tempester Main 1.7.1.0:
//! request `4B` answers a Sound folder with the `63` of the file (n°79), a Beat folder with its `62` and a Project
//! folder with its `61` (n°81). Each goes through the same review as a saved item, source « machine »:
//!
//! - a sound as its `63`;
//! - a beat as the `5F` standard dump of the file's data (`beat::standard_dump`), what the Beats library keeps;
//! - a project as its `5E` and sixteen `5C n`, rebuilt from the file's data (`project::from_file_data`).
//!
//! A beat or project fetched from Beats 1-9 or Projects 1-9 is filed in the library folder of the same name (a
//! folder open on the left, `lib_fetch_into`, wins); a sound is shown in its Sound Type already.

use std::time::Duration;

use tempest_proto::beat;
use tempest_proto::flash_file::{
    decode_beat_file, decode_project_file, CMD_BEAT_FILE, CMD_PROJECT_FILE,
};
use tempest_proto::machine_files::file_request;
use tempest_proto::sound_message::CMD_SOUND_FILE;

use super::machine_folders::{folder_request, invalid};
use super::manager::done_event;
use super::Machine;
use crate::command::Kind;
use crate::error::AppError;
use crate::library::machine_folder::is_library_folder;
use crate::library::now_secs;
use crate::library::plan::Candidate;
use crate::storage::names::sanitize_stem;

/// A beat file is a few KB: a few seconds at cable rate, after the machine has read it.
const BEAT_WAIT: Duration = Duration::from_secs(30);
/// A project file is about 120 KB: about 40 s at cable rate, after the machine has read it whole.
const PROJECT_WAIT: Duration = Duration::from_secs(150);

impl Machine {
    /// Fetches the files `names` of folder `folder` of `kind` into the library (the review of a save follows).
    pub(super) fn machine_fetch(
        &mut self,
        kind: Kind,
        folder: &str,
        names: &[Vec<u8>],
    ) -> Result<(), AppError> {
        let code = folder_request(kind, folder)?;
        if kind == Kind::Projects {
            let line = format!("Reading from {folder}: about 40 s a project.");
            self.emit(done_event("Fetch", &[line]));
        }
        let mut candidates = Vec::new();
        let mut problems = Vec::new();
        for name in names {
            match self.fetch_one(kind, code, folder, name)? {
                Ok(candidate) => candidates.push(candidate),
                Err(problem) => problems.push(problem),
            }
        }
        if candidates.is_empty() {
            self.fetch_into = None;
            problems.insert(0, format!("Nothing fetched from {folder}."));
            self.emit(done_event("Fetch", &problems));
            return Ok(());
        }
        let (one, source) = what(kind);
        let title = format!("Fetch {} {one}(s) from {folder}", candidates.len());
        self.submit(candidates, &title, source, false)?;
        if !problems.is_empty() {
            problems.insert(0, format!("{} not fetched from {folder}.", problems.len()));
            self.emit(done_event("Fetch", &problems));
        }
        Ok(())
    }

    /// One file: its library candidate, or the line saying why the machine did not send it.
    fn fetch_one(
        &mut self,
        kind: Kind,
        code: u8,
        folder: &str,
        name: &[u8],
    ) -> Result<Result<Candidate, String>, AppError> {
        let text = String::from_utf8_lossy(name).to_string();
        let request = file_request(code, name).map_err(invalid)?;
        let (answer, wait) = match kind {
            Kind::Sounds => (CMD_SOUND_FILE, self.status_wait),
            Kind::Beats => (CMD_BEAT_FILE, BEAT_WAIT),
            Kind::Projects => (CMD_PROJECT_FILE, PROJECT_WAIT),
        };
        let file = match self.ask_machine(&request, answer, wait)? {
            Ok(file) => file,
            Err(status) => {
                return Ok(Err(format!(
                    "\"{text}\": not sent by the Tempest (code {:02X}).",
                    status.code
                )))
            }
        };
        let stem = sanitize_stem(&text).unwrap_or_else(|| what(kind).0.to_string());
        let bytes = match library_bytes(kind, &file) {
            Ok(bytes) => bytes,
            Err(error) => return Ok(Err(format!("\"{text}\": unreadable ({error})."))),
        };
        let mut candidate = Self::candidate(kind, &stem, &bytes, "machine", now_secs(), true)?;
        if kind != Kind::Sounds && is_library_folder(kind, folder) {
            candidate.machine_folder = Some(folder.to_string());
        }
        Ok(Ok(candidate))
    }
}

/// The word for one item of `kind`, and the source of its review.
fn what(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Sounds => ("sound", "sound"),
        Kind::Beats => ("beat", "beat"),
        Kind::Projects => ("project", "project file"),
    }
}

/// The file the library keeps for the machine's answer `file`.
fn library_bytes(kind: Kind, file: &[u8]) -> Result<Vec<u8>, AppError> {
    match kind {
        Kind::Sounds => Ok(file.to_vec()),
        Kind::Beats => {
            let read = decode_beat_file(file).map_err(invalid)?;
            Ok(beat::standard_dump(&read.data))
        }
        Kind::Projects => {
            let (_, project) = decode_project_file(file).map_err(invalid)?;
            Ok(project.standard())
        }
    }
}

#[cfg(test)]
mod tests;
