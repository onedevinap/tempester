//! Deleting files of the machine's folders, on the fake machine (1.7.2.0): the request bytes, each status, the batch
//! that stops, the OS gate, the folders never touched, and the folder listed and counted again.

use super::*;
use crate::json::Json;
use crate::library::command::LibCommand;
use crate::machine::fake_machine::delete_mood_message;
use crate::machine::machine_folders::testing::{fill_kicks, lib, listed, rig_on, send_to};
use crate::machine::testkit::TestRig;
use tempest_proto::flash_file::beat_file;
use tempest_proto::identity::TempesterVersion;
use tempest_proto::machine_files::{count_request, list_request, CMD_DELETE_REQUEST};
use tempest_proto::sound::Sound;
use tempest_proto::sound_message;

const OS: [u16; 4] = [1, 7, 2, 0];

/// Connected to a fake machine that runs `version` and has told the app so (the answer to request `43`).
fn rig_running(label: &str, version: [u16; 4]) -> TestRig {
    let mut rig = rig_on(label, version);
    rig.machine.announced = Some(TempesterVersion(version));
    rig
}

fn delete(rig: &mut TestRig, kind: Kind, folder: &str, names: &[&[u8]]) {
    lib(
        rig,
        LibCommand::MachineDelete {
            kind,
            folder: folder.into(),
            names: names.iter().map(|n| n.to_vec()).collect(),
        },
    );
}

/// The SysEx messages sent since packet `from`.
fn sent_since(rig: &TestRig, from: usize) -> Vec<Vec<u8>> {
    rig.transport().sent()[from..].to_vec()
}

fn deletes(messages: &[Vec<u8>]) -> usize {
    messages
        .iter()
        .filter(|m| m.get(3) == Some(&CMD_DELETE_REQUEST))
        .count()
}

fn lines(event: &Event) -> Vec<String> {
    let Some(Json::Arr(lines)) = event.field("lines") else {
        panic!("no lines: {event:?}");
    };
    lines
        .iter()
        .map(|line| match line {
            Json::Str(text) => text.clone(),
            other => panic!("not a line: {other:?}"),
        })
        .collect()
}

/// The names the fake machine holds in `folder` now, asked apart from the command under test.
fn held(rig: &mut TestRig, kind: Kind, folder: &str) -> Vec<String> {
    rig.events();
    lib(
        rig,
        LibCommand::MachineList {
            kind,
            folder: folder.into(),
        },
    );
    listed(&rig.expect("machine_folder"))
}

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
fn test_delete_when_files_are_chosen_returns_one_48_each_then_the_folder_and_the_counts_again() {
    let mut rig = rig_running("delete", OS);
    fill_kicks(&rig, 3);
    let from = rig.transport().sent().len();

    delete(&mut rig, Kind::Sounds, "Kicks", &[b"Kick 00", b"Kick 02"]);

    assert_eq!(
        sent_since(&rig, from),
        vec![
            delete_request(0x00, b"Kick 00").unwrap(),
            delete_request(0x00, b"Kick 02").unwrap(),
            list_request(0x00, 0).unwrap(),
            count_request(),
        ],
        "one request per file, in order, then the listing and the counts"
    );
    let events = rig.events();
    let done = events.iter().find(|e| e.name == "lib_done").expect("done");
    assert_eq!(done.field("title"), Some(&"Delete".into()));
    assert_eq!(done.field("bad"), Some(&false.into()));
    assert_eq!(
        lines(done),
        [
            "2 files deleted from Kicks.",
            "\"Kick 00\": deleted.",
            "\"Kick 02\": deleted."
        ]
    );
    let folder = events
        .iter()
        .find(|e| e.name == "machine_folder")
        .expect("the folder listed again");
    assert_eq!(listed(folder), ["Kick 01"]);
    let counts = events
        .iter()
        .find(|e| e.name == "machine_counts")
        .expect("the counts asked again");
    assert_eq!(count_of(counts, "sounds", "Kicks"), Some(1usize.into()));
    let told = events
        .iter()
        .find(|e| e.name == "machine_deleted")
        .expect("told");
    assert_eq!(told.field("listed"), Some(&true.into()));
    assert_eq!(told.field("folder_name"), Some(&"Kicks".into()));
}

#[test]
fn test_delete_when_a_beat_and_a_project_folder_are_asked_returns_their_folder_codes() {
    let mut rig = rig_running("delete-beat", OS);
    let sounds = std::array::from_fn(|_| Sound::with_defaults());
    let data = tempest_proto::beat::synthetic_beat_data("B", &[], 0, &sounds);
    send_to(&rig, &beat_file("Beats 9", "TPTEST B", &data).unwrap());
    let from = rig.transport().sent().len();

    delete(&mut rig, Kind::Beats, "Beats 9", &[b"TPTEST B"]);
    delete(&mut rig, Kind::Projects, "Projects 1", &[b"Nowhere"]);

    let sent = sent_since(&rig, from);
    assert_eq!(sent[0], delete_request(0x19, b"TPTEST B").unwrap());
    assert!(sent.contains(&delete_request(0x21, b"Nowhere").unwrap()));
    assert!(held(&mut rig, Kind::Beats, "Beats 9").is_empty());
}

#[test]
fn test_delete_when_a_file_is_already_gone_returns_it_said_and_goes_on_with_the_next() {
    let mut rig = rig_running("delete-gone", OS);
    fill_kicks(&rig, 2);
    let from = rig.transport().sent().len();

    delete(&mut rig, Kind::Sounds, "Kicks", &[b"Nowhere", b"Kick 01"]);

    assert_eq!(
        deletes(&sent_since(&rig, from)),
        2,
        "02 does not stop the batch"
    );
    let done = rig.expect("lib_done");
    assert_eq!(
        lines(&done),
        [
            "1 file deleted from Kicks. 1 file already gone.",
            "\"Nowhere\": already gone (no such file on the Tempest).",
            "\"Kick 01\": deleted."
        ]
    );
    assert_eq!(done.field("bad"), Some(&false.into()));
    assert_eq!(held(&mut rig, Kind::Sounds, "Kicks"), ["Kick 00"]);
}

#[test]
fn test_delete_when_the_machine_answers_05_returns_the_batch_stopped_and_what_to_do() {
    let mut rig = rig_running("delete-refused", OS);
    fill_kicks(&rig, 3);
    send_to(&rig, &delete_mood_message(Some(0x05)));
    let from = rig.transport().sent().len();

    delete(
        &mut rig,
        Kind::Sounds,
        "Kicks",
        &[b"Kick 00", b"Kick 01", b"Kick 02"],
    );

    let sent = sent_since(&rig, from);
    assert_eq!(deletes(&sent), 1, "nothing is asked after a refusal");
    assert_eq!(
        &sent[1..],
        &[list_request(0x00, 0).unwrap(), count_request()],
        "the machine answered: the folder and the counts are read again"
    );
    let events = rig.events();
    let done = events.iter().find(|e| e.name == "lib_done").expect("done");
    assert_eq!(
        lines(done),
        [
            "The Tempest refused: stop the sequencer and leave the Save / Load screen (on « Receiving », press a key on the Tempest), then delete again.",
            "0 files deleted from Kicks.",
            "2 files not tried: nothing more was sent.",
            "\"Kick 00\": not deleted."
        ]
    );
    assert_eq!(done.field("bad"), Some(&true.into()));
    assert_eq!(held(&mut rig, Kind::Sounds, "Kicks").len(), 3);
    // counter-proof: the same batch once the machine is at rest
    send_to(&rig, &delete_mood_message(Some(0)));
    delete(
        &mut rig,
        Kind::Sounds,
        "Kicks",
        &[b"Kick 00", b"Kick 01", b"Kick 02"],
    );
    assert!(held(&mut rig, Kind::Sounds, "Kicks").is_empty());
}

#[test]
fn test_delete_when_the_receiving_screen_is_up_returns_05_as_the_machine() {
    let mut rig = rig_running("delete-receiving", OS);
    fill_kicks(&rig, 1);
    send_to(
        &rig,
        &sound_message::encode_current(&Sound::with_defaults()),
    );

    delete(&mut rig, Kind::Sounds, "Kicks", &[b"Kick 00"]);

    assert!(
        lines(&rig.expect("lib_done"))[0].starts_with("The Tempest refused: stop the sequencer")
    );
    assert_eq!(held(&mut rig, Kind::Sounds, "Kicks"), ["Kick 00"]);
}

#[test]
fn test_delete_when_the_file_system_fails_returns_the_batch_stopped_on_code_04() {
    let mut rig = rig_running("delete-failed", OS);
    fill_kicks(&rig, 2);
    send_to(&rig, &delete_mood_message(Some(0x04)));
    let from = rig.transport().sent().len();

    delete(&mut rig, Kind::Sounds, "Kicks", &[b"Kick 00", b"Kick 01"]);

    assert_eq!(deletes(&sent_since(&rig, from)), 1);
    let done = rig.expect("lib_done");
    assert_eq!(
        lines(&done)[0],
        "The Tempest could not delete \"Kick 00\": its file system reported an error (code 04)."
    );
    assert_eq!(done.field("bad"), Some(&true.into()));
}

#[test]
fn test_delete_when_the_machine_does_not_answer_returns_the_batch_stopped_and_nothing_more_sent() {
    let mut rig = rig_running("delete-silent", OS);
    fill_kicks(&rig, 2);
    send_to(&rig, &delete_mood_message(None));
    let from = rig.transport().sent().len();

    delete(&mut rig, Kind::Sounds, "Kicks", &[b"Kick 00", b"Kick 01"]);

    assert_eq!(
        sent_since(&rig, from),
        vec![delete_request(0x00, b"Kick 00").unwrap()],
        "no second request, no listing, no counts"
    );
    let events = rig.events();
    let done = events.iter().find(|e| e.name == "lib_done").expect("done");
    let said = lines(done);
    assert!(
        said[0].starts_with(
            "No answer from the Tempest within 1 s for \"Kick 00\": it may or may not be deleted."
        ),
        "{said:?}"
    );
    assert_eq!(said[2], "1 file not tried: nothing more was sent.");
    assert_eq!(said[3], "\"Kick 00\": no answer.");
    assert_eq!(done.field("bad"), Some(&true.into()));
    let told = events
        .iter()
        .find(|e| e.name == "machine_deleted")
        .expect("told");
    assert_eq!(
        told.field("listed"),
        Some(&false.into()),
        "the page must not keep its old listing"
    );
    assert!(events.iter().all(|e| e.name != "machine_folder"));
}

#[test]
fn test_delete_when_the_os_is_older_than_1720_or_unknown_returns_a_precondition_and_sends_nothing()
{
    let mut old = rig_running("delete-old", [1, 7, 1, 0]);
    fill_kicks(&old, 1);
    let from = old.transport().sent().len();

    delete(&mut old, Kind::Sounds, "Kicks", &[b"Kick 00"]);

    let error = old.expect("error");
    assert_eq!(error.field("code"), Some(&"precondition".into()));
    assert!(format!("{:?}", error.field("message")).contains("1.7.2.0"));
    assert!(sent_since(&old, from).is_empty());
    // an OS the app cannot name: refused too, even on the fake machine
    let mut unknown = rig_running("delete-unknown", OS);
    unknown.machine.announced = None;
    let from = unknown.transport().sent().len();
    delete(&mut unknown, Kind::Sounds, "Kicks", &[b"Kick 00"]);
    assert_eq!(
        unknown.expect("error").field("code"),
        Some(&"precondition".into())
    );
    assert!(sent_since(&unknown, from).is_empty());
    // counter-proof: 1.7.2.0 announced, the same command goes out
    let mut new = rig_running("delete-new", OS);
    let from = new.transport().sent().len();
    delete(&mut new, Kind::Sounds, "Kicks", &[b"Kick 00"]);
    assert_eq!(deletes(&sent_since(&new, from)), 1);
}

#[test]
fn test_delete_when_factory_a_top_level_or_a_bad_name_is_asked_returns_invalid_and_sends_nothing() {
    let mut rig = rig_running("delete-refused-here", OS);
    fill_kicks(&rig, 1);
    let from = rig.transport().sent().len();

    for (kind, folder, names) in [
        (Kind::Beats, "Factory", vec![&b"Demo"[..]]),
        (Kind::Beats, "Top level", vec![&b"Init Beat"[..]]),
        (Kind::Projects, "Factory", vec![&b"Demo"[..]]),
        (Kind::Projects, "Top level", vec![&b"x"[..]]),
        (Kind::Sounds, "Live", vec![&b"x"[..]]),
        (Kind::Sounds, "Beats 1", vec![&b"x"[..]]),
        (Kind::Sounds, "Kicks", vec![&b"Kick 00"[..], &b"a\\b"[..]]),
        (Kind::Sounds, "Kicks", vec![&b"Kick 00 "[..]]),
        (Kind::Sounds, "Kicks", vec![&b"Caf\xE9"[..]]),
    ] {
        delete(&mut rig, kind, folder, &names);
        assert_eq!(
            rig.expect("error").field("code"),
            Some(&"invalid".into()),
            "{folder} {names:?}"
        );
    }

    assert!(
        sent_since(&rig, from).is_empty(),
        "a batch with one bad name sends nothing at all"
    );
    assert_eq!(held(&mut rig, Kind::Sounds, "Kicks"), ["Kick 00"]);
    assert_eq!(held(&mut rig, Kind::Beats, "Top level"), ["Init Beat"]);
}

#[test]
fn test_report_when_each_refusal_stops_the_batch_returns_its_own_first_line() {
    let names = [b"A".to_vec(), b"B".to_vec()];
    let wait = Duration::from_secs(12);
    let first = |status| report("User 4", &names, &[Outcome::Answered(status)], wait)[0].clone();

    assert_eq!(
        first(DeleteStatus::FolderNotAllowed),
        "The Tempest does not delete from User 4 (code 01)."
    );
    assert_eq!(
        first(DeleteStatus::BadName),
        "The Tempest refused the name \"A\" (code 06)."
    );
    assert_eq!(
        first(DeleteStatus::Other(0x33)),
        "The Tempest answered a code this app does not know for \"A\" (code 33)."
    );
    assert_eq!(
        report("User 4", &names, &[Outcome::Silent], wait)[0],
        "No answer from the Tempest within 12 s for \"A\": it may or may not be deleted. Open User 4 again to see."
    );
    for status in [
        DeleteStatus::FolderNotAllowed,
        DeleteStatus::FileSystem,
        DeleteStatus::RefusedNow,
        DeleteStatus::BadName,
        DeleteStatus::Other(3),
    ] {
        assert!(!Outcome::Answered(status).goes_on(), "{status:?}");
    }
    assert!(!Outcome::Silent.goes_on());
    // counter-proof: the two answers that let the batch go on, and a whole batch has no stop line
    assert!(Outcome::Answered(DeleteStatus::Removed).goes_on());
    assert!(Outcome::Answered(DeleteStatus::NotFound).goes_on());
    let whole = [Outcome::Answered(DeleteStatus::Removed); 2];
    assert_eq!(
        report("User 4", &names, &whole, wait)[0],
        "2 files deleted from User 4."
    );
}
