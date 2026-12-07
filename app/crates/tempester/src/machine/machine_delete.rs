//! Files of a machine folder deleted by name (public issue #12), from Tempester Main 1.7.2.0: request `48` removes
//! one file of a user folder and answers the status `4F 48 <code>` (n°85, `tempest_proto::machine_files`). A deleted
//! file cannot be brought back, so the worker is strict:
//!
//! - nothing is sent unless the machine's OS is known to have the request, the folder is a user folder (never
//!   Factory, never a root) and every name of the batch is one the request can carry;
//! - one file at a time, each answer awaited before the next request;
//! - the batch stops at the first answer that is neither « removed » nor « no such file », and at the first request
//!   left unanswered: nothing more is sent, not even a listing (the machine may still be busy);
//! - after a batch that was answered to its end or to a refusal, the folder is listed again and the counts asked
//!   again, so the page shows what the machine holds now.
//!
//! One `lib_done` event tells the outcome in words, its verdict first (`bad` when anything was not deleted); one
//! `machine_deleted` event tells the page whether the folder was listed again.

use std::time::Duration;

use tempest_midi::{request, MidiError};
use tempest_proto::machine_files::{
    decode_delete_status, delete_request, is_delete_folder, DeleteStatus,
};

use super::machine_folders::{folder_request, invalid};
use super::manager::done_event;
use super::Machine;
use crate::command::Kind;
use crate::error::AppError;
use crate::event::Event;
use crate::library::model::kind_name;
use crate::storage::installed::has_feature;

/// A removal erases a 64 KB flash block and rewrites the volume's descriptor before the machine answers; how long
/// the real chip takes was not measured (tenths of a second to seconds for such chips). The answer is waited for
/// this many times the wait of a listing.
const DELETE_WAITS: u32 = 4;
const NEEDS_1720: &str = "Deleting a file of the Tempest needs Tempester OS 1.7.2.0 or later";
const REFUSED_NOW: &str =
    "The Tempest refused: stop the sequencer and leave the Save / Load screen (on « Receiving », press a key on the Tempest), then delete again.";

/// How one file of the batch ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Answered(DeleteStatus),
    /// No answer within the wait: the file may or may not be deleted.
    Silent,
}

impl Outcome {
    /// Whether the next file may be asked for: the machine did what was wanted, or had nothing to do.
    fn goes_on(self) -> bool {
        matches!(
            self,
            Self::Answered(DeleteStatus::Removed | DeleteStatus::NotFound)
        )
    }
}

impl Machine {
    /// Deletes the files `names` of folder `folder` of `kind` on the machine, one at a time.
    pub(super) fn machine_delete(
        &mut self,
        kind: Kind,
        folder: &str,
        names: &[Vec<u8>],
    ) -> Result<(), AppError> {
        self.require_file_delete()?;
        let code = folder_request(kind, folder)?;
        if !is_delete_folder(code) {
            return Err(AppError::Invalid(format!(
                "nothing can be deleted from \"{folder}\": the Tempest keeps its Factory folders and top levels"
            )));
        }
        // Every request is built before the first one goes out: a batch with a bad name sends nothing.
        let requests = names
            .iter()
            .map(|name| delete_request(code, name).map_err(invalid))
            .collect::<Result<Vec<_>, _>>()?;
        let wait = self.status_wait * DELETE_WAITS;
        let mut outcomes = Vec::new();
        for request_bytes in &requests {
            let outcome = self.delete_one(request_bytes, wait)?;
            outcomes.push(outcome);
            if !outcome.goes_on() {
                break;
            }
        }
        let answered = outcomes.last() != Some(&Outcome::Silent);
        let lines = report(folder, names, &outcomes, wait);
        let whole = outcomes.len() == names.len() && outcomes.iter().all(|o| o.goes_on());
        self.emit(done_event("Delete", &lines).with("bad", !whole));
        self.emit(
            Event::new("machine_deleted")
                .with("kind", kind_name(kind))
                .with("folder_name", folder)
                .with("listed", answered),
        );
        if answered {
            self.machine_list(kind, folder)?;
            self.machine_counts()?;
        }
        Ok(())
    }

    /// The rule of every feature gate (`storage::installed::has_feature`), without its exception for the fake
    /// machine: a file is never deleted on an OS the app cannot name.
    fn require_file_delete(&self) -> Result<(), AppError> {
        let announced = self.announced_text();
        let record = self.storage.installed_os();
        if has_feature(
            announced.as_deref(),
            record.as_ref(),
            "file_delete",
            false,
            self.dsi_identity,
        ) {
            Ok(())
        } else {
            Err(AppError::Precondition(NEEDS_1720))
        }
    }

    /// One request and its answer; `Silent` when none came within `wait`.
    fn delete_one(&mut self, request_bytes: &[u8], wait: Duration) -> Result<Outcome, AppError> {
        let session = self.idle_session()?;
        let answer = request(
            session.transport.as_ref(),
            &session.listener,
            request_bytes,
            wait,
            &|message| decode_delete_status(message).is_some(),
        );
        match answer {
            Ok(message) => {
                Ok(decode_delete_status(&message).map_or(Outcome::Silent, Outcome::Answered))
            }
            Err(MidiError::Timeout) => Ok(Outcome::Silent),
            Err(error) => Err(self.failed(error.into())),
        }
    }
}

fn shown(name: &[u8]) -> String {
    String::from_utf8_lossy(name).to_string()
}

fn files(count: usize) -> String {
    if count == 1 {
        "1 file".to_string()
    } else {
        format!("{count} files")
    }
}

/// Why the batch stopped at file `name`, as the first line of the report; `None` when that file did not stop it.
fn stop_line(outcome: Outcome, name: &str, folder: &str, wait: Duration) -> Option<String> {
    Some(match outcome {
        Outcome::Answered(DeleteStatus::Removed | DeleteStatus::NotFound) => return None,
        Outcome::Answered(DeleteStatus::RefusedNow) => REFUSED_NOW.to_string(),
        Outcome::Answered(DeleteStatus::FileSystem) => format!(
            "The Tempest could not delete \"{name}\": its file system reported an error (code 04)."
        ),
        Outcome::Answered(DeleteStatus::FolderNotAllowed) => {
            format!("The Tempest does not delete from {folder} (code 01).")
        }
        Outcome::Answered(DeleteStatus::BadName) => {
            format!("The Tempest refused the name \"{name}\" (code 06).")
        }
        Outcome::Answered(DeleteStatus::Other(code)) => {
            format!("The Tempest answered a code this app does not know for \"{name}\" (code {code:02X}).")
        }
        Outcome::Silent => format!(
            "No answer from the Tempest within {} s for \"{name}\": it may or may not be deleted. Open {folder} again to see.",
            wait.as_secs().max(1)
        ),
    })
}

/// What one file's line says.
fn file_line(outcome: Outcome, name: &str) -> String {
    match outcome {
        Outcome::Answered(DeleteStatus::Removed) => format!("\"{name}\": deleted."),
        Outcome::Answered(DeleteStatus::NotFound) => {
            format!("\"{name}\": already gone (no such file on the Tempest).")
        }
        Outcome::Answered(_) => format!("\"{name}\": not deleted."),
        Outcome::Silent => format!("\"{name}\": no answer."),
    }
}

/// The lines of the `lib_done` event: the verdict first (the toast and the journal show the first line), then
/// what was not tried, then one line per file asked for.
fn report(folder: &str, names: &[Vec<u8>], outcomes: &[Outcome], wait: Duration) -> Vec<String> {
    let count = |status| {
        outcomes
            .iter()
            .filter(|o| **o == Outcome::Answered(status))
            .count()
    };
    let removed = count(DeleteStatus::Removed);
    let gone = count(DeleteStatus::NotFound);
    let mut done = format!("{} deleted from {folder}.", files(removed));
    if gone > 0 {
        done.push_str(&format!(" {} already gone.", files(gone)));
    }
    let stop = outcomes
        .iter()
        .zip(names)
        .find_map(|(outcome, name)| stop_line(*outcome, &shown(name), folder, wait));
    let mut lines = Vec::new();
    match stop {
        Some(stop) => {
            lines.push(stop);
            lines.push(done);
            let left = names.len() - outcomes.len();
            if left > 0 {
                lines.push(format!("{} not tried: nothing more was sent.", files(left)));
            }
        }
        None => lines.push(done),
    }
    lines.extend(
        outcomes
            .iter()
            .zip(names)
            .map(|(outcome, name)| file_line(*outcome, &shown(name))),
    );
    lines
}

#[cfg(test)]
mod tests;
