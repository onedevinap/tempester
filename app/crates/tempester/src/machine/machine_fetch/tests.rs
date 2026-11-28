//! Fetching files of the machine's folders into the library, on the fake machine (1.7.1.0): sounds, beats and
//! projects, the folder they are filed in, and what the library keeps of each.

use super::*;
use crate::library::command::LibCommand;
use crate::library::model::Item;
use crate::machine::fake_machine;
use crate::machine::machine_folders::testing::{fill_kicks, lib, rig_on, send_to};
use crate::machine::testkit::TestRig;
use tempest_proto::flash_file::{beat_file, project_file};
use tempest_proto::project::{Project, ProjectAssembler};
use tempest_proto::sound::Sound;
use tempest_proto::sound_message;

fn fetch(rig: &mut TestRig, kind: Kind, folder: &str, names: &[&[u8]]) {
    lib(
        rig,
        LibCommand::MachineFetch {
            kind,
            folder: folder.into(),
            names: names.iter().map(|n| n.to_vec()).collect(),
        },
    );
    rig.events();
}

fn items(rig: &TestRig, kind: Kind) -> Vec<Item> {
    let (mut items, _) = rig.machine.library().list(kind).unwrap();
    items.sort_by(|a, b| a.name.cmp(&b.name));
    items
}

fn filed(rig: &TestRig, kind: Kind) -> Vec<(String, Option<String>)> {
    items(rig, kind)
        .into_iter()
        .map(|i| (i.name, i.machine_folder))
        .collect()
}

fn file_bytes(rig: &TestRig, item: &Item) -> Vec<u8> {
    let library = rig.machine.library();
    std::fs::read(library.file_of(item.kind, &item.path).unwrap()).unwrap()
}

fn beat_data(name: &str) -> Vec<u8> {
    let sounds = std::array::from_fn(|_| Sound::with_defaults());
    beat::synthetic_beat_data(name, &[(0, 1), (1, 2)], 8, &sounds)
}

/// The fake machine's 16-beat project, as Send Project gives it.
fn whole_project() -> Project {
    let mut assembler = ProjectAssembler::new();
    for message in fake_machine::project_messages() {
        assembler.accept(&message).unwrap();
    }
    assembler.finish().unwrap()
}

#[test]
fn test_fetch_when_sounds_are_chosen_returns_them_in_the_library() {
    let mut rig = rig_on("machine-fetch", [1, 7, 1, 0]);
    fill_kicks(&rig, 3);

    fetch(&mut rig, Kind::Sounds, "Kicks", &[b"Kick 00", b"Kick 02"]);

    let names: Vec<_> = items(&rig, Kind::Sounds)
        .into_iter()
        .map(|i| i.name)
        .collect();
    assert_eq!(names, ["Kick 00", "Kick 02"]);
    assert!(items(&rig, Kind::Sounds)
        .iter()
        .all(|i| i.source == "machine"));
}

#[test]
fn test_fetch_when_a_name_is_not_on_the_machine_returns_a_message_and_nothing_saved() {
    let mut rig = rig_on("machine-fetch-missing", [1, 7, 1, 0]);

    lib(
        &mut rig,
        LibCommand::MachineFetch {
            kind: Kind::Beats,
            folder: "Beats 1".into(),
            names: vec![b"Nowhere".to_vec()],
        },
    );

    let done = rig.expect("lib_done");
    assert!(format!("{:?}", done.field("lines")).contains("code 02"));
    assert!(items(&rig, Kind::Beats).is_empty());
}

#[test]
fn test_fetch_when_a_beat_is_chosen_returns_its_standard_dump_filed_in_its_folder() {
    let mut rig = rig_on("fetch-beat", [1, 7, 1, 0]);
    let data = beat_data("Groove");
    send_to(&rig, &beat_file("Beats 3", "Groove", &data).unwrap());

    fetch(&mut rig, Kind::Beats, "Beats 3", &[b"Groove"]);

    let kept = items(&rig, Kind::Beats);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].name, "Groove");
    assert_eq!(kept[0].source, "machine");
    assert_eq!(kept[0].machine_folder.as_deref(), Some("Beats 3"));
    assert_eq!(file_bytes(&rig, &kept[0]), beat::standard_dump(&data));
}

#[test]
fn test_fetch_when_a_project_is_chosen_returns_its_5e_and_16_5c_and_stores_back_the_same_file() {
    let mut rig = rig_on("fetch-project", [1, 7, 1, 0]);
    let project = whole_project();
    let sent = project_file("Projects 9", "TPTEST P", &project).unwrap();
    send_to(&rig, &sent);

    fetch(&mut rig, Kind::Projects, "Projects 9", &[b"TPTEST P"]);

    let kept = items(&rig, Kind::Projects);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].name, "TPTEST P");
    assert_eq!(kept[0].machine_folder.as_deref(), Some("Projects 9"));
    let bytes = file_bytes(&rig, &kept[0]);
    assert_eq!(bytes, project.standard());
    let mut again = ProjectAssembler::new();
    for message in crate::library::inspect::messages_of(&bytes) {
        again.accept(message).unwrap();
    }
    let again = again.finish().unwrap();
    assert_eq!(
        project_file("Projects 9", "TPTEST P", &again).unwrap(),
        sent,
        "the library's project stores the same file on the machine"
    );
}

#[test]
fn test_fetch_when_from_the_top_level_or_into_an_open_folder_returns_that_filing() {
    let mut rig = rig_on("fetch-top", [1, 7, 1, 0]);
    send_to(
        &rig,
        &beat_file("Beats 1", "Other", &beat_data("Other")).unwrap(),
    );

    fetch(&mut rig, Kind::Beats, "Top level", &[b"Init Beat"]);
    lib(
        &mut rig,
        LibCommand::FetchInto {
            kind: Kind::Beats,
            folder: Some("Beats 7".into()),
        },
    );
    fetch(&mut rig, Kind::Beats, "Beats 1", &[b"Other"]);

    assert_eq!(
        filed(&rig, Kind::Beats),
        [
            ("Init Beat".to_string(), None),
            ("Other".to_string(), Some("Beats 7".to_string()))
        ],
        "the top level is no library folder; the folder open on the left wins over Beats 1"
    );
}

#[test]
fn test_fetch_when_a_library_folder_was_given_returns_the_sounds_filed_there() {
    let mut rig = rig_on("fetch-into", [1, 7, 1, 0]);
    fill_kicks(&rig, 2);

    lib(
        &mut rig,
        LibCommand::FetchInto {
            kind: Kind::Sounds,
            folder: Some("User 3".into()),
        },
    );
    fetch(&mut rig, Kind::Sounds, "Kicks", &[b"Kick 00"]);
    // counter-proof: the next fetch, with no folder given, is not filed (the folder served one save only)
    fetch(&mut rig, Kind::Sounds, "Kicks", &[b"Kick 01"]);

    assert_eq!(
        filed(&rig, Kind::Sounds),
        [
            ("Kick 00".to_string(), Some("User 3".to_string())),
            ("Kick 01".to_string(), None)
        ]
    );
}

#[test]
fn test_import_when_a_fetch_folder_is_pending_returns_the_import_unfiled() {
    let mut rig = rig_on("fetch-into-import", [1, 7, 1, 0]);
    let mut sound = Sound::with_defaults();
    sound.set_name("Imported").unwrap();
    let data = sound_message::encode_file("/S/Bass/Imported", &sound).unwrap();

    lib(
        &mut rig,
        LibCommand::FetchInto {
            kind: Kind::Sounds,
            folder: Some("User 3".into()),
        },
    );
    lib(
        &mut rig,
        LibCommand::Import {
            name: "Imported.syx".into(),
            data,
        },
    );
    rig.events();

    assert_eq!(
        filed(&rig, Kind::Sounds),
        [("Imported".to_string(), None)],
        "a file import is never filed by a fetch's folder"
    );
    assert_eq!(
        crate::library::machine_folder::machine_folder_of(&items(&rig, Kind::Sounds)[0]),
        "Bass",
        "its Sound Type shows it in Bass"
    );
}

#[test]
fn test_sort_into_when_the_folder_fits_returns_the_items_filed_and_their_files_unmoved() {
    let mut rig = rig_on("sort-into", [1, 7, 1, 0]);
    fill_kicks(&rig, 1);
    fetch(&mut rig, Kind::Sounds, "Kicks", &[b"Kick 00"]);
    let before = items(&rig, Kind::Sounds);
    let id = before[0].id.clone();

    lib(
        &mut rig,
        LibCommand::SortInto {
            ids: vec![id.clone()],
            folder: "Beats 1".into(),
        },
    );
    let refused = rig.expect("error");
    lib(
        &mut rig,
        LibCommand::SortInto {
            ids: vec![id.clone()],
            folder: "User 1".into(),
        },
    );
    let events = rig.events();

    assert!(format!("{:?}", refused.field("message")).contains("not a folder"));
    assert!(events
        .iter()
        .any(|e| e.name == "library" && format!("{:?}", e).contains("\"User 1\"")));
    let after = items(&rig, Kind::Sounds);
    assert_eq!(after[0].machine_folder.as_deref(), Some("User 1"));
    assert_eq!(after[0].path, before[0].path, "the file did not move");
}

#[test]
fn test_library_bytes_when_the_answer_is_not_a_whole_file_returns_an_error() {
    let data = beat_data("Cut");
    let good = beat_file("Beats 1", "Cut", &data).unwrap();
    let mut cut = good[..good.len() - 20].to_vec();
    cut.push(0xF7);

    assert!(library_bytes(Kind::Beats, &cut).is_err());
    assert!(
        library_bytes(Kind::Projects, &good).is_err(),
        "a beat is not a project"
    );
    assert_eq!(
        library_bytes(Kind::Beats, &good).unwrap(),
        beat::standard_dump(&data),
        "counter-proof: the whole file reads"
    );
}
