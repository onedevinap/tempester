//! The machine's folders seen from the library (public issue #10), from Tempester Main 1.7.1.0: a folder is listed
//! with `49` in chunks of 16 names, the 14 Sound folders (n°78) and the Beat and Project folders (n°80: Factory, 1-9
//! and the top level). `folder_request` is the one place that maps a folder of the page to its code
//! (`tempest_proto::folder_codes`); fetching is `machine_fetch`, the counts `machine_counts`. An older OS stays
//! silent: the messages say what it needs.

use std::time::Duration;

use tempest_midi::MidiError;
use tempest_proto::folder_codes::{folder_at, folder_code, FolderKind};
use tempest_proto::machine_files::{
    decode_list, is_deletable, is_requestable, list_request, Status, CMD_LIST,
};

use super::Machine;
use crate::command::Kind;
use crate::error::AppError;
use crate::event::Event;
use crate::json::{obj, Json};
use crate::library::model::kind_name;

/// 256 names at most per folder on the machines seen; 64 chunks is far above.
const MAX_CHUNKS: usize = 64;
pub(super) const NEEDS_OS: &str =
    "the Tempest did not answer: to read its folders, update its OS (Tempester 1.7.1.0)";

/// The kind of folder that holds items of `kind`.
pub(super) fn folder_kind(kind: Kind) -> FolderKind {
    match kind {
        Kind::Sounds => FolderKind::Sound,
        Kind::Beats => FolderKind::Beat,
        Kind::Projects => FolderKind::Project,
    }
}

/// The library kind of a folder kind.
pub(super) fn library_kind(kind: FolderKind) -> Kind {
    match kind {
        FolderKind::Sound => Kind::Sounds,
        FolderKind::Beat => Kind::Beats,
        FolderKind::Project => Kind::Projects,
    }
}

/// The code of folder `folder` of `kind`: the only place that knows which folders the machine can be asked for.
pub fn folder_request(kind: Kind, folder: &str) -> Result<u8, AppError> {
    folder_code(folder_kind(kind), folder).ok_or_else(|| {
        AppError::Invalid(format!(
            "\"{folder}\" is not a folder of the Tempest's {}",
            kind_name(kind)
        ))
    })
}

impl Machine {
    /// Lists folder `folder` of `kind` as the machine holds it: event `machine_folder`.
    pub(super) fn machine_list(&mut self, kind: Kind, folder: &str) -> Result<(), AppError> {
        let code = folder_request(kind, folder)?;
        let mut names: Vec<Vec<u8>> = Vec::new();
        let mut total = 0;
        for _ in 0..MAX_CHUNKS {
            let request = list_request(code, names.len()).map_err(invalid)?;
            let wait = self.status_wait;
            let chunk = match self.ask_machine(&request, CMD_LIST, wait)? {
                Ok(message) => decode_list(&message).map_err(invalid)?,
                Err(status) => return Err(refused("list the folder", status)),
            };
            total = chunk.total;
            let got = chunk.names.len();
            names.extend(chunk.names);
            if got == 0 || names.len() >= total {
                break;
            }
        }
        self.emit(folder_event(code, total, &names));
        Ok(())
    }

    /// `ask_or_status` waiting up to `wait`, a silent machine told as the OS it needs.
    pub(super) fn ask_machine(
        &mut self,
        request: &[u8],
        answer: u8,
        wait: Duration,
    ) -> Result<Result<Vec<u8>, Status>, AppError> {
        match self.ask_or_status(request, answer, wait) {
            Err(AppError::Midi(MidiError::Timeout)) => Err(AppError::Precondition(NEEDS_OS)),
            other => other,
        }
    }
}

pub(super) fn invalid(error: impl std::fmt::Display) -> AppError {
    AppError::Invalid(error.to_string())
}

pub(super) fn refused(what: &str, status: Status) -> AppError {
    AppError::Invalid(format!(
        "the Tempest could not {what}: the folder may not exist on it (code {:02X})",
        status.code
    ))
}

fn folder_event(code: u8, total: usize, names: &[Vec<u8>]) -> Event {
    let listed: Vec<Json> = names
        .iter()
        .map(|name| {
            obj([
                ("name", String::from_utf8_lossy(name).to_string().into()),
                (
                    "hex",
                    name.iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
                        .into(),
                ),
                ("requestable", is_requestable(name).into()),
                ("deletable", is_deletable(name).into()),
            ])
        })
        .collect();
    let (kind, folder) = folder_at(code).unwrap_or((FolderKind::Sound, ""));
    Event::new("machine_folder")
        .with("kind", kind_name(library_kind(kind)))
        .with("folder", code)
        .with("folder_name", folder)
        .with("available", true)
        .with("total", total)
        .with("names", listed)
}

#[cfg(test)]
pub(super) mod testing {
    //! What the tests of the folder commands share: a rig on a fake machine of a given OS, files stored on it as any
    //! sender would, and the names of a listing.

    use super::*;
    use crate::command::Command;
    use crate::library::command::LibCommand;
    use crate::machine::connector::FakeConnector;
    use crate::machine::fake_machine::FakeOs;
    use crate::machine::testkit::TestRig;
    use tempest_proto::identity::{TempesterVersion, VOICE_WORD_TEMPESTER_1512};
    use tempest_proto::sound::Sound;
    use tempest_proto::sound_message;

    /// Connected to a fake machine announcing `version`.
    pub fn rig_on(label: &str, version: [u16; 4]) -> TestRig {
        let os = FakeOs {
            announced: TempesterVersion(version),
            voice_words: Some([VOICE_WORD_TEMPESTER_1512; 6]),
        };
        let mut rig = TestRig::with_connector(label, FakeConnector::with_os(os));
        rig.machine.handle(Command::Connect(None));
        rig.events();
        rig
    }

    /// Bytes sent to the fake machine as from any sender.
    pub fn send_to(rig: &TestRig, bytes: &[u8]) {
        tempest_midi::Transport::send(rig.transport().as_ref(), bytes).unwrap();
    }

    /// `count` sounds stored on the fake machine's folder 0 (Kicks), as any sender's `63` would.
    pub fn fill_kicks(rig: &TestRig, count: usize) {
        for n in 0..count {
            let mut sound = Sound::with_defaults();
            sound.set_name(&format!("Kick {n:02}")).unwrap();
            let file =
                sound_message::encode_file(&format!("/S/Kicks/Kick {n:02}"), &sound).unwrap();
            send_to(rig, &file);
        }
    }

    pub fn lib(rig: &mut TestRig, command: LibCommand) {
        rig.machine.handle(Command::Lib(command));
    }

    pub fn listed(event: &Event) -> Vec<String> {
        let Some(Json::Arr(names)) = event.field("names") else {
            panic!("no names: {event:?}");
        };
        names
            .iter()
            .filter_map(|n| match n {
                Json::Obj(fields) => fields.iter().find(|(k, _)| *k == "name"),
                _ => None,
            })
            .filter_map(|(_, v)| match v {
                Json::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;
    use crate::library::command::LibCommand;
    use tempest_proto::flash_file::{beat_file, file_message, CMD_BEAT_FILE};
    use tempest_proto::sound::Sound;

    fn list(rig: &mut crate::machine::testkit::TestRig, kind: Kind, folder: &str) -> Event {
        lib(
            rig,
            LibCommand::MachineList {
                kind,
                folder: folder.into(),
            },
        );
        rig.expect("machine_folder")
    }

    #[test]
    fn test_list_when_a_folder_holds_more_than_one_chunk_returns_every_name_in_order() {
        let mut rig = rig_on("machine-list", [1, 7, 1, 0]);
        fill_kicks(&rig, 20);

        let event = list(&mut rig, Kind::Sounds, "Kicks");

        assert_eq!(event.field("total"), Some(&20usize.into()));
        let names = listed(&event);
        assert_eq!(names.len(), 20, "two chunks of 16 and 4");
        assert_eq!(names[0], "Kick 00");
        assert_eq!(names[19], "Kick 19");
    }

    #[test]
    fn test_list_when_the_os_is_older_than_1710_returns_a_precondition_naming_it() {
        // counter-proof: the same request to a 1.7.0.0 machine, which answers none of these
        let mut rig = rig_on("machine-list-old", [1, 7, 0, 0]);

        lib(
            &mut rig,
            LibCommand::MachineList {
                kind: Kind::Sounds,
                folder: "Kicks".into(),
            },
        );

        let error = rig.expect("error");
        assert_eq!(error.field("code"), Some(&"precondition".into()));
        assert!(format!("{:?}", error.field("message")).contains("1.7.1.0"));
    }

    fn beat_data(name: &str) -> Vec<u8> {
        let sounds = std::array::from_fn(|_| Sound::with_defaults());
        tempest_proto::beat::synthetic_beat_data(name, &[(0, 1)], 4, &sounds)
    }

    #[test]
    fn test_list_when_a_beat_folder_or_the_top_level_is_asked_returns_its_files() {
        let mut rig = rig_on("list-beats", [1, 7, 1, 0]);
        send_to(
            &rig,
            &beat_file("Beats 2", "Groove", &beat_data("Groove")).unwrap(),
        );
        send_to(
            &rig,
            &beat_file("Beats 2", "Funk", &beat_data("Funk")).unwrap(),
        );
        // counter-proof: the same name again replaces the file, it is not listed twice
        send_to(
            &rig,
            &beat_file("Beats 2", "Groove", &beat_data("Groove")).unwrap(),
        );

        let beats_2 = list(&mut rig, Kind::Beats, "Beats 2");
        let top = list(&mut rig, Kind::Beats, "Top level");
        let projects = list(&mut rig, Kind::Projects, "Projects 1");

        assert_eq!(listed(&beats_2), ["Groove", "Funk"]);
        assert_eq!(beats_2.field("kind"), Some(&"beats".into()));
        assert_eq!(beats_2.field("folder"), Some(&0x12u8.into()));
        assert_eq!(
            listed(&top),
            ["Init Beat"],
            "the fake keeps « Init Beat » there"
        );
        assert_eq!(projects.field("folder_name"), Some(&"Projects 1".into()));
        assert!(listed(&projects).is_empty());
    }

    #[test]
    fn test_list_when_a_beat_is_stored_at_the_top_level_returns_it_there_only() {
        let mut rig = rig_on("list-top", [1, 7, 1, 0]);
        send_to(
            &rig,
            &file_message(CMD_BEAT_FILE, "/B/Loose", &beat_data("Loose")).unwrap(),
        );

        let top = list(&mut rig, Kind::Beats, "Top level");
        let factory = list(&mut rig, Kind::Beats, "Factory");

        assert_eq!(listed(&top), ["Init Beat", "Loose"]);
        assert!(listed(&factory).is_empty());
    }

    #[test]
    fn test_folder_request_when_asked_returns_the_folder_code_or_a_refusal() {
        assert_eq!(folder_request(Kind::Sounds, "User 4").unwrap(), 0x0D);
        assert_eq!(folder_request(Kind::Beats, "Factory").unwrap(), 0x10);
        assert_eq!(folder_request(Kind::Beats, "Top level").unwrap(), 0x1A);
        assert_eq!(folder_request(Kind::Projects, "Projects 9").unwrap(), 0x29);
        assert!(folder_request(Kind::Sounds, "Beats 1").is_err());
        assert!(folder_request(Kind::Beats, "Kicks").is_err());
        assert!(folder_request(Kind::Sounds, "Factory").is_err());
    }
}
