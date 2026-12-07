//! Kit builder audition: hear a sound of the library on the machine before choosing it. The machine has no place
//! to play a sound from but a pad of its current beat, so the sound is lent to the pad selected on the machine: its
//! own sound is asked (`40`) and kept, the library's sound goes in as the current sound (`60`), and the pad's note
//! plays it. `lib_audition_end` puts the pad's own sound back. Nothing is written to the machine's flash.
//!
//! Tried on the author's machine (Tempester OS 1.7.1.0, USB, 06/12/2026):
//! - no MIDI message selects a pad: a note on Remote Pad IN plays its pad and leaves the selection where it was. So
//!   the app borrows the pad the user selected, and must find which one it is to play it;
//! - the beat dump (`41`) holds the current sound in the selected pad's record, byte for byte, and shows a `60` at
//!   once: the selected pad is the one whose record is the current sound. When several pads hold that same sound,
//!   the lent sound tells them apart (the record that changed);
//! - a `60` is read back identical by a `40`;
//! - after a `60` (or a `5F`) the machine stays on its « Receiving » screen, which swallows every note and control
//!   change until a key is pressed (the stock reception screen's state handler): the pad would not play. The remote key « Pads »
//!   (n°21) leaves that screen, and a note sent right behind it plays. So each message of this file is followed by
//!   that key, and the machine shows its Pads screen while listening.
//!
//! The user may select another pad at any time, and the next `60` would land there: before each one the current
//! sound is asked again. When it is no longer what the app lent, the borrowed pad is out of a `60`'s reach: its sound
//! goes back through the beat (`41`, that one record replaced, `5F`, as the kit builder writes), and the newly
//! selected pad is borrowed instead.

use tempest_proto::beat::{self, PADS};
use tempest_proto::remote;
use tempest_proto::sound::Sound;
use tempest_proto::sound_message::{self, SoundMessage};

use super::midi_export::beat_data;
use super::Machine;
use crate::command::Kind;
use crate::error::AppError;
use crate::event::Event;

/// The Pad Function where a note is known to play its pad's sound (n°40 reports the mode).
const PAD_FUNCTION_SOUNDS: u8 = 2;
const LISTEN_VELOCITY: u8 = 100;
/// The panel key « Pads » (`refs/panel_keys.tsv`): it leaves the Receiving screen for the pad screen.
const KEY_PADS: u8 = 28;
const NEEDS_SOUNDS_MODE: &str = "set Pad Function to 16 Sounds on the Tempest (the app must see it: Tempester OS 1.6.4.0 or later, Remote Pad OUT on)";
const SAME_SOUND: &str =
    "the selected pad already holds this sound, as other pads do: tap the pad to hear it";

/// The pad that holds a library sound for listening.
pub(super) struct Audition {
    pad: usize,
    /// The pad's own sound, to put back.
    kept: Sound,
    /// What the app put in the pad last.
    lent: Sound,
}

fn invalid(error: beat::BeatError) -> AppError {
    AppError::Invalid(format!("not a beat dump: {error}"))
}

fn holding(sounds: &[Option<Sound>; PADS], sound: &Sound) -> Vec<usize> {
    (0..PADS)
        .filter(|pad| sounds[*pad].as_ref() == Some(sound))
        .collect()
}

impl Machine {
    fn library_sound(&self, id: &str) -> Result<Sound, AppError> {
        let (_, bytes) = self.item_bytes(Kind::Sounds, id)?;
        match sound_message::decode(&bytes) {
            Ok(SoundMessage::File { sound, .. } | SoundMessage::Current(sound)) => Ok(sound),
            Err(e) => Err(AppError::Invalid(format!("not a sound file: {e}"))),
        }
    }

    /// Sends a sound or a beat, then leaves the Receiving screen it puts the machine on.
    fn send_and_leave(&mut self, message: &[u8]) -> Result<(), AppError> {
        self.send_sysex_aside("audition", message)?;
        let channel = self.channel_index();
        let key = |down| {
            remote::key(channel, down, KEY_PADS).map_err(|e| AppError::Invalid(e.to_string()))
        };
        let bytes = [key(true)?, key(false)?].concat();
        self.send_bytes(&bytes)
    }

    fn lend(&mut self, sound: &Sound) -> Result<(), AppError> {
        self.send_and_leave(&sound_message::encode_current(sound))
    }

    /// The machine's current beat, unpacked, and the sound of each pad.
    fn beat_sounds(&mut self) -> Result<(Vec<u8>, [Option<Sound>; PADS]), AppError> {
        let data = beat_data(&self.query_beat()?.message)?;
        let sounds = beat::read_unpacked(&data).map_err(invalid)?.sounds;
        Ok((data, sounds))
    }

    /// Borrows the selected pad, whose sound is `current`, and lends it `sound`.
    fn borrow_selected(&mut self, current: Sound, sound: &Sound) -> Result<(), AppError> {
        let (_, before) = self.beat_sounds()?;
        let candidates = holding(&before, &current);
        let pad = match candidates[..] {
            [] => {
                return Err(AppError::Invalid(
                    "the Tempest's beat does not hold its current sound".into(),
                ))
            }
            [pad] => {
                self.lend(sound)?;
                pad
            }
            _ if *sound == current => return Err(AppError::Precondition(SAME_SOUND)),
            _ => {
                self.lend(sound)?;
                let (_, after) = self.beat_sounds()?;
                let changed: Vec<usize> = candidates
                    .iter()
                    .copied()
                    .filter(|pad| after[*pad].as_ref() == Some(sound))
                    .collect();
                let [pad] = changed[..] else {
                    self.lend(&current)?;
                    return Err(AppError::Invalid(
                        "cannot tell which pad is selected on the Tempest".into(),
                    ));
                };
                pad
            }
        };
        self.audition = Some(Audition {
            pad,
            kept: current,
            lent: sound.clone(),
        });
        Ok(())
    }

    /// Puts `audition`'s sound back in a pad that is no longer the selected one, unless the pad no longer holds what
    /// the app lent (the user changed it since: it is theirs).
    fn give_back_in_beat(&mut self, audition: &Audition) -> Result<(), AppError> {
        let (data, sounds) = self.beat_sounds()?;
        if sounds[audition.pad].as_ref() != Some(&audition.lent) {
            return Ok(());
        }
        let mut own: [Option<Sound>; PADS] = std::array::from_fn(|_| None);
        own[audition.pad] = Some(audition.kept.clone());
        let restored = beat::with_sounds(&data, &own).map_err(invalid)?;
        self.send_and_leave(&beat::standard_dump(&restored))
    }

    fn give_back(&mut self, audition: &Audition) -> Result<(), AppError> {
        if self.query_sound()? == audition.lent {
            self.lend(&audition.kept)
        } else {
            self.give_back_in_beat(audition)
        }
    }

    /// Plays the library sound `id` on the pad selected on the machine.
    pub(super) fn audition(&mut self, id: &str) -> Result<(), AppError> {
        self.idle_session()?;
        if self.pad_mode != Some(PAD_FUNCTION_SOUNDS) {
            return Err(AppError::Precondition(NEEDS_SOUNDS_MODE));
        }
        let sound = self.library_sound(id)?;
        let mut current = self.query_sound()?;
        if self.audition.as_ref().is_some_and(|a| a.lent != current) {
            self.audition_end()?;
            current = self.query_sound()?;
        }
        match self.audition {
            Some(_) => {
                self.lend(&sound)?;
                if let Some(audition) = self.audition.as_mut() {
                    audition.lent = sound;
                }
            }
            None => self.borrow_selected(current, &sound)?,
        }
        let pad = self.audition.as_ref().map_or(0, |a| a.pad);
        let channel = self.channel_index();
        let note = self.pad_note(pad as u8)?;
        self.send_bytes(&[
            0x90 | channel,
            note,
            LISTEN_VELOCITY,
            0x80 | channel,
            note,
            0,
        ])?;
        self.emit(Event::new("lib_audition").with("id", id).with("pad", pad));
        Ok(())
    }

    /// Puts the borrowed pad's own sound back, if a pad is borrowed. On a failure the pad stays borrowed, to try again.
    pub(super) fn audition_end(&mut self) -> Result<(), AppError> {
        let Some(audition) = self.audition.take() else {
            return Ok(());
        };
        match self.give_back(&audition) {
            Ok(()) => {
                self.emit(Event::new("lib_audition_end").with("pad", audition.pad));
                Ok(())
            }
            Err(error) => {
                self.audition = Some(audition);
                Err(error)
            }
        }
    }

    /// The port went away: the pad keeps what it was lent, and the app can no longer put its sound back.
    pub(super) fn forget_audition(&mut self) {
        self.audition = None;
        self.pad_mode = None;
    }
}

#[cfg(test)]
mod tests;
