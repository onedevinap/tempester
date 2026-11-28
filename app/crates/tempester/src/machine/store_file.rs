//! A library Sound or Beat stored as a file in a folder of the machine (public issue #10), instead of replacing what
//! the machine plays. The stock OS does it already (`Docs/analyses/study-indexed-sysex.md` §4.4,
//! `Docs/analyses/study-beat-project-files.md`): a `63` (sound) or `62` (beat) is written to the path it carries. The
//! app builds the path itself: a known folder and the item's own name, far below the receivers' unbounded path copies.
//!
//! The machine answers nothing, and the messages say so. Tried on the project's Tempest (1.7.0.0, 28/11/2026): a file
//! already there under that name is replaced; a beat is refused silently until the machine has refreshed its free-space
//! figure (Load Beat opened once since power-on).

use tempest_proto::beat;
use tempest_proto::flash_file::{self, BEAT_FOLDERS, PROJECT_FOLDERS};
use tempest_proto::machine_files::{BAD_PATH_OR_NAME, STORED};
use tempest_proto::sound_message::{self, SoundMessage, CMD_SOUND_FILE};

use super::manager::done_event;
use super::Machine;
use crate::command::Kind;
use crate::error::AppError;
use crate::event::Event;
use crate::library::inspect::SOUND_TYPES;

impl Machine {
    pub(super) fn store_on_machine(&mut self, id: &str, folder: &str) -> Result<(), AppError> {
        if id.is_empty() {
            return Err(AppError::Invalid("choose an item of the library".into()));
        }
        let kind = self.library().item(id)?.kind;
        let (message, name, lines) = match kind {
            Kind::Sounds => self.sound_file(id, folder)?,
            Kind::Beats => self.beat_file(id, folder)?,
            Kind::Projects => self.project_file(id, folder)?,
        };
        let what = match kind {
            Kind::Sounds => "sound file",
            Kind::Beats => "beat file",
            Kind::Projects => "project file",
        };
        let sent = format!("\"{name}\" sent to {folder}.");
        let mut all = if kind == Kind::Sounds {
            let wait = self.status_wait;
            let status = self.send_for_status(what, &message, CMD_SOUND_FILE, wait)?;
            // The machine's word first: the toast shows the first line only.
            status_lines(status, &name, folder, sent)
        } else {
            self.send_sysex_aside(what, &message)?;
            vec![sent]
        };
        self.emit(Event::new("sent").with("kind", what));
        all.extend(lines);
        self.emit(done_event("Store", &all));
        Ok(())
    }

    fn sound_file(
        &mut self,
        id: &str,
        folder: &str,
    ) -> Result<(Vec<u8>, String, Vec<String>), AppError> {
        if !SOUND_TYPES.contains(&folder) {
            return Err(AppError::Invalid(format!(
                "\"{folder}\" is not a Sound folder of the Tempest"
            )));
        }
        let subject = self.send_subject(Kind::Sounds, id)?;
        let sound = match sound_message::decode(&subject.facts.canonical) {
            Ok(SoundMessage::File { sound, .. } | SoundMessage::Current(sound)) => sound,
            Err(e) => return Err(AppError::Invalid(e.to_string())),
        };
        let name = own_name(&sound.name(), "sound")?;
        let message = sound_message::encode_file(&format!("/S/{folder}/{name}"), &sound)
            .map_err(|e| AppError::Invalid(e.to_string()))?;
        let lines = vec!["A sound of the same name there is replaced; Live is not.".into()];
        Ok((message, name, lines))
    }

    fn beat_file(
        &mut self,
        id: &str,
        folder: &str,
    ) -> Result<(Vec<u8>, String, Vec<String>), AppError> {
        if !BEAT_FOLDERS.contains(&folder) {
            return Err(AppError::Invalid(format!(
                "\"{folder}\" is not a beat folder (Beats 1 to 9)"
            )));
        }
        let subject = self.send_subject(Kind::Beats, id)?;
        let canonical = &subject.facts.canonical;
        let data = beat::read_body(&canonical[4..canonical.len() - 1])
            .map_err(|e| AppError::Invalid(e.to_string()))?;
        let name = own_name(&subject.facts.name, "beat")?;
        let message = flash_file::beat_file(folder, &name, &data)
            .map_err(|e| AppError::Invalid(e.to_string()))?;
        let lines = vec![
            "Not confirmed by the Tempest: look for it in Load Beat.".into(),
            "Not there? Open Load Beat on the Tempest once, then store it again.".into(),
        ];
        Ok((message, name, lines))
    }
}

impl Machine {
    fn project_file(
        &mut self,
        id: &str,
        folder: &str,
    ) -> Result<(Vec<u8>, String, Vec<String>), AppError> {
        if !PROJECT_FOLDERS.contains(&folder) {
            return Err(AppError::Invalid(format!(
                "\"{folder}\" is not a project folder (Projects 1 to 9)"
            )));
        }
        if self.project_busy() {
            return Err(AppError::Busy);
        }
        if self.clock_running() {
            return Err(AppError::Precondition(
                "stop the clock before storing a project",
            ));
        }
        let subject = self.project_subject(id, None)?;
        let name = own_name(&subject.name, "project")?;
        let message = flash_file::project_file(folder, &name, &subject.project)
            .map_err(|e| AppError::Invalid(e.to_string()))?;
        let seconds = message.len() / 3125 + 1;
        let lines = vec![
            format!("Takes about {seconds} s; the Tempest shows « Receiving »."),
            "Not confirmed by the Tempest: look for it in Load Project. A project of the same name there is replaced; Live is not.".into(),
        ];
        Ok((message, name, lines))
    }
}

/// What the machine said after a stored sound (Tempester 1.7.1.0, n°76), in plain words, its verdict first.
fn status_lines(status: Option<u8>, name: &str, folder: &str, sent: String) -> Vec<String> {
    match status {
        Some(STORED) => vec![format!("\"{name}\" stored in {folder}. The Tempest confirmed.")],
        Some(BAD_PATH_OR_NAME) => vec![
            format!("Not stored: the Tempest refused \"{name}\" for {folder}."),
            "Tempest code 06 (path refused).".into(),
        ],
        Some(code) => vec![
            format!("Not stored: the Tempest could not write \"{name}\" in {folder}; it may be full."),
            format!("Tempest code {code:02X}."),
        ],
        None => vec![
            sent,
            "Not confirmed: look for it in Load Sound, or update the Tempest's OS (Tempester 1.7.1.0).".into(),
        ],
    }
}

/// The item's own name, trimmed; refused when empty.
fn own_name(name: &str, what: &str) -> Result<String, AppError> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Invalid(format!(
            "this {what} has no name: rename it first"
        )));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Command;
    use crate::library::command::LibCommand;
    use crate::machine::testkit::TestRig;
    use tempest_proto::sound::Sound;

    /// The fake machine's sound fetched and saved under its own name; its library id.
    fn saved(rig: &mut TestRig) -> String {
        rig.machine.handle(Command::FetchSound);
        rig.machine.handle(Command::SaveSound("Fake Kick".into()));
        rig.events();
        let (items, _) = rig.machine.library().list(Kind::Sounds).unwrap();
        items[0].id.clone()
    }

    fn store(rig: &mut TestRig, id: &str, folder: &str) {
        rig.machine.handle(Command::Lib(LibCommand::StoreOnMachine {
            id: id.into(),
            folder: folder.into(),
        }));
    }

    #[test]
    fn test_store_when_a_folder_is_chosen_returns_the_63_file_at_that_path_and_the_pad_untouched() {
        let mut rig = TestRig::connected("store-file");
        let id = saved(&mut rig);
        let sound: Sound = rig.machine.fetched_sound.clone().unwrap();
        let from = rig.transport().sent_bytes().len();

        store(&mut rig, &id, "User 1");

        let sent = rig.transport().sent_bytes()[from..].to_vec();
        assert_eq!(
            sent,
            sound_message::encode_file("/S/User 1/Fake Kick", &sound).unwrap()
        );
        assert!(rig.events().iter().any(|e| e.name == "lib_done"));
        rig.machine.handle(Command::FetchSound);
        assert_eq!(
            rig.machine.fetched_sound,
            Some(sound),
            "the pad's sound is not replaced"
        );
    }

    #[test]
    fn test_store_when_the_folder_is_not_one_of_the_14_returns_invalid_and_sends_nothing() {
        let mut rig = TestRig::connected("store-bad-folder");
        let id = saved(&mut rig);
        let from = rig.transport().sent_bytes().len();

        for folder in ["User 5", "../B", "Kicks/../..", ""] {
            store(&mut rig, &id, folder);
            assert_eq!(
                rig.expect("error").field("code"),
                Some(&"invalid".into()),
                "{folder:?}"
            );
        }
        assert_eq!(rig.transport().sent_bytes().len(), from);
        // counter-proof: a real folder goes out
        store(&mut rig, &id, "Kicks");
        assert!(rig.transport().sent_bytes().len() > from);
    }

    #[test]
    fn test_store_when_the_sound_has_no_name_of_its_own_returns_invalid_and_sends_nothing() {
        let mut rig = TestRig::connected("store-unnamed");
        let mut sound = Sound::with_defaults();
        sound.set_name("").unwrap();
        rig.machine.handle(Command::Lib(LibCommand::Import {
            name: "Blank.syx".into(),
            data: sound_message::encode_file("Blank", &sound).unwrap(),
        }));
        rig.events();
        let (items, _) = rig.machine.library().list(Kind::Sounds).unwrap();
        let from = rig.transport().sent_bytes().len();

        store(&mut rig, &items[0].id, "User 1");

        assert_eq!(rig.expect("error").field("code"), Some(&"invalid".into()));
        assert_eq!(rig.transport().sent_bytes().len(), from);
    }

    #[test]
    fn test_store_when_a_beat_goes_to_a_beat_folder_returns_the_62_file_the_machine_accepted() {
        let mut rig = TestRig::connected("store-beat");
        rig.machine.handle(Command::FetchBeat);
        rig.machine.handle(Command::SaveBeat("Fake beat 01".into()));
        rig.events();
        let (items, _) = rig.machine.library().list(Kind::Beats).unwrap();
        let message = rig.machine.fetched_beat.as_ref().unwrap().message.clone();
        let data = beat::read_body(&message[4..message.len() - 1]).unwrap();
        let from = rig.transport().sent_bytes().len();

        store(&mut rig, &items[0].id, "Beats 9");

        assert_eq!(
            rig.transport().sent_bytes()[from..].to_vec(),
            flash_file::beat_file("Beats 9", "Fake beat 01", &data).unwrap()
        );
        assert!(rig.events().iter().any(|e| e.name == "lib_done"));
    }

    #[test]
    fn test_store_when_a_beat_goes_to_factory_or_a_sound_folder_returns_invalid_and_sends_nothing()
    {
        let mut rig = TestRig::connected("store-beat-folder");
        rig.machine.handle(Command::FetchBeat);
        rig.machine.handle(Command::SaveBeat("Fake beat 01".into()));
        rig.events();
        let (items, _) = rig.machine.library().list(Kind::Beats).unwrap();
        let from = rig.transport().sent_bytes().len();

        for folder in ["Factory", "User 1", "Beats 10"] {
            store(&mut rig, &items[0].id, folder);
            assert_eq!(
                rig.expect("error").field("code"),
                Some(&"invalid".into()),
                "{folder}"
            );
        }
        assert_eq!(rig.transport().sent_bytes().len(), from);
    }

    #[test]
    fn test_store_when_a_project_goes_to_a_project_folder_returns_the_61_file_of_its_16_beats() {
        let mut rig = crate::machine::project::support::rig_with_everything("store-project");
        rig.machine.rate = 100_000_000; // tests do not wait for the cable
        let (items, _) = rig.machine.library().list(Kind::Projects).unwrap();
        let item = &items[0];
        let subject = rig.machine.project_subject(&item.id, None).unwrap();
        let expected =
            flash_file::project_file("Projects 9", item.name.trim(), &subject.project).unwrap();
        let from = rig.transport().sent_bytes().len();

        store(&mut rig, &item.id, "Projects 9");

        assert_eq!(rig.transport().sent_bytes()[from..].to_vec(), expected);
        // counter-proof: Factory and a beat folder are refused, nothing more is sent
        let sent = rig.transport().sent_bytes().len();
        for folder in ["Factory", "Beats 1"] {
            store(&mut rig, &item.id, folder);
        }
        assert_eq!(rig.transport().sent_bytes().len(), sent);
    }

    fn lines_of(rig: &mut TestRig) -> String {
        let done = rig.expect("lib_done");
        format!("{:?}", done.field("lines"))
    }

    #[test]
    fn test_store_when_the_machine_runs_1710_or_later_returns_its_confirmation() {
        let os = crate::machine::fake_machine::FakeOs {
            announced: tempest_proto::identity::TempesterVersion([1, 7, 1, 0]),
            voice_words: Some([tempest_proto::identity::VOICE_WORD_TEMPESTER_1512; 6]),
        };
        let mut rig = TestRig::with_connector(
            "store-confirmed",
            crate::machine::connector::FakeConnector::with_os(os),
        );
        rig.machine.handle(Command::Connect(None));
        rig.events();
        let id = saved(&mut rig);

        store(&mut rig, &id, "User 2");

        assert!(lines_of(&mut rig).contains("The Tempest confirmed"));
        // the confirmed file is really there: the 1.7.1.0 listing shows it
        rig.machine.handle(Command::Lib(LibCommand::MachineList {
            kind: Kind::Sounds,
            folder: "User 2".into(),
        }));
        assert!(format!("{:?}", rig.expect("machine_folder")).contains("Fake Kick"));
    }

    #[test]
    fn test_store_when_the_machine_runs_an_older_os_returns_that_it_does_not_confirm() {
        // counter-proof: the default fake (1.6.7.0) stores the file but says nothing
        let mut rig = TestRig::connected("store-unconfirmed");
        let id = saved(&mut rig);

        store(&mut rig, &id, "User 2");

        let lines = lines_of(&mut rig);
        assert!(lines.contains("Not confirmed"), "{lines}");
        assert!(!lines.contains("Tempest confirmed"), "{lines}");
    }
}
