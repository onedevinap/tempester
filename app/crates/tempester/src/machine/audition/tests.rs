//! The audition through the worker's commands, on the fake machine and a disposable data folder: the bytes sent in
//! order (ask, find the selected pad, lend, play), the pad's own sound put back (by a `60`, or through the beat once
//! the user selected another pad), and what is refused.

use super::*;
use crate::command::Command;
use crate::library::command::LibCommand;
use crate::machine::fake_machine::select_pad_message;
use crate::machine::testkit::TestRig;
use tempest_midi::Transport;
use tempest_proto::sound_message::{encode_current, encode_file, REQUEST_BEAT, REQUEST_SOUND};

/// The pad the fake machine has selected at first; its sound (« Fake Kick ») is on no other pad.
const FIRST: usize = 0;
/// A pad whose sound two other pads of the fake's beat hold too.
const TWIN: usize = 8;

fn lib(rig: &mut TestRig, command: LibCommand) {
    rig.machine.handle(Command::Lib(command));
}

fn sound(name: &str, freq: u16) -> Sound {
    let mut sound = Sound::with_defaults();
    sound.set(0, freq).expect("in range");
    sound.set_name(name).expect("ascii");
    sound
}

fn import_sound(rig: &mut TestRig, name: &str, freq: u16) -> String {
    let file = encode_file(name, &sound(name, freq)).expect("encodes");
    lib(
        rig,
        LibCommand::Import {
            name: format!("{name}.syx"),
            data: file,
        },
    );
    rig.events();
    let (items, _) = rig.machine.library().list(Kind::Sounds).expect("lists");
    items
        .into_iter()
        .find(|i| i.name == name)
        .expect("imported")
        .id
}

/// A connected fake machine that has reported its Pad Function (16 Sounds at boot).
fn rig_in_sounds_mode(label: &str) -> TestRig {
    let mut rig = TestRig::connected(label);
    rig.machine.handle(Command::PanelState { pads: false });
    rig.machine.poll_incoming();
    rig.events();
    rig
}

fn play(rig: &TestRig, pad: usize) -> Vec<u8> {
    let channel = rig.machine.channel_index();
    let note = rig.machine.pad_note(pad as u8).expect("a pad of the table");
    vec![
        0x90 | channel,
        note,
        LISTEN_VELOCITY,
        0x80 | channel,
        note,
        0,
    ]
}

/// The `60` of `sound` as the worker sends it: followed by the Pads key, which leaves the Receiving screen.
fn lent(rig: &TestRig, sound: &Sound) -> Vec<u8> {
    let channel = rig.machine.channel_index();
    [
        encode_current(sound),
        vec![0xB0 | channel, 102, 28, 0xB0 | channel, 103, 28],
    ]
    .concat()
}

fn machine_sound(rig: &mut TestRig) -> Sound {
    rig.machine.query_sound().expect("the fake answers")
}

fn pad_sound(rig: &mut TestRig, pad: usize) -> Sound {
    let (_, sounds) = rig.machine.beat_sounds().expect("the fake answers");
    sounds[pad].clone().expect("a pad with a sound")
}

/// The user selects `pad` on the machine's panel.
fn select(rig: &TestRig, pad: usize) {
    rig.transport()
        .send(&select_pad_message(pad as u8))
        .expect("the fake takes it");
}

/// What the worker sent while `act` ran.
fn sent_by(rig: &mut TestRig, act: impl FnOnce(&mut TestRig)) -> Vec<u8> {
    let before = rig.transport().sent_bytes().len();
    act(rig);
    rig.transport().sent_bytes()[before..].to_vec()
}

fn audition(rig: &mut TestRig, id: &str) -> Vec<u8> {
    sent_by(rig, |rig| {
        lib(rig, LibCommand::Audition { id: id.to_string() })
    })
}

fn end(rig: &mut TestRig) -> Vec<u8> {
    sent_by(rig, |rig| lib(rig, LibCommand::AuditionEnd))
}

fn code(rig: &mut TestRig) -> Option<crate::json::Json> {
    rig.expect("error").field("code").cloned()
}

#[test]
fn test_audition_when_the_selected_pads_sound_is_on_no_other_pad_returns_ask_find_lend_play() {
    let mut rig = rig_in_sounds_mode("audition-first");
    let id = import_sound(&mut rig, "Kick A", 10);

    let sent = audition(&mut rig, &id);

    let expected = [
        REQUEST_SOUND.to_vec(),
        REQUEST_BEAT.to_vec(),
        lent(&rig, &sound("Kick A", 10)),
        play(&rig, FIRST),
    ]
    .concat();
    assert_eq!(sent, expected);
    assert_eq!(rig.expect("lib_audition").field("pad"), Some(&FIRST.into()));
    assert_eq!(machine_sound(&mut rig), sound("Kick A", 10));
}

#[test]
fn test_audition_when_the_pad_is_already_borrowed_returns_ask_lend_play_without_the_beat() {
    let mut rig = rig_in_sounds_mode("audition-again");
    let a = import_sound(&mut rig, "Kick A", 10);
    let b = import_sound(&mut rig, "Snare B", 20);
    audition(&mut rig, &a);

    let sent = audition(&mut rig, &b);

    let expected = [
        REQUEST_SOUND.to_vec(),
        lent(&rig, &sound("Snare B", 20)),
        play(&rig, FIRST),
    ]
    .concat();
    assert_eq!(sent, expected);
}

#[test]
fn test_audition_when_other_pads_hold_the_selected_pads_sound_returns_the_pad_whose_record_changed()
{
    let mut rig = rig_in_sounds_mode("audition-twins");
    let id = import_sound(&mut rig, "Kick A", 10);
    select(&rig, TWIN);
    let own = machine_sound(&mut rig);
    assert_eq!(
        pad_sound(&mut rig, TWIN + 8),
        own,
        "the fake's beat has twins"
    );

    let sent = audition(&mut rig, &id);

    let expected = [
        REQUEST_SOUND.to_vec(),
        REQUEST_BEAT.to_vec(),
        lent(&rig, &sound("Kick A", 10)),
        REQUEST_BEAT.to_vec(),
        play(&rig, TWIN),
    ]
    .concat();
    assert_eq!(sent, expected);
    assert_eq!(rig.expect("lib_audition").field("pad"), Some(&TWIN.into()));
    end(&mut rig);
    assert_eq!(pad_sound(&mut rig, TWIN), own);
}

#[test]
fn test_audition_when_the_sound_is_the_one_twin_pads_hold_returns_precondition_and_lends_nothing() {
    let mut rig = rig_in_sounds_mode("audition-same");
    select(&rig, TWIN);
    let own = machine_sound(&mut rig);
    let file = encode_file("Twin", &own).expect("encodes");
    lib(
        &mut rig,
        LibCommand::Import {
            name: "Twin.syx".into(),
            data: file,
        },
    );
    rig.events();
    let (items, _) = rig.machine.library().list(Kind::Sounds).expect("lists");
    let id = items[0].id.clone();

    let sent = audition(&mut rig, &id);

    assert_eq!(code(&mut rig), Some("precondition".into()));
    assert_eq!(
        sent,
        [REQUEST_SOUND.to_vec(), REQUEST_BEAT.to_vec()].concat()
    );
    assert!(rig.machine.audition.is_none());
}

#[test]
fn test_audition_end_when_the_pad_is_still_selected_returns_its_own_sound_put_back_by_a_60() {
    let mut rig = rig_in_sounds_mode("audition-end");
    let own = machine_sound(&mut rig);
    let id = import_sound(&mut rig, "Kick A", 10);
    audition(&mut rig, &id);
    rig.events();

    let sent = end(&mut rig);

    assert_eq!(sent, [REQUEST_SOUND.to_vec(), lent(&rig, &own)].concat());
    assert_eq!(
        rig.expect("lib_audition_end").field("pad"),
        Some(&FIRST.into())
    );
    assert_eq!(machine_sound(&mut rig), own);
    assert!(end(&mut rig).is_empty(), "nothing borrowed, nothing sent");
}

#[test]
fn test_audition_end_when_another_pad_was_selected_returns_the_sound_put_back_through_the_beat() {
    let mut rig = rig_in_sounds_mode("audition-end-moved");
    let own = machine_sound(&mut rig);
    let other = pad_sound(&mut rig, 5);
    let id = import_sound(&mut rig, "Kick A", 10);
    audition(&mut rig, &id);
    select(&rig, 5);

    let sent = end(&mut rig);

    let asks = [REQUEST_SOUND.to_vec(), REQUEST_BEAT.to_vec()].concat();
    assert_eq!(sent[..asks.len()], asks[..]);
    assert_eq!(
        sent[asks.len()..asks.len() + 4],
        [0xF0, 0x01, 0x28, 0x5F],
        "then a beat"
    );
    assert_eq!(pad_sound(&mut rig, FIRST), own);
    assert_eq!(
        pad_sound(&mut rig, 5),
        other,
        "the newly selected pad is not touched"
    );
    assert_eq!(machine_sound(&mut rig), other);
}

#[test]
fn test_audition_end_when_the_user_changed_the_borrowed_pad_since_returns_it_left_alone() {
    let mut rig = rig_in_sounds_mode("audition-end-theirs");
    let id = import_sound(&mut rig, "Kick A", 10);
    audition(&mut rig, &id);
    let theirs = sound("Their edit", 30);
    rig.transport()
        .send(&encode_current(&theirs))
        .expect("the fake takes it");
    select(&rig, 5);

    let sent = end(&mut rig);

    assert_eq!(
        sent,
        [REQUEST_SOUND.to_vec(), REQUEST_BEAT.to_vec()].concat()
    );
    assert_eq!(pad_sound(&mut rig, FIRST), theirs);
}

#[test]
fn test_audition_when_another_pad_was_selected_returns_the_first_pad_restored_and_the_new_one_borrowed(
) {
    let mut rig = rig_in_sounds_mode("audition-moved");
    let own = machine_sound(&mut rig);
    let a = import_sound(&mut rig, "Kick A", 10);
    let b = import_sound(&mut rig, "Snare B", 20);
    audition(&mut rig, &a);
    select(&rig, 5);
    let other = pad_sound(&mut rig, 5);
    rig.events();

    let sent = audition(&mut rig, &b);

    // Pad 5 has twins in the fake's beat: the beat is asked again after the lend.
    let tail = [
        lent(&rig, &sound("Snare B", 20)),
        REQUEST_BEAT.to_vec(),
        play(&rig, 5),
    ]
    .concat();
    assert_eq!(sent[sent.len() - tail.len()..], tail[..]);
    let events = rig.events();
    let pad_of = |name: &str| {
        events
            .iter()
            .find(|e| e.name == name)
            .and_then(|e| e.field("pad").cloned())
    };
    assert_eq!(pad_of("lib_audition_end"), Some(FIRST.into()));
    assert_eq!(pad_of("lib_audition"), Some(5usize.into()));
    assert_eq!(pad_sound(&mut rig, FIRST), own);
    assert_eq!(pad_sound(&mut rig, 5), sound("Snare B", 20));
    end(&mut rig);
    assert_eq!(pad_sound(&mut rig, 5), other);
}

#[test]
fn test_audition_when_the_pad_function_is_unknown_or_not_16_sounds_returns_precondition_and_sends_nothing(
) {
    let mut unknown = TestRig::connected("audition-mode-unknown");
    let id = import_sound(&mut unknown, "Kick A", 10);

    let sent = audition(&mut unknown, &id);

    assert_eq!(code(&mut unknown), Some("precondition".into()));
    assert!(sent.is_empty());

    let mut beats = rig_in_sounds_mode("audition-mode-beats");
    let id = import_sound(&mut beats, "Kick A", 10);
    beats.machine.handle(Command::Key {
        down: true,
        code: 25,
    });
    beats.machine.poll_incoming();
    beats.events();

    let sent = audition(&mut beats, &id);

    assert_eq!(code(&mut beats), Some("precondition".into()));
    assert!(sent.is_empty());
}

#[test]
fn test_kit_check_when_a_pad_is_borrowed_returns_its_own_sound_put_back_before_the_beat_is_asked() {
    let mut rig = rig_in_sounds_mode("audition-kit");
    let own = machine_sound(&mut rig);
    let id = import_sound(&mut rig, "Kick A", 10);
    audition(&mut rig, &id);
    let mut sounds = vec![None; 32];
    sounds[0] = Some(id);

    let sent = sent_by(&mut rig, |rig| lib(rig, LibCommand::KitCheck { sounds }));

    let expected = [
        REQUEST_SOUND.to_vec(),
        lent(&rig, &own),
        REQUEST_BEAT.to_vec(),
    ]
    .concat();
    assert_eq!(sent, expected);
}

#[test]
fn test_disconnect_when_a_pad_is_borrowed_returns_nothing_borrowed_and_the_pad_function_unknown() {
    let mut rig = rig_in_sounds_mode("audition-disconnect");
    let id = import_sound(&mut rig, "Kick A", 10);
    audition(&mut rig, &id);

    rig.machine.handle(Command::Disconnect);

    assert!(rig.machine.audition.is_none());
    assert_eq!(rig.machine.pad_mode, None);
}
