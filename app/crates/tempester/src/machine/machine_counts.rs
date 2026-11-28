//! The file count of every folder of the machine in one request (`4D 00`, Tempester Main 1.7.1.0, n°82), for the
//! folder column of the Library page without listing each folder. One `machine_counts` event: per kind, each folder's
//! count by name (`null` for a folder the machine could not open; `MANY` stands for that many or more). An older OS
//! says nothing: the event then has `available` false and the reason, and no error is raised (the page asks on its
//! own whenever it shows the Tempest pane).

use tempest_midi::MidiError;
use tempest_proto::folder_codes::{folder_at, FolderKind};
use tempest_proto::machine_files::{count_request, decode_counts, FolderCount, CMD_COUNTS, MANY};

use super::machine_folders::{invalid, library_kind, refused, NEEDS_OS};
use super::Machine;
use crate::error::AppError;
use crate::event::Event;
use crate::json::Json;
use crate::library::model::kind_name;

impl Machine {
    /// Asks the counts of every folder: event `machine_counts`.
    pub(super) fn machine_counts(&mut self) -> Result<(), AppError> {
        let wait = self.status_wait;
        let answer = match self.ask_or_status(&count_request(), CMD_COUNTS, wait) {
            Err(AppError::Midi(MidiError::Timeout)) => {
                self.emit(
                    Event::new("machine_counts")
                        .with("available", false)
                        .with("why", NEEDS_OS),
                );
                return Ok(());
            }
            other => other?,
        };
        let message = answer.map_err(|status| refused("count its files", status))?;
        let counts = decode_counts(&message).map_err(invalid)?;
        self.emit(counts_event(&counts));
        Ok(())
    }
}

fn counts_event(counts: &[(u8, FolderCount)]) -> Event {
    let mut event = Event::new("machine_counts").with("available", true);
    for kind in [FolderKind::Sound, FolderKind::Beat, FolderKind::Project] {
        let folders: Vec<(&'static str, Json)> = counts
            .iter()
            .filter_map(|(code, count)| {
                let (of, name) = folder_at(*code)?;
                (of == kind).then(|| (name, count_json(*count)))
            })
            .collect();
        event = event.with(kind_name(library_kind(kind)), Json::Obj(folders));
    }
    event.with("many", MANY)
}

fn count_json(count: FolderCount) -> Json {
    match count {
        FolderCount::Files(n) => n.into(),
        FolderCount::Many => MANY.into(),
        FolderCount::NotOpened => Json::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::command::LibCommand;
    use crate::machine::machine_folders::testing::{fill_kicks, lib, rig_on, send_to};
    use tempest_proto::flash_file::beat_file;
    use tempest_proto::sound::Sound;

    fn count_of(event: &Event, kind: &str, folder: &str) -> Option<Json> {
        let Some(Json::Obj(folders)) = event.field(kind) else {
            panic!("no {kind}: {event:?}");
        };
        folders
            .iter()
            .find(|(name, _)| *name == folder)
            .map(|(_, count)| count.clone())
    }

    #[test]
    fn test_counts_when_the_os_answers_returns_every_folder_by_kind_and_name() {
        let mut rig = rig_on("counts", [1, 7, 1, 0]);
        fill_kicks(&rig, 3);
        let sounds = std::array::from_fn(|_| Sound::with_defaults());
        let data = tempest_proto::beat::synthetic_beat_data("B", &[], 0, &sounds);
        send_to(&rig, &beat_file("Beats 9", "TPTEST B", &data).unwrap());

        lib(&mut rig, LibCommand::MachineCounts);

        let event = rig.expect("machine_counts");
        assert_eq!(event.field("available"), Some(&true.into()));
        assert_eq!(count_of(&event, "sounds", "Kicks"), Some(3usize.into()));
        assert_eq!(count_of(&event, "sounds", "User 4"), Some(0usize.into()));
        assert_eq!(count_of(&event, "beats", "Beats 9"), Some(1usize.into()));
        assert_eq!(count_of(&event, "beats", "Top level"), Some(1usize.into()));
        assert_eq!(count_of(&event, "projects", "Factory"), Some(0usize.into()));
        // counter-proof: a folder of another kind is not among them
        assert_eq!(count_of(&event, "beats", "Kicks"), None);
    }

    #[test]
    fn test_counts_when_the_os_is_older_than_1710_returns_unavailable_and_no_error() {
        let mut rig = rig_on("counts-old", [1, 7, 0, 0]);

        lib(&mut rig, LibCommand::MachineCounts);

        let events = rig.events();
        let counts = events
            .iter()
            .find(|e| e.name == "machine_counts")
            .expect("a machine_counts event");
        assert_eq!(counts.field("available"), Some(&false.into()));
        assert!(format!("{:?}", counts.field("why")).contains("1.7.1.0"));
        assert!(events.iter().all(|e| e.name != "error"));
    }

    #[test]
    fn test_count_json_when_unopened_or_many_returns_null_and_many() {
        assert_eq!(count_json(FolderCount::NotOpened), Json::Null);
        assert_eq!(count_json(FolderCount::Many), MANY.into());
        assert_eq!(count_json(FolderCount::Files(7)), 7usize.into());
    }
}
