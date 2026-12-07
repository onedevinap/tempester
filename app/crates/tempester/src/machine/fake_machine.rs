//! A scripted Tempest for demos and tests (`TEMPESTER_FAKE_MIDI=1`): answers the identity request, `40` with a
//! `60` sound, `41` with a `5F` beat, `42` with a whole project (`5E` + 16 x `5C`), all synthetic, and keeps the sound or beat it is sent, so that a restore
//! can be seen. With its remote panel (Tempester 1.6.0.0, `fake_panel`) it also answers keys and LED requests, reports
//! its Pad Function mode (n°40) and answers the version request (n°39) with 1.6.7.0, so that every control of the app is on
//! (it keeps the 32 pad channels of n°58 in its panel). As a 1.6.7.0 it follows that answer with the Voice versions
//! (n°64, message `45`): six chips on Tempester Voice 1.5.1.0 unless the test gives other words (`FakeOs`).
//! A Main or Voice update sent to it (`71`, `72`) is accepted and ignored: nothing real is ever sent.
//! A project sent to it (`5E`, then `5C n`) is stored and answered by request `42` (beats not sent keep their content,
//! as on the machine); with the n°28 defect switched on it reads the Play Lists like the stock OS (`shifted_lists`).
//! Request `44` is answered with the eight synthetic messages of the full backup in the wire format of 1.6.6.0
//! (`full_backup::synthetic`), its `76` holding the pad channels of its panel.
//! Its folders (`fake_folders`) keep the sound, beat and project files it is sent; as a 1.7.1.0 or later it lists
//! them, sends them back by name and counts them; as a 1.7.2.0 or later it deletes one of them by request (`48`,
//! refused with `05` while its Receiving screen is up, as on the machine).
//! `debug_send` plays the Debug-menu OS sends, one of them as a constant (as seen on the real machine).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::fake_folders::{stored_status, FakeFolders};
use super::fake_panel::FakePanel;
use tempest_midi::message::Message;
use tempest_midi::{FakeTransport, StreamParser};
use tempest_proto::beat::{self, PADS};
use tempest_proto::beat_sequence::{synthetic_sequence_beat, BeatEvent};
use tempest_proto::full_backup::{self, REQUEST_FULL_BACKUP};
use tempest_proto::identity::{
    voice_versions_reply, TempesterVersion, IDENTITY_REQUEST, VERSION_REQUEST, VOICE_CHIPS,
    VOICE_WORD_TEMPESTER_1510,
};
use tempest_proto::machine_files::{self, CMD_DELETE_REQUEST};
use tempest_proto::mixer_report::{report_bytes, MixerItem};
use tempest_proto::os_image::{self, OsId, BLOCK_SIZE};
use tempest_proto::pad_notes::PadNotes;
use tempest_proto::project::{self, Received, BEATS};
use tempest_proto::remote;
use tempest_proto::sound::Sound;
use tempest_proto::sound_message::{
    self, SoundMessage, REQUEST_BEAT, REQUEST_PROJECT, REQUEST_SOUND,
};

const IDENTITY_REPLY: [u8; 14] = [
    0xF0, 0x7E, 0x7F, 0x06, 0x02, 0x01, 0x28, 0x01, 0x00, 0x00, 0x15, 0x02, 0x7F, 0xF7,
];

/// The OS the scripted machine plays: what it announces to the version request (n°39) and, from 1.6.7.0 (n°64), the
/// version word of each Voice chip (`None`: it sends no `45`, like a Main without n°64).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FakeOs {
    pub announced: TempesterVersion,
    pub voice_words: Option<[u16; VOICE_CHIPS]>,
}

impl Default for FakeOs {
    /// Tempester 1.6.7.0, the first release that reports the Voice chips (n°64), with the six chips on Tempester Voice
    /// 1.5.1.0 (word `0x16`).
    fn default() -> Self {
        Self {
            announced: TempesterVersion([1, 6, 7, 0]),
            voice_words: Some([VOICE_WORD_TEMPESTER_1510; VOICE_CHIPS]),
        }
    }
}

impl FakeOs {
    /// From Tempester 1.7.1.0 (n°76, n°78, n°79): a status after a stored file, folder listings, files by name.
    fn answers_files(&self) -> bool {
        self.announced.0 >= [1, 7, 1, 0]
    }

    /// From Tempester 1.7.2.0 (n°85): one file of a user folder deleted by request.
    fn deletes_files(&self) -> bool {
        self.announced.0 >= [1, 7, 2, 0]
    }

    /// What the machine answers to the version request: the `43` reply, then the `45` when it has Voice versions.
    fn version_answers(&self) -> Vec<Vec<u8>> {
        let mut out: Vec<Vec<u8>> = self.announced.reply().into_iter().collect();
        if let Some(words) = &self.voice_words {
            out.push(voice_versions_reply(words));
        }
        out
    }
}

/// The project in the machine's RAM: its decoded `5E` data and the decoded data of each of the 16 beats.
struct StoredProject {
    header: Vec<u8>,
    beats: Vec<Vec<u8>>,
}

impl StoredProject {
    fn synthetic() -> Self {
        let mut stored = Self {
            header: Vec::new(),
            beats: vec![Vec::new(); BEATS],
        };
        for message in project_messages() {
            // The synthetic messages are built here and always decode: a failure is a bug of the fake itself.
            if let Ok(Some(received)) = project::decode_received(&message) {
                stored.keep(received, false);
            }
        }
        stored
    }

    fn keep(&mut self, received: Received, defect: bool) {
        match received {
            Received::Header(data) if defect => self.header = shifted_lists(&data),
            Received::Header(data) => self.header = data,
            Received::Beat { index, data } => self.beats[usize::from(index)] = data,
        }
    }

    /// What request `42` answers: the `5E`, then every beat, in the machine's own (flushed) layout.
    fn messages(&self) -> Vec<Vec<u8>> {
        let mut out = vec![project::header_data_message(&self.header)];
        out.extend(
            self.beats
                .iter()
                .enumerate()
                .map(|(index, data)| project::beat_message(index as u8, data)),
        );
        out
    }
}

const EMPTY_LIST_WORD: u16 = 0xFEFE;
/// Words of a header before the Play Lists: 44 parameters and the Play List version.
const WORDS_BEFORE_LISTS: usize = 45;
/// Words after the End word of a used list: 10 of name, 100 of steps.
const LIST_BODY: usize = 110;

/// The header data as the stock project receiver leaves it: after a used list it reads one word too many, so
/// every later list starts one word late, and a list read past the data holds zeros (`Docs/analyses/
/// bug-project-receive.md` 1). Only meaningful for parameters version 4 or later, the ones with Play Lists.
pub(crate) fn shifted_lists(data: &[u8]) -> Vec<u8> {
    let words: Vec<u16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_be_bytes(*pair))
        .collect();
    if words.first().is_none_or(|version| *version < 4) {
        return data.to_vec();
    }
    let word = |at: usize| words.get(at).copied().unwrap_or(0);
    let mut out = words[..WORDS_BEFORE_LISTS.min(words.len())].to_vec();
    let mut at = WORDS_BEFORE_LISTS;
    for _ in 0..project::PLAY_LISTS {
        if word(at) == EMPTY_LIST_WORD {
            out.push(EMPTY_LIST_WORD);
            at += 1;
        } else {
            out.extend((0..=LIST_BODY).map(|k| word(at + k)));
            at += LIST_BODY + 2;
        }
    }
    out.iter().flat_map(|w| w.to_be_bytes()).collect()
}

struct State {
    parser: StreamParser,
    sound: Sound,
    /// The pad whose sound is the current sound. As on the machine, a note plays a pad and does not select it.
    selected_pad: usize,
    /// On the Receiving screen (`swallowed_while_receiving`).
    receiving: bool,
    beat: Vec<u8>,
    project: StoredProject,
    /// The n°28 defect: Play Lists of a received project are read one word late after a used list.
    project_defect: Arc<AtomicBool>,
    /// `None`: a machine without the remote panel (original OS, or a Tempester before 1.6.0.0).
    panel: Option<FakePanel>,
    os: FakeOs,
    /// The folders a `63`, `62` or `61` fills (answered from 1.7.1.0: `fake_folders`).
    folders: FakeFolders,
    /// What a test asked the next delete requests to meet (`FAKE_DELETE`).
    delete: DeleteMood,
}

/// How the scripted machine takes a delete request it would otherwise serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeleteMood {
    /// As the machine at rest.
    Serves,
    /// Answers this code and removes nothing (`05`: the sequencer plays; `04`: its file system fails).
    Answers(u8),
    /// Says nothing and removes nothing, as a machine that is busy or whose cable is out.
    Silent,
}

/// The manufacturer id of the fake's own messages (non-commercial) and its commands.
const FAKE_ID: u8 = 0x7D;
const FAKE_SELECT_PAD: u8 = 0x01;
const FAKE_DELETE: u8 = 0x02;
/// The value of `FAKE_DELETE` for a machine that does not answer; 0 is the machine at rest, any other value the
/// code it answers.
const FAKE_DELETE_SILENT: u8 = 0x7F;

fn initial_sound() -> Sound {
    let mut sound = Sound::with_defaults();
    // Values inside the table maxima, so a failure here is a bug in the fake itself.
    for (index, value) in [(34, 96), (35, 40), (73, 59), (6, 43)] {
        let _ = sound.set(index, value);
    }
    let _ = sound.set_name("Fake Kick");
    sound
}

/// A fake transport whose responder plays the machine; `remote_panel = false` plays one that never answers keys
/// or LED requests (original OS, or a Tempester before 1.6.0.0).
#[cfg(test)]
pub fn scripted(remote_panel: bool) -> Arc<FakeTransport> {
    scripted_with(
        remote_panel,
        Arc::default(),
        PadNotes::default(),
        FakeOs::default(),
    )
}

/// `scripted` with the switch of the n°28 defect, which the caller may flip while the machine runs, the machine's
/// own note of each pad and the OS it plays.
pub fn scripted_with(
    remote_panel: bool,
    project_defect: Arc<AtomicBool>,
    pad_notes: PadNotes,
    os: FakeOs,
) -> Arc<FakeTransport> {
    let transport = Arc::new(FakeTransport::new());
    let state = Mutex::new(State {
        parser: StreamParser::new(),
        sound: initial_sound(),
        selected_pad: 0,
        receiving: false,
        beat: fake_beat_dump(),
        project: StoredProject::synthetic(),
        project_defect,
        panel: remote_panel.then(|| FakePanel::with_pad_notes(pad_notes)),
        os,
        folders: FakeFolders::default(),
        delete: DeleteMood::Serves,
    });
    transport.set_responder(Box::new(move |packet| {
        let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
        respond(&mut state, packet)
    }));
    transport
}

/// The fake's current beat, as the real machine sends a `5F`: all its sounds, the flushed last group. Its sequence is
/// real (four measures of 4/4 at 120 BPM, swing 3, 24 events on pads 1-4) so that it exports as a MIDI file.
fn fake_beat_dump() -> Vec<u8> {
    let sounds: [Sound; PADS] = std::array::from_fn(|pad| project_sound(0, pad));
    let assigns = [(0, 1), (1, 2), (2, 3), (3, 4)];
    let events: Vec<BeatEvent> = (0..24u16)
        .map(|k| BeatEvent {
            step: k * 8,
            pad: (k % 4) as u8,
            velocity: 100,
            duration: 3,
            time_shift: 7,
            half_step: false,
        })
        .collect();
    beat::machine_dump(&synthetic_sequence_beat(
        "Fake beat 01",
        &assigns,
        1200,
        3,
        4,
        &events,
        &sounds,
    ))
}

fn respond(state: &mut State, packet: &[u8]) -> Vec<Vec<u8>> {
    let messages = state.parser.push_bytes(packet);
    let mut answers = Vec::new();
    for message in messages {
        match message {
            Message::SysEx(sysex) => answers.extend(answer(state, &sysex)),
            Message::Channel(short) => {
                if swallowed_while_receiving(state, short.status, short.data()) {
                    continue;
                }
                let reply = state
                    .panel
                    .as_mut()
                    .map(|panel| panel.on_channel(short.status, short.data()))
                    .filter(|reply| !reply.is_empty());
                answers.extend(reply);
            }
            _ => {}
        }
    }
    answers
}

/// After a sound or a beat is received the machine stays on its Receiving screen, which drops every note and every
/// control change its main screen decodes (CC 12-27 and 52-59) until a key is pressed (the stock reception screen's state handler, seen on
/// the author's machine on 06/12/2026). The remote keys, the NRPN and the state request are read before that screen.
fn swallowed_while_receiving(state: &mut State, status: u8, data: &[u8]) -> bool {
    if !state.receiving {
        return false;
    }
    match (status & 0xF0, data.first().copied()) {
        (0xB0, Some(remote::CC_KEY_PRESS)) => {
            state.receiving = false;
            false
        }
        (0x80 | 0x90, _) => true,
        (0xB0, Some(controller)) => matches!(controller, 12..=27 | 52..=59),
        _ => false,
    }
}

fn answer(state: &mut State, sysex: &[u8]) -> Vec<Vec<u8>> {
    if sysex == IDENTITY_REQUEST {
        return vec![IDENTITY_REPLY.to_vec()];
    }
    if sysex == VERSION_REQUEST {
        // Only the Tempester with the remote panel knows the request; the others ignore it, as a machine without n°39.
        return state
            .panel
            .as_ref()
            .map(|_| state.os.version_answers())
            .unwrap_or_default();
    }
    if sysex == REQUEST_FULL_BACKUP {
        // Only a Tempester (the one with the remote panel) knows the request; the others ignore it.
        return state
            .panel
            .as_ref()
            .map(|panel| full_backup::synthetic::answer_with(&panel.pad_channels))
            .unwrap_or_default();
    }
    if let [0xF0, FAKE_ID, FAKE_SELECT_PAD, pad, 0xF7] = *sysex {
        if usize::from(pad) < PADS {
            select_pad(state, usize::from(pad));
        }
        return Vec::new();
    }
    if let [0xF0, FAKE_ID, FAKE_DELETE, mood, 0xF7] = *sysex {
        state.delete = match mood {
            0 => DeleteMood::Serves,
            FAKE_DELETE_SILENT => DeleteMood::Silent,
            code => DeleteMood::Answers(code),
        };
        return Vec::new();
    }
    if sysex.get(3) == Some(&CMD_DELETE_REQUEST) && state.os.deletes_files() {
        return delete_answer(state, sysex);
    }
    if sysex == REQUEST_SOUND {
        return vec![sound_message::encode_current(&state.sound)];
    }
    if sysex == REQUEST_BEAT {
        return vec![beat_with_probability(state)];
    }
    if sysex == REQUEST_PROJECT {
        return state.project.messages();
    }
    if let Ok(Some(received)) = project::decode_received(sysex) {
        let defect = state.project_defect.load(Ordering::SeqCst);
        state.project.keep(received, defect);
        return Vec::new();
    }
    // Any OS stores a beat or project file it receives, without a word.
    if state.folders.store_file(sysex) {
        return Vec::new();
    }
    let files = state.os.answers_files();
    if files {
        if let Some(reply) = state.folders.answer(sysex) {
            return vec![reply];
        }
    }
    if let Ok(SoundMessage::File { name, sound }) = sound_message::decode(sysex) {
        let code = state.folders.store(&name, sound);
        return if files {
            vec![stored_status(code)]
        } else {
            Vec::new()
        };
    }
    if let Ok(SoundMessage::Current(sound)) = sound_message::decode(sysex) {
        state.sound = sound;
        state.receiving = true;
    } else if let Ok(summary) = beat::summarize(sysex) {
        state.receiving = true;
        state.beat = sysex.to_vec();
        if let Some(sound) = sound_of(sysex, state.selected_pad) {
            state.sound = sound;
        }
        if let Some(panel) = state.panel.as_mut() {
            panel.probability = summary.play_probability;
        }
    }
    Vec::new()
}

/// The answer to a delete request: the folders' own (the Receiving screen up counts as « not now »), unless a test
/// set another mood; a forced code comes after the machine's checks of the folder and of the name, as its `05`.
fn delete_answer(state: &mut State, sysex: &[u8]) -> Vec<Vec<u8>> {
    match state.delete {
        DeleteMood::Silent => Vec::new(),
        DeleteMood::Serves => vec![state.folders.delete(sysex, state.receiving)],
        DeleteMood::Answers(code) => {
            let checked = state.folders.delete(sysex, true);
            let refused_now = machine_files::status(CMD_DELETE_REQUEST, machine_files::REFUSED_NOW);
            vec![if checked == refused_now {
                machine_files::status(CMD_DELETE_REQUEST, code)
            } else {
                checked
            }]
        }
    }
}

/// The current beat as the machine holds it, in its layout: the current sound is the selected pad's (a `60` lands
/// there and a `41` shows it, as on the author's machine, 06/12/2026), with the play probabilities CC 14 set (n°36
/// keeps them in the beat).
fn beat_with_probability(state: &State) -> Vec<u8> {
    let message = &state.beat;
    held_beat(state)
        .and_then(|data| match &state.panel {
            Some(panel) => beat::with_play_probability(&data, &panel.probability),
            None => Ok(data),
        })
        .map(|data| beat::machine_dump(&data))
        .unwrap_or_else(|_| message.clone())
}

/// The unpacked beat with the current sound in the selected pad.
fn held_beat(state: &State) -> Result<Vec<u8>, beat::BeatError> {
    let mut sounds: [Option<Sound>; PADS] = std::array::from_fn(|_| None);
    sounds[state.selected_pad] = Some(state.sound.clone());
    let message = &state.beat;
    beat::read_body(&message[4..message.len() - 1])
        .and_then(|data| beat::with_sounds(&data, &sounds))
}

/// The sound of pad `pad` in a beat message, if the beat reads.
fn sound_of(message: &[u8], pad: usize) -> Option<Sound> {
    let data = beat::read_body(message.get(4..message.len().checked_sub(1)?)?).ok()?;
    beat::read_unpacked(&data).ok()?.sounds[pad].clone()
}

/// What a test sends for « the user selects pad `pad` on the panel » (no MIDI message does it on the machine): a
/// SysEx of the non-commercial id `7D`, which the fake alone understands.
#[cfg(test)]
pub fn select_pad_message(pad: u8) -> [u8; 5] {
    [0xF0, FAKE_ID, FAKE_SELECT_PAD, pad, 0xF7]
}

/// What a test sends to set how the next delete requests are taken (`DeleteMood`): `Some(code)` for a machine that
/// answers that code (0: at rest again), `None` for one that does not answer.
#[cfg(test)]
pub fn delete_mood_message(code: Option<u8>) -> [u8; 5] {
    [
        0xF0,
        FAKE_ID,
        FAKE_DELETE,
        code.unwrap_or(FAKE_DELETE_SILENT),
        0xF7,
    ]
}

/// The pad left keeps the sound it had; the pad `pad` gives the current sound.
fn select_pad(state: &mut State, pad: usize) {
    if let Ok(data) = held_beat(state) {
        state.beat = beat::machine_dump(&data);
    }
    state.selected_pad = pad;
    if let Some(sound) = sound_of(&state.beat, pad) {
        state.sound = sound;
    }
}

/// Moves of the machine's own controls, as Tempester 1.6.3.0 reports them on Remote Pad OUT (channel 2 here): FX ribbon
/// 1 touched at 96 then released (n°31), LP Freq beat-wide at 151 (n°29: MSB 75, LSB 0x40), then three mixer reports (n°38).
pub fn perform_moves(transport: &FakeTransport) {
    transport.push_incoming(&[
        0xB1, 0x6C, 96, 0xB1, 0x6E, 0, 0xB1, 0x16, 75, 0xB1, 0x36, 0x40,
    ]);
    // n°38: the selected pad's Level moved to 72, the tempo to 121.5 and the Distort knob to its upper half.
    for (item, value) in [
        (MixerItem::Level, 72),
        (MixerItem::Tempo, 1215),
        (MixerItem::Distort, 200),
    ] {
        if let Ok(bytes) = report_bytes(1, item, value) {
            transport.push_incoming(&bytes);
        }
    }
}

/// The sound of pad `pad` in beat `beat` of the synthetic project: eight kinds, three variants across the beats, so
/// that the project holds 24 different sounds out of 512 and a library import has duplicates to leave out.
fn project_sound(beat: usize, pad: usize) -> Sound {
    let mut sound = Sound::with_defaults();
    // Values inside the table maxima, so a failure here is a bug in the fake itself.
    let _ = sound.set(34, ((pad % 8) * 10 + beat % 3) as u16);
    let _ = sound.set_name(&format!("Fake {} v{}", pad % 8 + 1, beat % 3 + 1));
    sound
}

/// What the machine's menu Send Project sends: `5E`, then `5C 0` to `5C 15` (`refs/firmware-main.md` 9.6).
pub fn project_messages() -> Vec<Vec<u8>> {
    let mut messages = vec![project::header_message(1)];
    messages.extend((0..BEATS).map(|beat| {
        let sounds: [Sound; PADS] = std::array::from_fn(|pad| project_sound(beat, pad));
        let name = format!("Fake beat {:02}", beat + 1);
        let data = beat::synthetic_beat_data(&name, &[(0, 1), (1, 2), (2, 3), (3, 4)], 24, &sounds);
        project::beat_message(beat as u8, &data)
    }));
    messages
}

/// Beats (from 0) the fake machine leaves out of a partial project: a gap and a missing last beat.
pub const PARTIAL_ABSENT: [u8; 3] = [1, 4, 15];

/// Send Project as the machine sends it when some beats are not marked present: `project_messages` without the
/// beats of `absent`.
pub fn project_messages_without(absent: &[u8]) -> Vec<Vec<u8>> {
    project_messages()
        .into_iter()
        .enumerate()
        .filter(|(at, _)| *at == 0 || !absent.contains(&(*at as u8 - 1)))
        .map(|(_, message)| message)
        .collect()
}

/// Plays a Send Project with absent beats (`PARTIAL_ABSENT`) to whoever listens on the fake transport.
pub fn project_send_partial(transport: &FakeTransport) {
    for message in project_messages_without(&PARTIAL_ABSENT) {
        transport.push_incoming(&message);
    }
}

/// Plays the menu's Send Project to whoever listens on the fake transport.
pub fn project_send(transport: &FakeTransport) {
    for message in project_messages() {
        transport.push_incoming(&message);
    }
}

/// A patterned image (never constant) for the chip.
fn patterned_image(id: OsId) -> Vec<u8> {
    (0..id.blocks() * BLOCK_SIZE)
        .map(|i| (i.wrapping_mul(7) ^ (i / BLOCK_SIZE)) as u8)
        .collect()
}

/// The three OS messages of the Debug menu as the machine would send them: Main and Panel real-looking, Voice
/// constant 0xFF.
pub fn debug_send_messages() -> Vec<Vec<u8>> {
    let voice = vec![0xFF; OsId::Voice.blocks() * BLOCK_SIZE];
    [
        (OsId::Main, patterned_image(OsId::Main)),
        (OsId::Voice, voice),
        (OsId::Panel, patterned_image(OsId::Panel)),
    ]
    .iter()
    .filter_map(|(id, image)| os_image::encode(*id, image).ok())
    .collect()
}

/// Plays the Debug-menu sends to whoever listens on the fake transport.
pub fn debug_send(transport: &FakeTransport) {
    for message in debug_send_messages() {
        transport.push_incoming(&message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempest_midi::Transport;

    fn ask(transport: &FakeTransport, request: &[u8]) -> Vec<u8> {
        let got = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&got);
        transport.set_receiver(Some(Box::new(move |bytes| {
            sink.lock().unwrap().extend_from_slice(bytes);
        })));
        transport.send(request).unwrap();
        let answer = got.lock().unwrap().clone();
        answer
    }

    #[test]
    fn test_scripted_when_a_sound_was_received_returns_notes_swallowed_until_a_key_is_pressed() {
        let transport = scripted(true);
        ask(&transport, &[0xB0, remote::CC_STATE_REQUEST, 1]);
        let note = [0x90, PadNotes::default().note(1).expect("pad 2"), 100];
        let played = ask(&transport, &note);
        assert!(!played.is_empty(), "the pad LED answers a note");

        ask(&transport, &sound_message::encode_current(&initial_sound()));
        assert!(
            ask(&transport, &note).is_empty(),
            "Receiving: the note is dropped"
        );
        assert!(
            ask(&transport, &[0xB0, 14, 50]).is_empty() && ask(&transport, &note).is_empty(),
            "and stays dropped after a control change"
        );

        ask(
            &transport,
            &[
                0xB0,
                remote::CC_KEY_PRESS,
                28,
                0xB0,
                remote::CC_KEY_RELEASE,
                28,
            ],
        );
        assert_eq!(
            ask(&transport, &note),
            played,
            "a key leaves the Receiving screen"
        );
    }

    #[test]
    fn test_scripted_when_identity_requested_returns_a_tempester_identity() {
        let reply = ask(&scripted(true), &IDENTITY_REQUEST);

        let identity = tempest_proto::identity::parse(&reply).unwrap();
        assert_eq!(identity.version, 0x7F2);
    }

    fn scripted_os(os: FakeOs) -> Arc<FakeTransport> {
        scripted_with(true, Arc::default(), PadNotes::default(), os)
    }

    #[test]
    fn test_scripted_when_version_requested_returns_1_6_7_0_then_six_tempester_voices_only_with_the_remote_panel(
    ) {
        let reply = ask(&scripted(true), &VERSION_REQUEST);
        let silent = ask(&scripted(false), &VERSION_REQUEST);

        assert_eq!(reply.len(), 13 + 23, "the 43 reply, then the 45 message");
        assert_eq!(
            tempest_proto::identity::parse_version(&reply[..13]),
            Some(TempesterVersion([1, 6, 7, 0]))
        );
        assert_eq!(
            tempest_proto::identity::parse_voice_versions(&reply[13..]),
            Some([0x16; 6])
        );
        assert!(silent.is_empty());
    }

    #[test]
    fn test_scripted_when_one_chip_word_is_set_returns_it_in_the_45_message() {
        let mut words = [0x16; 6];
        words[3] = 0x15;
        let transport = scripted_os(FakeOs {
            announced: TempesterVersion([1, 6, 7, 0]),
            voice_words: Some(words),
        });

        let reply = ask(&transport, &VERSION_REQUEST);

        assert_eq!(
            tempest_proto::identity::parse_voice_versions(&reply[13..]),
            Some(words)
        );
    }

    #[test]
    fn test_scripted_when_the_os_has_no_voice_versions_returns_only_the_43_reply() {
        let transport = scripted_os(FakeOs {
            announced: TempesterVersion([1, 6, 6, 0]),
            voice_words: None,
        });

        let reply = ask(&transport, &VERSION_REQUEST);

        assert_eq!(reply.len(), 13);
        assert_eq!(
            tempest_proto::identity::parse_version(&reply),
            Some(TempesterVersion([1, 6, 6, 0]))
        );
    }

    #[test]
    fn test_scripted_when_a_voice_update_72_is_sent_returns_no_answer_and_keeps_answering() {
        let transport = scripted(true);
        let update = os_image::encode(OsId::Voice, &vec![0u8; OsId::Voice.blocks() * BLOCK_SIZE])
            .expect("a Voice file");

        let answer = ask(&transport, &update);

        assert!(answer.is_empty(), "an update is taken, nothing comes back");
        assert!(!ask(&transport, &IDENTITY_REQUEST).is_empty());
    }

    #[test]
    fn test_scripted_when_sound_requested_returns_the_fake_kick() {
        let reply = ask(&scripted(true), &REQUEST_SOUND);

        match sound_message::decode(&reply).unwrap() {
            SoundMessage::Current(sound) => {
                assert_eq!(sound.name(), "Fake Kick");
                assert_eq!(sound.get(34).unwrap(), 96);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn test_scripted_when_beat_requested_returns_a_valid_beat_dump() {
        let reply = ask(&scripted(true), &REQUEST_BEAT);

        let summary = beat::summarize(&reply).unwrap();
        assert_eq!(
            (summary.name.as_str(), summary.events),
            ("Fake beat 01", 24)
        );
    }

    #[test]
    fn test_scripted_when_sound_sent_in_two_packets_then_requested_returns_the_new_sound() {
        let transport = scripted(true);
        let mut sound = Sound::with_defaults();
        sound.set(34, 7).unwrap();
        let message = sound_message::encode_current(&sound);

        transport.send(&message[..100]).unwrap();
        transport.send(&message[100..]).unwrap();
        let reply = ask(&transport, &REQUEST_SOUND);

        assert!(matches!(
            sound_message::decode(&reply),
            Ok(SoundMessage::Current(got)) if got.get(34).unwrap() == 7
        ));
    }

    #[test]
    fn test_scripted_when_project_requested_returns_a_complete_checked_project() {
        let transport = scripted(true);
        let got = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&got);
        transport.set_receiver(Some(Box::new(move |bytes| {
            sink.lock().unwrap().extend_from_slice(bytes);
        })));

        transport.send(&REQUEST_PROJECT).unwrap();

        let heard = got.lock().unwrap().clone();
        let mut parser = StreamParser::new();
        let mut assembler = project::ProjectAssembler::new();
        for message in parser.push_bytes(&heard) {
            if let Message::SysEx(sysex) = message {
                assembler.accept(&sysex).unwrap();
            }
        }
        let project = assembler.finish().unwrap();
        assert_eq!(project.beats[15].dump.summary.name, "Fake beat 16");
    }

    #[test]
    fn test_project_messages_when_built_return_24_different_sounds_over_512_pads() {
        let mut assembler = project::ProjectAssembler::new();
        for message in project_messages() {
            assembler.accept(&message).unwrap();
        }
        let project = assembler.finish().unwrap();

        let distinct: std::collections::HashSet<_> = project
            .beats
            .iter()
            .flat_map(|b| b.dump.sounds.iter().flatten().map(|s| *s.bytes()))
            .collect();

        assert_eq!(distinct.len(), 24);
    }

    #[test]
    fn test_scripted_when_unknown_request_returns_silence() {
        assert!(ask(&scripted(true), &[0xF0, 0x01, 0x28, 0x5D, 0xF7]).is_empty());
    }

    #[test]
    fn test_debug_send_messages_when_decoded_returns_main_voice_panel_with_voice_constant() {
        let messages = debug_send_messages();

        let images: Vec<_> = messages
            .iter()
            .map(|m| os_image::decode(m).unwrap())
            .collect();

        let ids: Vec<OsId> = images.iter().map(|i| i.id).collect();
        assert_eq!(ids, vec![OsId::Main, OsId::Voice, OsId::Panel]);
        assert!(images[1].image.iter().all(|b| *b == 0xFF));
        assert!(!images[0].image.iter().all(|b| *b == images[0].image[0]));
    }
}
