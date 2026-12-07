# Tempester firmware

**In short**

- Tempester OS is the official **Main OS 1.5.0.2** of the DSI Tempest with numbered patches (n°1, n°2a...) applied.
- **Tempester Voice** does the same for the official **Voice OS 1.5** of the six sound chips. It is optional, from
  Tempester 1.6.7.0 on.
- The latest releases are **Tempester OS 1.7.3.0** and **Tempester Voice 1.5.1.2**. Install the Main first.
- Every patch is a recipe applied to your own official file, checked by SHA-256.

This page explains each version and each patch: the problem, what changes for you, how it was proved, whether it was
checked on a real machine, and its limits. The new MIDI messages are specified in [MIDI protocol](midi-protocol.md).

- [How a version is made](#how-a-version-is-made)
- [Prerequisites](#prerequisites)
- [Versions](#versions)
- [Everything Tempester OS changes](#everything-tempester-os-changes)
- [Patches](#patches)
- [Tempester Voice](#tempester-voice)
- [How the patches are proved](#how-the-patches-are-proved)
- [Known defects not fixed](#known-defects-not-fixed)

## How a version is made

- The repository holds **no DSI software**. Each patch is a recipe: the flash addresses it changes and the new words,
  written by Tempester contributors. The input file is identified by its SHA-256 and every result by the SHA-256
  recorded in the version's manifest (`versions/<version>.json`); see [building](building.md#rebuilding-a-firmware-version-from-your-own-dsi-file)
  and the [recipe format](patch-recipe-format.md).
- A Tempester OS patch only touches the **Main** chip. Panel and SAM stay those of the official 1.5.0.2 package; the
  six Voice chips keep the official Voice 1.5 unless you also install [Tempester Voice](#tempester-voice), a separate
  update built the same way from the official `Tempest_Voice_1.5.syx`.
- New code lives in flash that the official image leaves empty (erased, `0xFF`). A version is refused at build time if
  two patches overlap, if anything touches the last flash page (`0x9D07F000`, the routine that writes the flash during
  an update), or if the rebuilt `.syx` does not decode back to the image.
- Each version shows its own number in System > *Main OS Version* (numbers DSI never used). The identity answer of
  every Tempester version carries the version word `0x7F2`.

## Prerequisites

Tempester expects the complete official OS 1.5.0.2 set on the machine: Main 1.5.0.2 and the Voice (1.5), Panel (1.3)
and SAM (1.1) files of the same package.

Some patches rely on the other chips:

- the remote panel (n°21, n°22, n°25) uses the Panel chip's key codes and LED commands;
- n°4b and n°17 send words to the Voice chips;
- n°15 reads the Voice and Panel chips;
- n°62, n°63 and n°64 read the Voice chips at power-on and during a full backup.

Step by step: [user manual](user-manual.md#before-you-install-a-tempester-version).

## Versions

Each version contains everything of the one it builds on.

- « Installed » means installed and used on a real Tempest over USB.
- « Verified » adds that the Main OS read back from the machine matched the built image.
- What was checked each time: [testing](testing.md#verified-on-a-real-machine).

The app offers the latest release, the corrections-only one and the way back to DSI. Older releases stay listed here
and in the app's History, to read, not to install. Test versions are built by the verifier only, to prove a patch on
its own.

**Which one?**

- **1.7.3.0** is the latest release, with everything: 1.7.2.0 plus a line of the System menu that shows and
  switches the option « pads listen on their own MIDI channel ».
- **1.7.2.0**: 1.7.1.0 plus MIDI acting again right after a received file, pads that can listen on their own MIDI
  channel (an option) and one file of the machine deleted by request.
- **1.7.1.0**: 1.7.0.0 plus the files on the machine over SysEx (folder
  listings, a file by name, the counts of every folder, a beat by number, a status after a received file).
  1.7.0.0 added the Sound of any beat and pad read or written over SysEx (requests `46` and `47`).
- **1.5.6.0** is the corrections-only release: the bug fixes, the sound and beat requests and NRPN, without the 1.6
  additions.
- For the voice chips, Tempester Voice 1.5.1.2 goes on **after** Main 1.6.9.0 or later
  ([Tempester Voice](#tempester-voice)).

| Version | Builds on | Adds | Status |
|---|---|---|---|
| **1.5.1.0** fixes | official 1.5.0.2 | n°2a, 2b, 2c, 3, 4a, 4b, 5, 6, 7a, 7b, 7c, 8: bug fixes only | installed |
| **1.5.2.0** fixes + requests | 1.5.1.0 | n°1: sound and beat requests, identity on the chosen cable | installed |
| **1.5.3.0** NRPN | 1.5.2.0 | n°9a, 9b: sound parameters received and sent as NRPN | installed |
| 1.5.4.0 fixes 2 (test) | 1.5.3.0 | n°2d, 7d, 10, 11, 12, 13 | installed |
| 1.5.4.1 update message (test) | 1.5.4.0 | n°14: clearer update screen | not alone (in 1.5.5.0 on) |
| **1.5.5.0** optimisation | 1.5.4.1 | n°15: Debug-menu OS senders merged, 1,584 bytes freed | installed |
| **1.5.6.0** stability, corrections only | 1.5.5.0 | n°16, 17, 18, 19, 20 | installed |
| **1.6.0.0** remote panel | 1.5.6.0 | n°21, 22, 23: keys, LEDs, encoders and knobs over MIDI | installed |
| 1.6.0.1 (test) | 1.6.0.0 | n°25 alone | not installed |
| **1.6.1.0** project request | 1.6.0.0 | n°24, 25: project request, 4 Pole / AD Mode LEDs follow NRPN | installed |
| 1.6.1.1 to 1.6.1.5 (test) | 1.6.1.0 | one patch each, n°26 to n°30 | not installed |
| **1.6.2.0** MIDI transfers | 1.6.1.0 | n°26, 27, 28, 29, 30 | verified (8 Nov) |
| 1.6.3.0-a, -b, -c (test) | 1.6.2.0 | n°31-32, n°33-35 and n°36, each group alone | not installed |
| **1.6.3.0** performance and browsing | 1.6.2.0 | n°31, 32, 33, 34, 35, 36 | **verified** (9 Nov) |
| 1.6.4.0-a (test) | 1.6.3.0 | n°37 alone: dead code erased | not installed |
| 1.6.4.0-b (test) | 1.6.3.0 | n°38 alone | not installed |
| 1.6.4.0-c (test) | 1.6.3.0 | n°39, 40: exact version and Pad Function mode | not installed |
| 1.6.4.0-d (test) | 1.6.3.0 | n°41, 43, 44, 45, 46: five bug fixes | not installed |
| **1.6.4.0** room, reports and fixes | 1.6.3.0 | n°37, 38, 39, 40, 41, 43, 44, 45, 46 | **verified** (10 Nov) |
| 1.6.5.0-f (test) | 1.6.4.0 | n°48, 49, 50, 51: four bug fixes | not installed |
| 1.6.5.0-g (test) | 1.6.4.0 | n°52, 53: compressor Amount to −127, long notes | not installed |
| 1.6.5.0-h (test) | 1.6.4.0 | n°54, 61: roll with swing, no roll note lost | not installed |
| 1.6.5.0-i (test) | 1.6.4.0 | n°55, 56: finer Quantize, Copy Sound with its sequence | not installed |
| 1.6.5.0-j (test) | 1.6.4.0 | n°58, 59: channel per pad, Shift + pad, pad settings | not installed |
| **1.6.5.0** rolls, channels and long notes | 1.6.4.0 | n°48, 49, 50, 51, 52, 53, 54, 55, 56, 58, 59, 61 | **verified** (12 Nov) |
| 1.6.6.0-a, -b (test) | 1.6.5.0 | n°62 alone, then n°62 + n°63 | not installed |
| **1.6.6.0** full backup and Release cap | 1.6.5.0 | n°62, 63 | **installed** (13 Nov) |
| 1.6.7.0-a (test) | 1.6.6.0 | n°63 in its 1.6.7.0 form, n°64 | not installed |
| **1.6.7.0** Release up to 127 with Tempester Voice | 1.6.6.0 | n°63 (lift with Tempester Voice), 64 | **installed** (14 Nov) |
| 1.6.8.0-a (test) | 1.6.7.0 | n°62 in its 1.6.8.0 form | not installed |
| **1.6.8.0** a second full backup no longer stops a voice | 1.6.7.0 | n°62 (never reads a chip past its flash) | **installed** (14 Nov) |
| 1.6.9.0-a (test) | 1.6.8.0 | n°65: n°62 and n°63 in their 1.6.9.0 forms | not installed |
| **1.6.9.0** every Tempester Voice recognised | 1.6.8.0 | n°65 | **installed** (15 Nov) |
| **1.6.9.1** pad settings knobs in order | 1.6.9.0 | n°69 | **installed** (21 Nov) |
| 1.7.0.0-a (test) | 1.6.9.1 | n°74, 75 (its screens and request `43` show 1.6.9.1) | **installed** (21 Nov) |
| **1.7.0.0** a Sound by beat and pad over SysEx | 1.6.9.1 | n°74, 75 | **installed** (21 Nov) |
| 1.7.1.0-a (test) | 1.7.0.0 | n°76-82 (its screens and request `43` show 1.7.0.0) | **installed** (28 Nov) |
| **1.7.1.0** files on the machine over SysEx | 1.7.0.0 | n°76, 77, 78, 79, 80, 81, 82 | **installed** (28 Nov) |
| 1.7.2.0-a (test) | 1.7.1.0 | n°83-86 (its screens and request `43` show 1.7.1.0) | **installed** (6 and 7 Dec) |
| **1.7.2.0** MIDI after a reception, pads on their channel, a file deleted | 1.7.1.0 | n°83, 84, 85, 86 | **installed** (7 Dec) |
| 1.7.3.0-a (test) | 1.7.2.0 | n°87 (its screens and request `43` show 1.7.2.0) | **installed** (7 Dec) |
| **1.7.3.0** the pad channel option on the System menu | 1.7.2.0 | n°87 | **installed** (7 Dec) |

What was checked on the machine for the later releases:

- **1.6.2.0** (8 Nov) and **1.6.3.0** (9 Nov): the Main OS read back equals the built image. The behaviours of n°26 to
  n°36, proved by simulation first, were then used on the machine with 1.6.3.0.
- **1.6.4.0** (10 Nov): the Main OS read back equals the built image; the exact version answered; n°38, 40, 41, 43-46
  tried by hand the same day.
- **1.6.5.0** (12 Nov): it answers 1.6.5.0 to the exact-version request; the Main OS read back equals the built image
  on the written range. Its functions were tried by hand on 15 Nov.
- **1.6.6.0** (13 Nov): the first full backup of the machine.
- **1.6.7.0** (14 Nov), with Tempester Voice 1.5.1.0: six chips reported, Release 127 heard.
- **1.6.8.0** (14 Nov), with Tempester Voice 1.5.1.1: two full backups in a row, identical.
- **1.6.9.0** (15 Nov): it answers 1.6.9.0; two full backups in a row identical; then Tempester Voice 1.5.1.2.
- **1.6.9.1** (21 Nov): installed from the app's OS update page; on the pad settings page each knob changes the value
  above it, tried by hand.
- **1.7.0.0-a** (21 Nov), over USB with the sequencer stopped: request `46` on the selected slot answered `47` and the
  same Sound bytes as request `40`; two more slots answered in full; beat 16 and pad 32 refused; a Sound stored with
  `47` into another slot read back equal, the slot then restored and read back equal; a slot stored onto itself
  unchanged; the selected Sound and request `40` unchanged afterwards. 1.7.0.0 is the same image with its own number.
- **1.7.0.0** (21 Nov): installed from the app's OS update page. It answers 1.7.0.0, then six `0017`. The same requests
  and stores as on 1.7.0.0-a, also with the sequencer playing (the same bytes; the playback was not disturbed, by the
  author's ear); a Sound stored into the selected pad on screen: the screen and the pad had the new Sound; listened to
  on the project's Tempest. One try of Revert Snd after a store did not bring the previous Sound back (not
  investigated). Not tried: the LEDs after a store into the pad on screen, DIN.
- **1.7.1.0-a** (28 Nov), over USB with the sequencer stopped: the counts of every folder answered (36 counts); the
  listings of Beats 9, Beats 1, Factory, the Beats root (« Init Beat ») and Projects 9; a beat file and a project
  file of about 123 KB fetched by name, each byte for byte the file sent to the machine earlier; a missing name
  answered « not found »; the Sound folders listed and a sound fetched by name, the status after a stored sound, a
  beat by number; a Sound file with a 70-byte path refused. Not tried: DIN.
- **1.7.1.0** (28 Nov), the same image with its own number: 1.7.1.0 itself was installed the same day and tried over USB with the sequencer playing: the version, the counts, two Sound folder listings, a beat by number and a sound fetched by name answered whole and the playback went on; a stored Sound file was written (status « done », read back identical) but stopped the playback, which started again normally with Play.
- **1.7.2.0-a** (6 and 7 Dec), over USB, by hand: the « Receiving » screen closed on the first note after a sound
  sent again; a pad played from its own channel with the option on, silent with it off; a `4B` with a backslash
  refused; request `48` deleted one throw-away Sound, Beat and Project file (listing and counts followed) and
  refused a Factory folder, a bad name, a missing file, a request while playing or with the Save / Load screen open.
  Its first build refused every delete request (corrected, installed again on 7 Dec).
- **1.7.2.0** (7 Dec), the same image with its own number: it reports its number, the folder counts are unchanged, a
  delete request for a missing file is answered.
- **1.7.3.0-a** (7 Dec), installed over 1.7.2.0, over USB, by hand: it still reports 1.7.2.0 (a test version keeps
  the number of the release it starts from); the folder counts are unchanged and the full settings backup is
  identical before and after, except for what was changed by hand; the line « 36. Pads Listen On MIDI Ch » is at the
  end of System > MIDI Remote Pad Play; turned On with its soft knob, the System settings read back show that
  option set and nothing else changed by it; turned Off again, they show it cleared. Not tried: a CC 18 shown on
  the line, the save while a beat plays, the other System categories one by one.
- **1.7.3.0** (7 Dec), the same image with its own number, installed over 1.7.3.0-a: it reports its number, the
  folder counts are unchanged, the full settings backup is identical to the one taken just before the install, and
  the option, set On on its line and saved before the install, is still On after the power-off.

The test versions are kept so that each patch can be checked on its own.

## Everything Tempester OS changes

The release that brought each change. Each release contains everything of the earlier ones.

**Fixes**

| Change | From |
|---|---|
| No freeze on « Exporting Project »; a received beat no longer overwrites memory | 1.5.1.0 |
| Play Lists: no freeze on an empty step or in RT REC, no write past 100 steps | 1.5.1.0 |
| No Loop Screen freeze outside 4/4 | 1.5.1.0 |
| The pressure of sliders 2 to 4 acts on the real-time FX | 1.5.1.0 |
| Compressor Peak Hold is saved; the compressor envelope follows a beat change | 1.5.1.0 |
| Note length editable up to 255 | 1.5.1.0 |
| A USB SysEx import is no longer cut by traffic on the DIN input | 1.5.1.0 |
| Play List Delete Step no longer writes into the next list | 1.5.5.0 |
| Note FX values stay in their own field | 1.5.5.0 |
| Deterministic note-off rule | 1.5.5.0 |
| Voice Assign bounded on load | 1.5.5.0 |
| Sequence copy uses the target beat | 1.5.5.0 |
| A received SysEx no longer corrupts Compare and Undo | 1.5.6.0 |
| Voices no longer fall silent with LFO Restart = Play | 1.5.6.0 |
| A USB SysEx no longer causes lost or stuck notes from a DIN keyboard | 1.5.6.0 |
| An abandoned SysEx closes the Receiving screen | 1.5.6.0 |
| A bad beat number in a project is refused | 1.5.6.0 |
| Every SysEx message the machine sends ends in the standard layout | 1.6.2.0 |
| A project sent back to the machine keeps its Play Lists | 1.6.2.0 |
| A SysEx message that never ends is abandoned after about 3 seconds | 1.6.2.0 |
| The Load Sound knob remembers its place in each folder | 1.6.3.0 |
| The Load Sound knob walks a folder in alphabetical order | 1.6.3.0 |
| Pad to Note Mode « Mutes »: a note mutes its own pad's sound, bank A or B | 1.6.4.0 |
| The first Save after power-on no longer offers the Factory folder | 1.6.4.0 |
| Undo All Snds and Undo Beat restore sound types, play states, Voice Assign and pad LEDs | 1.6.4.0 |
| Reverse Off clears the reverse of every beat and the live reverse | 1.6.4.0 |
| The Save/Load browser lists a folder in one pass (much faster) | 1.6.4.0 |
| After a beat change, the Reverse LED shows whether the pads play reversed | 1.6.5.0 |
| « Mixer » (Pads + Sounds) opens the Mixer after the compressor pages | 1.6.5.0 |
| 16 Time Steps: a pad lights for every note of its step; a press removes them | 1.6.5.0 |
| Roll and arpeggio repeats on the grid with the sequencer stopped | 1.6.5.0 |
| Momentary Roll footswitch: Roll on while pressed only | 1.6.5.0 |
| A playing beat roll no longer loses notes recorded late in its window | 1.6.5.0 |
| The compressor envelope Amount reaches −127 as shown | 1.6.5.0 |
| Every Voice OS dump starts at the beginning of the chip | 1.6.6.0 |
| Pitch, Filter, Aux 1 and Aux 2 Release stop at 123, like Amp Release | 1.6.6.0 |
| A second full backup in the same power-on no longer stops the voices | 1.6.8.0 |
| Pad settings page: each knob under the screen changes the value above it (they were mirrored) | 1.6.9.1 |
| A Sound file sent over MIDI with a path longer than 63 bytes is refused | 1.7.1.0 |
| After a received Sound, Beat or Project, the first note, controller or Start acts and closes the « Receiving » screen (they were ignored until a panel key) | 1.7.2.0 |
| A file request (SysEx `4B`) whose name holds a backslash is refused | 1.7.2.0 |

The Release cap exists because the official voices never end a release at 124-127.

**Additions and changes**

| Change | From |
|---|---|
| Requests for the current sound and beat; identity answer on the chosen cable | 1.5.2.0 |
| NRPN for every sound parameter, received and sent | 1.5.3.0 |
| A clearer OS update screen; 1,584 bytes of code space freed | 1.5.5.0 |
| The whole front panel over MIDI: keys, LEDs, encoders and knobs | 1.6.0.0 |
| Request for the whole project; 4 Pole and AD Mode LEDs follow NRPN | 1.6.1.0 |
| The project request draws nothing on the screen | 1.6.2.0 |
| The 8 beat-wide positions of 16 Beats / 16 Mutes reported and set over MIDI | 1.6.2.0 |
| The two FX ribbons over MIDI, both ways | 1.6.3.0 |
| A footswitch can play a pad | 1.6.3.0 |
| A play probability for each pad of each beat (CC 14) | 1.6.3.0 |
| Revert Snd asks for a second press | 1.6.3.0 |
| 9.9 KB of dead official code erased: room for new functions, same instructions run | 1.6.4.0 |
| Mixer, tempo and main values reported over MIDI (NRPN 230-239) | 1.6.4.0 |
| The Pad Function mode reported (CC 106) | 1.6.4.0 |
| The exact Tempester version on request (SysEx `43`) | 1.6.4.0 |
| A MIDI channel for each pad, with its played note or a fixed drum note (CC 15-17) | 1.6.5.0 |
| Shift + pad selects a pad silently in every mode; a second press opens its settings page | 1.6.5.0 |
| Notes up to 768 steps long, a whole 8-bar beat (255 before) | 1.6.5.0 |
| More Quantize values for recording: dotted, 64th, quintuplets, septuplets | 1.6.5.0 |
| Edit > Copy Sound copies the sequence, Note FX and mixer settings to another beat | 1.6.5.0 |
| System > Swing Source « +Roll »: the beat roll follows the swing | 1.6.5.0 |
| Full backup over MIDI: six voice chips with calibration, Main boot flash, System settings (SysEx `44`) | 1.6.6.0 |
| The five Release parameters up to 127 when the six voice chips run Tempester Voice | 1.6.7.0 |
| The Voice OS of each chip reported (SysEx `45` after `43`) | 1.6.7.0 |
| Every Tempester Voice version recognised, 1.5.1.2 included | 1.6.9.0 |
| The Sound of any beat and pad requested (SysEx `46`) or stored (SysEx `47`), the selection untouched | 1.7.0.0 |
| A status message after a received Sound file or beat: stored, or why not (SysEx `4F`) | 1.7.1.0 |
| One beat of the project by its number (SysEx `4C`) | 1.7.1.0 |
| The files of a Sound, Beat or Project folder listed (SysEx `49`) | 1.7.1.0 |
| A Sound, Beat or Project file fetched by its name (SysEx `4B`) | 1.7.1.0 |
| The number of files in every folder, in one answer (SysEx `4D`) | 1.7.1.0 |
| Pads that also play from the notes received on their own MIDI channel (an option, CC 18) | 1.7.2.0 |
| That option shown and switched on the machine (System > MIDI Remote Pad Play, line 36) | 1.7.3.0 |
| One file of a user Sound, Beat or Project folder deleted by its name (SysEx `48`) | 1.7.2.0 |

Notes:

- NRPN 230-239 report Level, Pan, Delay Send, Delay Time, Delay Repeats, BPM, Swing, Volume, Distort and Compress.
- The pad settings page holds the pad's note, channel, probability and Level.
- The new MIDI messages: [MIDI protocol](midi-protocol.md).

## Patches

Each entry: **Problem** in the official OS, **Effect** for you, **Proof**, **On a machine**, **Limits**.

« Simulated » means the firmware's own instructions were run in an instruction-level simulator of the Main processor,
on the user's own image. The simulators are not published ([testing](testing.md#firmware-proofs)).

Simulations come with counter-proofs: the same checks run on the unpatched image and on deliberately wrong variants of
the patch, which must fail. See [How the patches are proved](#how-the-patches-are-proved).

### n°1: sound and beat requests

- **Problem**: the official OS sends a sound or a beat only from its menus; it answers no request. Its identity answer
  always leaves by the DIN port, even when SysEx is set to USB.
- **Effect**: `F0 01 28 40 F7` returns the current sound, `F0 01 28 41 F7` the current beat, on the cable chosen in
  System; the identity answer follows that cable too and carries the version word `0x7F2`. This is what lets the app
  fetch sounds and beats.
- **Proof**: static checks of every replaced word, independent re-import of the patched image in a disassembler.
- **On a machine**: verified on 1.5.2.0 (identity over USB, a sound and a 7,165-byte beat fetched and decoded).
- **Limits**: requests are served from the main loop, like the menu sends.

### n°2a, n°2b, n°2c, n°2d: stack frames of the beat and project transfers

- **Problem**: the routines that send a beat, receive a beat, receive a project header and export a project reserved
  stack frames larger than the whole stack (up to 16.7 KB for about 9.9 KB of stack). Their buffers overlapped global
  variables: exporting a project could freeze on « Exporting Project », and every beat reception overwrote memory.
- **Effect**: frames reduced to 4.2 KB, 4.4 KB, 2.1 KB and 2.1 KB; the largest stack use measured during a project
  export is about 6.9 KB.
- **Proof**: the routines decompile identically apart from the buffer sizes; a received piece is bounded by the largest
  piece the sender produces; stack depth measured statically.
- **On a machine**: n°2a was first exercised by a beat request on 1.5.2.0; project exports and requests worked on
  1.6.1.0. No targeted reproduction of the original freeze was made.
- **Limits**: none known.

### n°3: slider pressure on the real-time FX

- **Problem**: in Realtime mode with the sequencer running, the pressure of sliders 2 to 4 was compared with the wrong
  source number; only slider 1 worked.
- **Effect**: the pressure of all four sliders acts on the FX. One instruction.
- **Proof**: code reading of the panel message decoder (proved cause).
- **On a machine**: not tested on its own.

### n°4a, n°4b: compressor envelope

- **Problem**: (a) when a beat was saved, the compressor's Decay was written where Peak Hold belongs; (b) the compressor
  envelope reached the voice chips only once you touched it, so a loaded beat played with the previous settings.
- **Effect**: Peak Hold is saved; the envelope is sent to the voices each time a beat is selected.
- **Proof**: code reading (proved causes); static checks.
- **On a machine**: not tested on its own.
- **Limits**: the Amount is still limited to -64 by a deliberate clamp in the official code; whether the voice chip
  needs it is not known, so it is left alone.

### n°5: note length up to 255

- **Problem**: the note length could be edited up to 254 only.
- **Effect**: up to 255. Longer notes would need a format change and are not done.
- **On a machine**: not tested on its own.

### n°6: USB SysEx import protected from the DIN port

- **Problem**: a SysEx import over USB was cut by a status byte or an end-of-SysEx arriving on the DIN input (for
  example a keyboard playing).
- **Effect**: DIN traffic no longer breaks a USB import.
- **On a machine**: not tested on its own.

### n°7a, n°7b, n°7c, n°7d: Play Lists

- **Problem**: the sequencer divides by the length of the current Play List step; an empty step has length 0, the
  division traps, and the trap handler loops forever (hard freeze). (a) Init Project emptied the lists while Play List
  mode stayed active; (b) RT REC advanced to the next step before filling it, freezing every time; (c) RT REC could
  write a 101st step past the table; (d) Delete Step wrote into the header of the next list.
- **Effect**: no division by zero on an empty step, RT REC fills the step before advancing and stops at 100 steps,
  Delete Step shifts the steps of its own list only.
- **Proof**: code reading of all 14 division sites; n°7d rewrites the Delete Step routine in place.
- **On a machine**: not tested on their own.

### n°8: Loop Screen freeze outside 4/4

- **Problem**: the sequencer advanced its loop counter with a formula that is correct only when the loop start is a
  multiple of the loop length. In odd meters (5/8, 7/8...) the counter could never reach its target and the sequencer
  interrupt looped forever.
- **Effect**: no freeze; 4/4 behaviour unchanged.
- **Proof**: model of the loop: 51 freezing cases before, 0 after, 44,532 sequences identical in
  4/4.
- **On a machine**: not tested on its own.
- **Limits**: projections in such loops are still shifted by a few ticks; a possible freeze in external sync on beat
  changes is not proved to be the same cause.

### n°9a, n°9b: NRPN

- **Problem**: the official OS parses NRPN on the DIN port but never applies them, and ignores them on USB; it never
  sends them.
- **Effect**: (a) NRPN received on DIN and USB change sound parameters 0-126 and the Osc 3/4 samples (156, 157), on the
  pad selected on the machine (Remote Pad IN channel) or on the MIDI Synth sound (Synth IN channel), exactly as the knob
  would; (b) turning a knob sends the NRPN on Remote Pad OUT, without echoing what came from MIDI.
- **Proof**: re-import and comparison; 21 test vectors.
- **On a machine**: verified on 1.5.3.0: 21 of 21 checks over USB, 740 NRPN received while turning knobs, a filter sweep
  heard live.
- **Limits**: the screen is not redrawn after a MIDI change; DIN output has no overflow check when knobs move very fast
  (not observed).

### n°10: sequence copy target

- **Problem**: a sequence copy looked for free space in the source beat instead of the target beat.
- **Effect**: none visible today (source and target are the same in the official menus); latent defect removed.

### n°11: Note FX masked to 7 bits

- **Problem**: a negative FX value recorded into a note overflowed into the neighbouring field: FX2 shifted the note by
  a half step, FX1/FX3 changed the next FX.
- **Effect**: the recorded FX stay in their own field.
- **Proof**: model of the four writers (`tests/test_fx_mask.py`) and a checker for beat dumps (`tools/beat_fx_check.py`).
- **On a machine**: verified on 1.5.5.0 (recorded notes with FX at -53 to -60, no leak).

### n°12: note-off rule

- **Problem**: the rule that decides which voices a note-off frees read an unrelated table entry, so the result depended
  on chance.
- **Effect**: deterministic: releasing a pad also frees the MIDI and sequencer voices of the same pad.
- **On a machine**: not tested on its own.

### n°13: Voice Assign bounded when a beat is loaded

- **Problem**: a Voice Assign value above 6 in a loaded beat indexed past the voice table.
- **Effect**: such a value becomes 0 (none).
- **On a machine**: verified on 1.5.4.0 (a beat sent with 9 came back with 0; the other pad kept its value).

### n°14: clearer update screen

- **Effect**: during an OS update the screen says « Writing... DO NOT POWER OFF. » and « When the FX1 LEDs stop: done,
  power off and on. ». It is shown from the next update made while a version containing it is installed (the receiving
  OS draws it).
- **On a machine**: seen during the 1.5.6.0 update.

### n°15: one routine for the three Debug-menu OS senders

- **Problem**: the Main, Voice and Panel senders of the Debug menu were three identical copies.
- **Effect**: same behaviour, 1,584 bytes of flash freed.
- **Proof**: simulated: the bytes sent for Panel and Voice equal DSI's own `.syx` files, the same calls in the same order,
  a wrong expected file refused.
- **On a machine**: verified on 1.5.5.0: the Main send decodes to the installed image (last page aside), the Voice and
  Panel sends carry the real chips.

### n°16: SysEx rings out of the undo beat

- **Problem**: the buffer that holds a received SysEx shared external memory with the undo copy of the beat. Any
  received SysEx, even an identity request, could corrupt Compare and Undo.
- **Effect**: the buffers moved (4 constants); Undo survives SysEx traffic.
- **Proof**: simulated, the unpatched image refused.
- **On a machine**: verified on 1.5.6.0 (a 14 KB SysEx received during recording, then Undo restored the beat
  byte-identical).

### n°17: muted voices

- **Problem** (cause found with medium confidence): with LFO Restart = Play, the sequencer tick interrupt talked to the
  voices while the voice engine was in the middle of a transfer, cutting it; the voice chip then read sound data as
  commands, and one value makes it start a self-calibration that never returns: the voice stays silent until power-off.
- **Effect**: the tick only sets a flag; the restart words are sent by the voice engine's own timer.
- **Proof**: bit-level simulation of the two interrupts and the voice link: 2,287 of 2,375 injection points fail
  without the patch, 0 with it.
- **On a machine**: installed with 1.5.6.0; confirming it needs long playing sessions, not done yet.

### n°18, n°19, n°20: MIDI input robustness

- **Problem**: (18) a SysEx received over USB cleared the DIN running status, so notes from a DIN keyboard were lost or
  stuck; (19) an abandoned SysEx reception left the « Receiving » screen up, the machine looked frozen; (20) a project
  beat message with a beat number above 15 wrote past the beat tables.
- **Effect**: DIN running status kept; the screen closes; the message is refused.
- **Proof**: simulation of the MIDI input (33 checks, the defects shown on the previous version), 6 wrong variants
  refused.
- **On a machine**: n°19 (one path) and n°20 verified on 1.5.6.0. n°18 and the other n°19 paths not tested.

### n°21, n°22, n°23: remote panel

- **Effect**: the whole panel over MIDI.
  - n°21, every key: CC 102 press, CC 103 release, value = key code. The Debug menu cannot be opened remotely.
  - n°22, the panel LEDs are reported: CC 104 on, CC 105 off. CC 107 asks for all of them.
  - n°23, the 14 encoders (NRPN 200-213, relative steps) and 10 absolute knobs (NRPN 220-229).
- **Proof**: simulated with the firmware's own panel handlers: 69, 30 and 51 checks, 29 wrong variants refused.
- **On a machine**: verified on 1.6.0.0: the 44 LED states returned on request, a remote Click press lit the Click LED
  and was reported, a remote encoder step changed the sound by one step and the opposite step restored it byte for
  byte. The absolute knobs were not checked one by one.
- **Limits**: brightness, flashing and the slider LED bars are not reported. Requires n°9a/9b.

### n°24: whole-project request

- **Effect**: `F0 01 28 42 F7` makes the machine send the whole project (`5E`, then `5C n` for each beat of the project),
  the same bytes as the project export of the menu, on the cable set in System.
- **Proof**: simulated: the bytes equal the menu export of the same project, byte for byte (24,077 bytes); the stack
  peak (6,656 bytes) stays below the menu's own.
- **On a machine**: works on 1.6.1.0; a project captured this way is read by the app.
- **Limits**: on 1.6.1.0 the progress lines are drawn over the current screen (fixed by n°26).

### n°25: 4 Pole and AD Mode LEDs follow NRPN

- **Problem**: NRPN 40 (4 Pole) and 57 (AD Mode) changed the sound but not the key's LED.
- **Effect**: the LED follows, as with the key.
- **Proof**: simulated against the real key path, 7 wrong variants refused.
- **On a machine**: installed with 1.6.1.0; the LED behaviour was not checked specifically.

### n°26: project request without screen

- **Effect**: the request of n°24 sends the same bytes without drawing anything; the menu export keeps its screen.
- **Proof**: simulated with the real screen routines: 0 bytes written to the screen for a request, the menu export
  identical store for store.
- **On a machine**: installed with 1.6.2.0 (image verified); confirmed in use with 1.6.3.0 (9 Nov), without a targeted test of each case.

### n°27: standard last group in packed messages

- **Problem**: the machine packs SysEx data in groups of 7 bytes plus a byte of high bits. Its final flush, for a
  message whose length is not a multiple of 7, shifted the high bits and left stale bytes (and wrote one byte past its
  buffer for 6 bytes). The machine's own receivers read the standard layout, so it misread the end of its own exports.
- **Effect**: every packed message it sends ends in the standard layout. One word.
- **Proof**: simulated packer and real senders, every length 0-6; only the last groups differ from 1.6.1.0.
- **On a machine**: installed with 1.6.2.0 (image verified); confirmed in use with 1.6.3.0 (9 Nov), without a targeted test of each case. The app reads both layouts.

### n°28: project receive

- **Problem**: when receiving a project, the machine read each used Play List one word too long; every later list was
  shifted, and the last one was filled from stale buffer bytes.
- **Effect**: a project sent back to the machine keeps its 4 Play Lists. One word.
- **Proof**: simulated end to end: the firmware's sender on one machine, the app's re-encoding, the firmware's receiver
  on another, with 0 to 4 lists used and with a real captured project; the unpatched version fails.
- **On a machine**: installed with 1.6.2.0 (image verified); confirmed in use with 1.6.3.0 (9 Nov), without a targeted test of each case. The app warns before sending a project to a machine without it.
- **Limits**: by DSI's own rule, an empty Play List 1 is filled with the selected beat after a reception.

### n°29: beat-wide positions over MIDI

- **Problem**: in 16 Beats / 16 Mutes the knobs act on the whole beat but nothing was sent, so an editor could not
  follow them.
- **Effect**: after any panel action that moves one of the 8 beat-wide positions, after a beat change and on CC 107, the
  machine sends CC 20-27 (position / 2) and CC 52-59 (low bit); the same CCs received set the position, never echoed.
- **Proof**: simulated: 576 control x mode x Shift runs, round trips, no echo, output rate limit; 13 wrong variants
  refused.
- **On a machine**: installed with 1.6.2.0 (image verified); confirmed in use with 1.6.3.0 (9 Nov), without a targeted test of each case.

### n°30: SysEx timeout

- **Problem**: a sender that stopped before the end of a SysEx left the machine waiting forever: the Receiving screen
  stayed, the panel and MIDI notes were swallowed.
- **Effect**: after about 3 s without a byte, the message is abandoned (screen closed, file closed). OS updates are
  never abandoned.
- **Proof**: simulated: cuts in every state on DIN and USB, slow valid messages kept, a real OS update received; 10 wrong
  variants refused.
- **On a machine**: installed with 1.6.2.0 (image verified); confirmed in use with 1.6.3.0 (9 Nov), without a targeted test of each case.

### n°31: the FX ribbons over MIDI

- **Problem**: the two Real Time FX ribbons could only be played by hand; nothing was sent or received over MIDI.
- **Effect**: on Remote Pad IN, CC 108 / 109 touch ribbon 1 / 2 at a position (0-127), CC 110 / 111 release it and
  CC 112 / 113 set its pressure, with the same effect as a finger (Note FX, Beat FX in 16 Beats, Latch, the FX3 / FX4
  bank). Moving a ribbon by hand sends CC 108 / 109 (position) and CC 110 / 111 (release) on Remote Pad OUT. A remote
  move is never echoed. Bytes: [MIDI protocol](midi-protocol.md#fx-ribbons).
- **Proof**: simulated with the firmware's own panel handlers and MIDI input; wrong variants refused.
- **On a machine**: installed with 1.6.3.0 (image verified) and used on the machine.
- **Limits**: pressure is not reported; CC 107 does not resend the ribbons. Requires n°9b.

### n°32: a footswitch plays a pad

- **Effect**: System, *Pedal 1/2 Assignment*, in a switch mode, goes on past the existing choices to « Pad 1 » ...
  « Pad 16 ». The footswitch then presses and releases that pad like a finger, at the Fixed Level Velocity.
- **Proof**: simulated: every mode, both inputs, Norm Open and Norm Closed, the same calls as the panel pad.
- **On a machine**: installed with 1.6.3.0 (image verified) and used on the machine.

### n°33: Load Sound remembers its place

- **Problem**: the Load Sound knob jumped back to the first sound of the folder at every change of pad or folder.
- **Effect**: the position in each of the 14 sound folders is kept (until power-off) and bounded by the folder size.
- **Proof**: simulated on the real user-interface code, with the official behaviour shown on the previous version.
- **On a machine**: installed with 1.6.3.0 (image verified) and used on the machine.

### n°34: Revert Snd asks for a second press

- **Problem**: one accidental press of Revert Snd threw away the edits of the sound.
- **Effect**: the first press arms it (the soft key shows « Confirm? »); a second press on the same beat and pad
  reverts. Any other panel action disarms it. Shift + Undo Snd is unchanged.
- **Proof**: simulated on the 8 screens that show the key; wrong variants refused.
- **On a machine**: installed with 1.6.3.0 (image verified) and used on the machine.

### n°35: Load Sound in alphabetical order

- **Problem**: the Load Sound knob walked a folder in directory order, not in the order of the Save/Load browser.
- **Effect**: it walks the folder in the browser's alphabetical order, built in one pass over the directory. Above 256
  files in a folder, it keeps the directory order.
- **Proof**: simulated: the list equals the browser's, name for name; far fewer reads of the storage than the
  browser's own sort.
- **On a machine**: installed with 1.6.3.0 (image verified) and used on the machine.
- **Limits**: the time of a storage read is not modelled; a very large folder may take a moment the first time.

### n°36: play probability per pad

- **Effect**: each pad of each beat has a play probability from 0 to 100 %. When the sequencer reaches a note of that
  pad, it plays with that probability, otherwise it is skipped (no voice, no MIDI note, nothing to release). Set with
  CC 14 = the percentage, on Remote Pad IN, for the selected pad of the beat being edited. Saved with the beat, in beat
  and project files and SysEx; reset to 100 % by Init Beat. 100 % (the default, and every existing beat) plays exactly
  as before. Bytes: [MIDI protocol](midi-protocol.md#play-probability).
- **Proof**: simulated: draws, skipped notes, the beat format both ways, the CC on both ports; wrong variants refused.
- **On a machine**: installed with 1.6.3.0 (image verified) and used on the machine.
- **Limits**: no screen of the machine shows the value. The official OS ignores it: such a beat plays every note there.

### n°37: room for new functions (dead code erased)

- **Problem**: the official OS carries code that nothing can ever run (an unused text formatter of the C library,
  floating-point helpers, file-system calls nobody makes, USB, flash and MIDI helpers without caller), and two earlier
  Tempester patches (n°9a, n°17) left the code they replaced in place. The free flash left on 1.6.3.0 was too small
  for the next functions.
- **Effect**: 9,876 bytes in 38 pieces of 64 to 2,228 bytes are erased (0xFF) and can hold new code. Nothing changes
  for you: the machine runs exactly the same instructions.
- **Proof**:
  - Static: a reachability map of the whole image finds no path and no pointer to any erased piece. It starts from the
    reset and every interrupt vector, and follows every jump, call, jump table and code pointer, including pointers
    built by instruction pairs. A disassembler's own references agree. The patched image reaches exactly the same code
    as 1.6.3.0.
  - Counter-proofs: erasing a live routine next to an erased piece, code kept alive only by one pointer, or a piece the
    map calls only « probably » dead, is refused.
  - Simulated: every simulation of 1.6.3.0 passes on it.
- **On a machine**: installed in 1.6.4.0 (10 November 2026); the OS read back equals the built image, the 38 erased ranges read 0xFF and the n°37 check passes on that dump.
- **Limits**: requires n°9a and n°17. A code address computed at run time by arithmetic would not be seen by the map
  (no sign of one). The Main OS read back from the machine shows 0xFF in those pieces.

### n°38: the machine reports its mixer, beat and main values

- **Problem**: Level, Pan, Delay Send, Delay Time, BPM... could be turned from an editor (remote panel), but turning
  them on the machine sent nothing, so the editor could not follow.
- **Effect**: on Remote Pad OUT, the machine sends NRPN 230-239 when one of these values changes:
  - Level, Pan and Delay Send of the selected pad;
  - Delay Time and Delay Repeats of the beat;
  - the tempo (BPM × 10), Swing, Volume, Distort and Compress.

  Coalesced, at most 4 per main-loop pass, only when the DIN output buffer is nearly empty. All 10 on CC 107. CC 12 /
  CC 13 are not echoed. Bytes: [MIDI protocol](midi-protocol.md#mixer-beat-and-main-values).
- **Proof**: simulated with the firmware's own knob handlers and MIDI input: every control x mode x Shift, the other
  messages unchanged, no echo, output rate limit; 18 wrong variants refused.
- **On a machine**: installed in 1.6.4.0 (10 November 2026); the Main OS dump equals the built image on the written range; tried by hand the same day: behaves as simulated.
- **Limits**: only the selected pad's mixer values; the tempo is not reported while the machine follows MIDI clock
  (except on CC 107). Requires n°9b.
- **Found on the way**: Shift + Pan sets Delay Repeats (the remote-panel table said Pan had no Shift function).

### n°39: the exact version on request

- **Problem**: the identity answer of every Tempester gives the same version word, so a program could not tell one
  Tempester release from another.
- **Effect**: the request `F0 01 28 43 F7` answers the exact version `a.b.c.d` on the SysEx cable set in System. The
  number is read where the System screen reads it, so every release announces its own number without a new patch (a
  test build keeps the number of its base release). The identity answer is unchanged. Bytes:
  [MIDI protocol](midi-protocol.md#sysex-requests).
- **Proof**: simulated: the answer on DIN and USB, the number following the screens for other versions, every other
  command and the identity unchanged, the previous version silent; wrong variants refused.
- **On a machine**: installed in 1.6.4.0 (10 November 2026); the Main OS dump equals the built image on the written range; tried on the machine: the request `F0 01 28 43 F7` answered 1.6.4.0 (10 November) and 1.6.5.0 after the next installation (12 November).
- **Limits**: digits up to 16383. Requires n°1.

### n°40: the Pad Function mode reported

- **Problem**: a program could only guess the Pad Function mode from the four mode LEDs, after they settled.
- **Effect**: the mode (16 Beats, 16 Time Steps, 16 Sounds, 16 Tunings, 16 Mutes, 16 Levels) is sent as CC 106 on
  Remote Pad OUT when it changes and after a full-state request (CC 107), with the rules of the LED reports. Bytes:
  [MIDI protocol](midi-protocol.md#pad-function-mode-n40-needs-n9b).
- **Proof**: simulated with the firmware's own panel keys and remote keys: each mode reported once, Off, the output
  buffer guard, CC 107 on the right channel only, every other MIDI input unchanged; wrong variants refused.
- **On a machine**: installed in 1.6.4.0 (10 November 2026); the Main OS dump equals the built image on the written range; tried by hand the same day: behaves as simulated.
- **Limits**: the mode cannot be set over MIDI (send the Pad Function keys). Requires n°9b.

### n°41: MIDI notes in Pad to Note Mode « Mutes », banks A and B

- **Problem**: with System › Pad to Note Mode = Mutes, a note muted the sound shown on the matching panel pad, so with
  bank B shown the note of A3 muted B3, and the notes of bank B muted a wrong sound (usually A1); a note assigned to no
  pad could also toggle a stray sound.
- **Effect**: the note of a pad (System › MIDI Note: Pad A1-B16) mutes or unmutes that pad's sound, whatever bank is
  shown; a note assigned to no pad does nothing. The « MIDI Note: Mute » items are still not used.
- **Proof**: simulated through the MIDI input and the real note handler, both banks; the other modes identical to
  1.6.3.0; wrong variants refused.
- **On a machine**: installed in 1.6.4.0 (10 November 2026); the Main OS dump equals the built image on the written range; tried by hand the same day: behaves as simulated.

### n°43: the first Save no longer offers the Factory folder

- **Problem**: after power-on, the first Save Beat or Save Project proposed the « Factory » folder.
- **Effect**: it proposes « Beats 1 » and « Projects 1 »; after that the folder you choose or load from is kept, as
  before, and Factory can still be chosen by hand.
- **Proof**: simulated from the boot call to the Save dialog.
- **On a machine**: installed in 1.6.4.0 (10 November 2026); the Main OS dump equals the built image on the written range; tried by hand the same day: behaves as simulated.
- **Limits**: the folder of the project loaded at startup is not used.

### n°44: « Undo All Snds » restores everything a single undo does

- **Problem**: Undo All Snds (and Undo Beat, which runs the same code) copied the sounds back but left the sound types,
  the play states (a sound whose volume crossed zero stayed silent or audible wrongly), the Voice Assign reservations
  and the pad's LEDs as they were.
- **Effect**: the same restore as Undo Sound, for every pad.
- **Proof**: simulated on the real Undo screen with a model of the sound memory; the pad after Undo All equals the pad
  after a single Undo Sound; wrong variants refused.
- **On a machine**: installed in 1.6.4.0 (10 November 2026); the Main OS dump equals the built image on the written range; tried by hand the same day: behaves as simulated.

### n°45: Reverse Off turns every reverse off

- **Problem**: Reverse on, then a change of beat or of pad mode, then Reverse off: the LED went off but a beat kept
  recording reversed notes, or the playback stayed reversed.
- **Effect**: Reverse off clears the reverse of every beat and the live reverse of 16 Beats / 16 Mutes.
- **Proof**: simulated through the real Reverse key; Reverse on identical to 1.6.3.0; wrong variants refused.
- **On a machine**: installed in 1.6.4.0 (10 November 2026); the Main OS dump equals the built image on the written range; tried by hand the same day: behaves as simulated.
- **Limits**: after a beat change during playback in 16 Beats / 16 Mutes, the LED can still stay lit while the
  playback is forward (unchanged).

### n°46: the Save/Load browser opens a folder much faster

- **Problem**: the browser read the folder's directory again for every file name: 9,161 directory reads for 76 files,
  growing with the square of the folder size.
- **Effect**: one pass over the directory; the same list, in the same order. When that pass cannot be sure of the
  result (an empty folder, more than 256 files, a folder that changed while it was read), the official listing runs.
- **Proof**: simulated for sound, beat and project folders: the list equal to 1.6.3.0's, file for file; wrong
  variants refused.
- **On a machine**: installed in 1.6.4.0 (10 November 2026); the Main OS dump equals the built image on the written range; tried by hand the same day: behaves as simulated.
- **Limits**: the time of a storage read is not modelled.

### n°48: the Reverse LED follows the beat after a beat change

- **Problem**: in 16 Beats / 16 Mutes a beat change turns the reverse off, but the Reverse LED stayed lit; the next
  press of Reverse only turned the LED off, and a second press was needed to reverse again.
- **Effect**: after a beat change the LED shows whether pads play reversed now: off in 16 Beats / 16 Mutes; in a sound
  mode it shows the reverse recorded for the beat now selected (on again when you come back to a reversed beat).
- **Before / after**: Reverse on in 16 Beats, select another beat: before, LED lit and playback forward; after, LED
  off, and one press of Reverse reverses again.
- **Proof**: simulated through the real Reverse key and the two refresh routines that follow a beat change (the beat
  select and the MIDI Song Position one); with Reverse off, every byte and call identical to 1.6.4.0; wrong variants
  refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**: a beat change made by a MIDI Stop in a playlist redraws nothing, so the LED is updated at the next
  screen refresh only.

### n°49: « Mixer » opens the Mixer after the compressor pages

- **Problem**: after the compressor envelope page (Shift + Compression) or the Compression / Distortion page, holding
  Pads + Sounds (« Mixer ») reopened that page instead of the Mixer.
- **Effect**: Pads + Sounds opens the Mixer when the last page of the mixer group was one of those two; the Mixer Delay
  page and the others are reopened as before.
- **Proof**: simulated for the six pages of the group and both key orders; the other pages identical to 1.6.4.0;
  wrong variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**: other ways back into the mixer group (leaving a temporary screen) still return to the page last used.

### n°50: 16 Time Steps pads show and edit every note of their step

- **Problem**: a pad of 16 Time Steps stands for one grid step (three sequencer steps at 1/16) but lit only for a note
  on its first sequencer step. A note recorded off that step (finer quantize, Time Shift) played with its pad dark, and
  pressing the pad added a second note next to it.
- **Effect**: the pad lights when any note of the selected sound starts inside its grid step; pressing a lit pad
  removes those notes, pressing a dark pad adds one as before.
- **Proof**: simulated over a model of the sequence memory with random beats at the eight quantize values and three
  beat lengths: the LEDs equal the rule above, notes on the grid give the same LEDs as 1.6.4.0, a press on a dark pad
  writes what 1.6.4.0 writes; wrong variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**: a refresh of the 16 LEDs reads more of the sequence memory (up to about 13 times more at 1/4, 4 times at
  1/16); simulated at about 51,000 instructions at 1/4, against 8,000 before. The Beat Events screen is unchanged.

### n°51: Roll repeats stay on the grid with the sequencer stopped

- **Problem**: with the sequencer stopped, Roll / arpeggio repeats started from the moment the pad was pressed, off
  the click, and moved one tick earlier at every loop of the beat. The Momentary Roll footswitch switched Roll on both
  edges: with Roll already on it turned it off while held, and a beat change while it was held left Roll stuck on.
- **Effect**: every repeat falls on the quantize grid of the beat (with the swing at 1/16), the first one at the next
  grid point after the press; a beat whose length is not a whole number of grid steps restarts on its first step. The
  footswitch turns Roll on while pressed and off when released.
- **Proof**: simulated tick by tick and by bunches of ticks over three loops: every repeat on the grid, one per grid
  point; the press with Roll off or with the sequencer playing identical to 1.6.4.0; the factory drift shown on
  1.6.4.0; wrong variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Try it**: stopped, 16 Sounds, Quantize 1/16, Roll on, Roll Mode « Retrig »: hold a pad, then a second one a
  little later. Before, the two repeated shifted by the press offset (heard as a flam); now they sound together on
  every sixteenth. In an arpeggio mode (Up, Down, Random…) the pads still alternate, by design, one per sixteenth.
- **Limits**: a repeat can come right after the press when the press is just before a grid point. Playing (Roll
  driven by the sequencer) is unchanged. With the footswitch, Roll latched on with the Roll key ends off at the
  release.

### n°52: the compressor Amount reaches −127

- **Problem**: the compressor envelope Amount shows −127 to +127, but the knob stopped at −64 and a beat loaded with
  less was raised to −64. The Voice chip handles the whole range; the limit was written twice in the Main OS.
- **Effect**: the knob (and the remote encoder steps) go down to −127; a beat file or SysEx beat keeps its Amount. The
  Init Beat already sets −127 and n°4b already sends it at every beat selection, so −127 could already be heard.
- **Proof**: simulated on the real compressor screen (value stored, word sent to voice chip 3, display) and on the beat
  loader (every Amount 0 to 254, everything else equal to 1.6.4.0); wrong variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); listened to by the author, who keeps it.
- **Try it**: Shift + Compression knob opens the compressor envelope page (Attack, Peak Hold, Decay, Amount); Amount is
  the 4th encoder. Turning the Compression knob itself leaves that page (original DSI behaviour).
- **Limits**: how the analog compressor sounds below −64 was unknown (DSI may have limited it on purpose); listened
  to by the author: fine.

### n°53: notes longer than 255

- **Problem**: a note lasted at most 255 units of 4 ticks (about 2.7 bars of 4/4), recorded or edited, although the
  sequencer and the voices handle much longer notes; in a long beat a note could not be held through it.
- **Effect**: up to 768 units, a whole 8-bar beat. Bit 15 of the event's second word, unused before, now means « ×4 »:
  durations above 255 are stored as a multiple of 4. Recording keeps up to 764; the Beat Events editor goes up to
  the beat length (at most 768), by 1 below 256 and by 4 above. Beats made before play exactly as before.
- **Proof**: simulated on the real accessor, writer, note-off recording, Beat Events editor and display, the Timer 4
  sequencer (queue, voices; 4 more cycles per read) and the beat file reader and writer (bit 15 kept); wrong
  variants refused. The original OS 1.5.0.2 was simulated on such a beat: it plays the low byte (a quarter of the
  length), nothing worse.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**: a beat with long notes played on an OS without n°53 plays them short; the Tempester app reads, keeps and
  exports them.

### n°54: the beat roll follows the swing (option)

- **Problem**: with swing on, the beat roll repeated its window identically: a 1/16 roll played straight 16ths (or every note late, on a swung 16th) instead of the long-short feel of the rest of the beat.
- **Effect**: an option, System > Swing Source « Project+Roll », « Beat+Roll » or « System+Roll ». It keeps the same
  swing source and swings the roll too. It is kept in the System file.
  - With it, each repetition of the roll plays as notes recorded on its own steps would: same swing amount, same 16th
    grid, same Time Shift.
  - 1/8 and longer rolls keep their swing as before; 1/16, 1/16T, 1/32 and 1/32T rolls alternate.
  - Without it (the default), with swing 50 % or with roll off: exactly as before.
- **Proof**: simulated on the real sequencer interrupt and the real System screen code, for every roll grid, three
  swing amounts and three beat lengths.
  - Option off and swing 50 %: identical to the image without the patch. Roll off: identical to 1.6.4.0.
  - Option on: every note at its swung place, once.
  - Wrong variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**: « Project+Roll » is 12 characters; its fit on the screen is to be checked on the machine.

### n°61: the beat roll no longer loses notes

- **Problem**: a note of the roll window played past the end of its repetition was never read again by the sequencer,
  so some repetitions lost it. Examples: a note recorded late in the last 32nd of a 1/16 roll, or a swung one.
- **Effect**: while the roll is on, the sequencer reads the roll window as a ring, so every repetition plays every
  note. Roll off: unchanged.
- **Proof**: simulated for every roll grid, swing amount and beat length: no note missing (1.6.4.0 lost 888 of 25,252
  in the same runs). Roll off identical to 1.6.4.0. The processor time of the sequencer interrupt counted. Wrong
  variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**: windows of 1/32 (12 ticks) are read whole already and keep the stock path.

### n°55: more Quantize values for recording (dotted, 64th, tuplets)

- **Problem**: Quantize stopped at 4th, 8th, 8T, 16th, 16T, 32nd, 32T and Off; users asked for dotted values, 1/64
  and quintuplets / septuplets (forum request n°15).
- **Effect**: eight more values: « 8 Dot », « 16 Dot », « 32 Dot », « 64th », « 64T », « 8 Quint » (5 per half
  note), « 16 Quint » (5 per quarter note) and « 16 Sept » (7 per quarter note).
  - Shift + soft knob 3 walks all sixteen, longest to shortest: 1/4, 8 Dot, 1/8, 8 Quint, 16 Dot, 1/8T, 1/16,
    16 Quint, 32 Dot, 1/16T, 16 Sept, 1/32, 1/32T, 64th, 64T, Off.
  - Notes recorded in real time land on the nearest point of that grid. Quintuplets and septuplets are rounded to the
    tick (96 per quarter note).
  - Everything else (step entry, 16 Time Steps, Beat Events, roll and arpeggiator, Loop screen) works as with Off.
  - The value is saved with the project in a word the official OS never reads
    ([format](midi-protocol.md#fine-quantize-value)). The official OS and earlier Tempester versions load such a
    project with Off. Beats recorded this way play the same on the official OS.
- **Proof**: simulated:
  - the knob through the real screen code, every value and label (none too wide);
  - recording at each of the 384 ticks of a bar for each new grid, the note read back by the playback routine at the
    expected tick;
  - the project saved, read back and saved again; the same file loaded by 1.6.4.0 and by the official 1.5.0.2 (word
    ignored);
  - with the old values, the result equals 1.6.4.0 byte for byte; wrong variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**: dotted LFO rates are not possible on the Main alone (the voice chips compute the LFO frequency); the new
  grids apply to real-time recording only; a dotted grid runs from the beat's start across bar lines; on a machine
  with an older OS the value falls back to Off.

### n°56: Edit > Copy Sound copies the sequence to another beat

- **Problem**: a sound's sequence could only be copied inside the current beat (Copy held, two pads); Edit > Copy Sound
  copied the sound alone between beats (forum request n°7, « requested a gazillion times »).
- **Effect**: Edit > Copy Sound obeys the Seq / NoteFX / Mixer switches of the Copy screen (hold Copy, soft knobs 2-4),
  from any beat to any beat.
  - Seq On also copies the sequence; NoteFX On, the Note FX; Mixer On, the mixer settings.
  - The Dest Sound caption says what goes with the copy (« Dest: Sound+Seq »...).
  - All three Off: the old Copy Sound.
  - It works while the sequencer plays, as the Copy-held copy does.
- **Proof**: simulated with the real panel keys for the 8 combinations.
  - The result equals 1.6.4.0's Copy Sound followed by the official routines of the Copy-held copy. The source beat
    and the other sounds are unchanged. Same sound onto itself, and all Off, checked.
  - While playing: the real sequencer interrupt taken every few hundred instructions of the copy (far more often than
    on the machine), with the copy in the same or another beat. No fault; the copy writes only the target sound; every
    other sound plays exactly as without the copy.
  - Wrong variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**:
  - No undo: the target sequence is replaced, as with Copy held.
  - Events past a shorter target beat's end are copied too, and stay silent until the beat is made longer.
  - Copying into the beat that plays: during the copy (a few milliseconds) the target sound plays only the steps
    already copied, so a note or two can be missing in that pass. Never a note that is in neither the old nor the new
    sequence.

### n°58: one MIDI output channel per pad

- **Problem**: the sequencer sends notes for one pad only (the « MIDI: Sequencer Sound », on the Sequencer Out
  channel), so the Tempest cannot sequence several external synths (a request of eight users).
- **Effect**: each pad gets a value:
  - 0 = as before;
  - 1-16 = the pad sends its notes on that channel, with the note it plays (chromatic, 16 Tunings heard);
  - 17-32 = channel (value - 16), with the pad's « MIDI Note: Pad » note (a fixed drum note).

  It applies to the sequencer and to the pads played by hand, DIN and USB, instead of the pad's usual route.
- **Set over MIDI** on Remote Pad IN:
  - CC 15 = pad 0-31 (A1-B16); the machine answers CC 16 = its value on Remote Pad OUT;
  - CC 16 = value 0-32;
  - CC 17 = 127 saves the System settings, only when stopped (that save stops the transport).

  Bytes: [MIDI protocol](midi-protocol.md#channel-per-pad-n58-needs-n9b).
- **Stored**: in the System settings file, in the unused high byte of each pad's « MIDI Note: Pad » entry. The
  original OS and older Tempester read the same file and ignore it; a file they save again resets every pad to 0.
- **Proof**: simulated on the firmware's own code.
  - Every pad at 0 gives exactly 1.6.4.0's bytes, RAM and registers.
  - Each pad with a channel gives what 1.6.4.0 sends when that pad is the Sequencer Sound on that channel.
  - The real sequencer queue, the live pads, the CCs and the save / load of the settings file.
  - 14 wrong variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**:
  - On the machine it is shown and set only on the pad settings page of n°59; otherwise over MIDI, so with the app.
  - Changing a pad's value while one of its notes sounds leaves that note on the old channel.
  - « Reset System settings » also clears the values.
  - Requires n°9b.

### n°59: Shift + pad selects a pad without playing it, in every mode

- **Problem**: Shift + pad selected a pad silently only in 16 Sounds, 16 Tunings, 16 Mutes and 16 Levels (with the
  System setting « Shift On + Pad »); in 16 Beats and 16 Time Steps the pad still played or acted.
- **Effect**: with Shift on (latched, or held with « Shift Held + Pad »), a pad press only selects that pad, in every
  mode.
  - No sound, no MIDI, no recording, no beat or step change. Its pressure and release are ignored too, even if Shift
    goes off first.
  - Without Shift nothing changes.
- **Pad settings page**: a **second press of the same pad**, with Shift still on, opens it. The four encoders under the
  screen change:
  - the pad's MIDI note (System « MIDI Note: Pad »), 0-127;
  - its MIDI channel (n°58): Off, 1-16, or « n Fix » for the fixed pad note;
  - its play probability in the edited beat (n°36), 0-100 %;
  - its Mixer Level, 0-127, exactly as the Mixer.

  Before 1.6.9.1 the four knobs were mirrored (the left one changed the Level): see n°69.

  Any key or another pad leaves the page. Leaving saves the note and the channel in the System settings when the
  transport is stopped. While playing they stay to save: leave the page again once stopped.
- **Proof**: simulated with the firmware's own panel, dispatcher and main screen.
  - The 6 modes, both Shift settings, 4 pads, press / pressure / release, Shift changing while a pad is down.
  - Without Shift, identical to 1.6.4.0.
  - The page opened, its texts, the four edits, the save on leaving only when stopped.
  - 18 wrong variants refused.
- **On a machine**: installed in 1.6.5.0 (12 November 2026); tried by hand: yes (15 November 2026).
- **Limits**:
  - In 16 Beats and 16 Time Steps, Shift + pad now selects the pad's sound instead of a beat or a step.
  - A pad pressed without Shift and released with Shift on keeps the original behaviour (its release action is
    skipped, as before).
  - Selecting in 16 Tunings / 16 Levels still sends the original note-off of the previous pad.

### n°62: full backup over MIDI, every Voice dump aligned

- **Problem**: the official OS can send the Main, Voice and Panel OS from its Debug menu. It cannot send the six Voice
  chips one by one with their own calibration, the Main's boot flash or the System settings. And only the first Voice
  dump after power-on started at the beginning of the chip: the chip's stream never goes back to its start.
- **Effect**: request `F0 01 28 44 F7` makes the machine send eight messages on the SysEx cable:
  - the whole flash of each Voice chip, calibration page included;
  - the Main boot flash with its configuration words;
  - the System settings, with the pad channels of n°58.

  Nothing is drawn. No message is a command of the machine, so a backup sent back is ignored. The app's Backup page
  asks for it and saves the files for a programmer restore. Bytes: [MIDI protocol](midi-protocol.md#full-backup).
- **Versions**:
  - 1.6.6.0 and 1.6.7.0 skip forward to the beginning of each chip before every dump. On a second dump in the same
    power-on, reading forward goes past the end of the chip's flash, which stops the chips (found on the machine on
    14 November 2026). **With 1.6.6.0 and 1.6.7.0, one full backup per power-on.**
  - From 1.6.8.0 the Main never reads forward. A Tempester Voice chip is brought back to its beginning by its own voice
    number. A chip on the official Voice OS is read once per power-on: a second request gets an empty message for it
    (power the machine off and on).
  - 1.6.9.0: see n°65.
- **Proof**: simulated with the firmware's own request path and the Voice link.
  - Against models of the chips (the official Voice OS, each Tempester Voice) that read the end of the flash as
    measured on the machine.
  - The invariant « no chip is ever read past its flash », over every sequence of requests.
  - The 14 November captures reproduced byte for byte.
  - 1.6.7.0 and 14 wrong variants refused.
- **On a machine**: installed in 1.6.6.0 (13 November 2026, first full backup). The defect of a second backup measured
  on 1.6.7.0. 1.6.8.0 and 1.6.9.0: two full backups in a row identical (14 and 15 November).
- **Limits**:
  - About 6.4 s on USB, about 2 min 35 s on DIN. Meanwhile the machine reads no MIDI and draws nothing.
  - If the Main restarts alone (without switching the machine off), a chip on the official Voice OS is read from the
    middle of its stream and stops until power-off. Power-cycle before a backup.
  - The files are for a programmer restore: the app never sends them back.

### n°63: Release capped at 123, then lifted with Tempester Voice

- **Problem**: on the official Voice OS a Release of 124-127 never ends: the voice holds until another note takes it.
  The official Main stops Amp Release at 123 for that reason, but not Pitch, Filter, Aux 1 and Aux 2 Release.
- **Effect**:
  - 1.6.6.0 stops the four other Releases (parameters 65, 70, 83, 91) at 123 too: on the knob, over NRPN, on the
    screen and when a sound is loaded. A stored 124-127 plays and shows as 123.
  - From 1.6.7.0, when all six Voice chips answered at power-on as Tempester Voice (whose releases always end, up to
    60 s at 127), the five Releases, Amp included, go up to 127 again.
  - With any chip on another Voice OS, they stay at 123.
- **Proof**: simulated: the knob, NRPN, display, load and send paths capped and lifted; the start-up decision for every
  combination of chip answers; the image without n°63 and more than 20 wrong variants refused.
- **On a machine**: installed in 1.6.6.0 (13 November 2026); the lift with six Tempester Voice 1.5.1.0 chips in 1.6.7.0
  (14 November: Release 127 heard).
- **Limits**: the chips are asked once, at power-on: a Voice OS installed since then counts after the next power-on.
  1.6.7.0 and 1.6.8.0 know only the word of Tempester Voice 1.5.1.0 / 1.5.1.1; 1.6.9.0 takes every Tempester Voice
  (n°65).

### n°64: the Voice OS of each chip reported

- **Problem**: the System screen shows the Voice OS of each chip, but a program had no way to read it.
- **Effect**: from 1.6.7.0 the reply to request `43` is followed by `F0 01 28 45` with the version word each of the
  six chips gave at power-on; the `43` reply itself is unchanged. Bytes: [MIDI protocol](midi-protocol.md#voice-versions).
- **Proof**: simulated: the `43` reply byte for byte as before, then `45` with the six words; 10 wrong variants refused.
- **On a machine**: installed in 1.6.7.0 (14 November 2026: six `0016`); 1.6.9.0 with Tempester Voice 1.5.1.2 reports
  six `0017` (15 November).
- **Limits**: the words of power-on, not a new reading.

### n°65: every Tempester Voice counts as Tempester Voice

- **Problem**: 1.6.7.0 and 1.6.8.0 take a chip as Tempester Voice only when its version word is exactly `0016` (Tempester
  Voice 1.5.1.0 and 1.5.1.1). Tempester Voice 1.5.1.2 answers `0017`, so on them it would keep the Release cap at 123
  and be read once per power-on by the full backup.
- **Effect**: 1.6.9.0 takes any word `0016`-`0079` as Tempester Voice, for the Release lift (n°63) and the
  full-backup re-alignment (n°62).
  - The official Voice 1.5 answers `0015`. A chip that does not answer gives `0000` or `FFFF`.
  - `0079` is the highest word the machine accepts from a chip at start-up.
  - Nothing else changes: with the older test in the two places, the manifest builds 1.6.8.0 byte for byte.
  - **Install 1.6.9.0 before Tempester Voice 1.5.1.2.**
- **Proof**: simulated: the lift for 69 sets of chip words, and the full backup with 1.5.1.2 chips, mixes and the
  bounds. 29 and 20 wrong variants refused, among them the exact `0016` test, ranges that take `0015` or `007A`, and a
  signed compare. 1.6.8.0 refused on `0017` chips.
- **On a machine**: installed on 15 November 2026: it answers 1.6.9.0, two full backups in a row identical before and
  after Tempester Voice 1.5.1.2, whose six chips it reports as `0017`.
- **Limits**: a future Tempester Voice must keep what both gates rely on (releases that end, and the voice number that
  brings its stream back to the beginning); every one so far does.

### n°69: the pad settings page's knobs in the screen's order

- **Problem**: the pad settings page of n°59 (1.6.5.0 to 1.6.9.0) shows MIDI Note, MIDI Channel, Probability and Level
  left to right, but each of the four knobs under the screen changed the mirrored value: the left knob the Level, the
  second the probability, the third the channel, the right knob the MIDI note (public issue #3).
- **Effect**: in 1.6.9.1 each knob changes the value drawn above it: left knob MIDI note, second MIDI channel, third
  play probability, right knob Level, in the order of the official 4-column pages. What each value does, its range and
  the save on leaving are unchanged.
  - The Main image differs from 1.6.9.0 by four words (the encoder numbers the page compares) and the version digits.
- **Proof**: simulated with the firmware's own panel, dispatcher and page:
  - the page draws MIDI Note on the left; the official 4-column page edits its leftmost value with the left knob;
  - on the page each knob edits the value above it, and only that value;
  - every encoder gives what its mirror gave on 1.6.9.0 (memory, screen, MIDI, save), so nothing else changed;
  - 1.6.9.0, three wrong orders and a wrong channel limit refused.
- **On a machine**: installed from the app on 21 November 2026; tried by hand on the pad settings page, each knob
  changes the value above it.
- **Limits**: none known.

### n°74: the Sound of any beat and pad on request (SysEx `46`)

- **Problem**: the official OS sends only the selected Sound (from its menu, and with n°1 on request `40`). A program
  that manages Sounds, such as a librarian, had to change the selection on the machine to read another pad, or fetch
  the whole beat or project (public issue #6).
- **Effect**: `F0 01 28 46 bb pp F7` (beat bb 0-15, pad pp 0-31) returns `F0 01 28 47 bb pp <Sound> F7` on the cable
  chosen in System. The Sound bytes are exactly those of the `60` message the machine sends for that Sound. Nothing on
  the machine changes: not the selection, not the screen, not the Sound read. A beat or pad out of range is answered by
  the status message `F0 01 28 4F 46 01 F7`. Byte layouts: [MIDI protocol](midi-protocol.md#one-sound-by-beat-and-pad).
  - The official Sound sender writes one internal value (a format number) into the Sound it reads; the request puts it
    back as it was, so a read leaves the stored Sound unchanged byte for byte.
  - The new messages use command bytes the official OS and earlier Tempester versions ignore.
- **Proof**: simulated with the firmware's own MIDI input, SysEx handling, Sound sender and Sound memory:
  - every beat and pad, over DIN and USB: the answer is `47 bb pp` followed by exactly the Sound bytes request `40`
    returns when that slot is the selection; memory, selection and the stored Sound unchanged;
  - out-of-range, cut, too long and back-to-back requests; with the sequencer running;
  - every other SysEx command, the identity request, a received Sound and notes behave exactly as on 1.6.9.1;
  - 17 deliberately wrong variants of n°74 and n°75 refused (missing range checks, beat and pad swapped, wrong byte
    counts, the answer on the wrong cable, the stored Sound left changed, and more).
- **On a machine**: tried with 1.7.0.0-a (21 Nov, USB, sequencer stopped): the selected slot answered the same Sound
  bytes as request `40`; two other slots answered in full; beat 16 and pad 32 refused. Then on 1.7.0.0 installed (21
  Nov, USB): the same answers, also with the sequencer playing (the same bytes as stopped; the playback was not
  disturbed, by the author's ear).
- **Limits**: one answer at a time: wait for each answer before the next request (an answer is 159 bytes, about 51 ms
  on DIN). Not tried on the machine over DIN.

### n°75: a Sound sent into any beat and pad (SysEx `47`)

- **Problem**: the official OS loads a received Sound (`60`) only into the selected pad of the current beat.
- **Effect**: `F0 01 28 47 bb pp <Sound> F7` stores the Sound into beat bb, pad pp of the project in memory and answers
  `F0 01 28 4F 47 00 F7`; out of range, nothing is written and the answer is `F0 01 28 4F 47 01 F7`. The message has
  the same layout as the answer to `46`: a Sound fetched with `46` can be sent back unchanged.
  - The Sound goes through the same checks as a received `60`: a value above a parameter's maximum becomes that
    parameter's default.
  - The machine then does what it does after a received `60`, for that slot: the pad's play state; for the beat and pad
    on screen, the knob values and LEDs. The selection does not change.
  - **Memory only**: the project in memory changes, as after an edit on the machine. It is kept only when you save the
    beat or the project on the machine.
  - **Keep the previous Sound yourself**: read it with `46` before storing, to put it back with `47`. On the
    project's Tempest one try of Revert Snd after a store did not bring the previous Sound back (not investigated; it
    is not known whether Revert was carried out to its end).
- **Proof**: simulated as n°74: storing into every beat and pad gives exactly the memory a received `60` gives with
  that slot selected, followed by the machine's own after-load steps; LEDs and on-screen values change only for the slot
  on screen; a Sound stored then requested comes back identical; short, long, cut and out-of-range messages write
  nothing; every other message unchanged.
- **On a machine**: tried with 1.7.0.0-a (21 Nov, USB, sequencer stopped): a Sound stored into another slot read back
  equal, the slot restored and read back equal to its original; a slot stored onto itself unchanged; beat 16 and pad
  32 refused, nothing written. Then on 1.7.0.0 installed (21 Nov, USB): the same, stopped and with the sequencer
  playing (the playback was not disturbed, by the author's ear); a Sound stored into the selected pad shown on screen
  read back equal, request `40` then gave it, and the screen and the pad had the new Sound (the author); listened to
  on the project's Tempest. The original Sound was put back with `47` and read back equal.
- **Limits**: not tried on the machine for the LEDs after a store into the pad on screen, or over DIN. A Sound stored
  into a pad that is sounding applies from its next note: a voice takes its Sound when a note starts (read from the
  code).

### n°76: a status after a received file, and a beat by its number (SysEx `4F`, `4C`)

- **Problem**: the official OS stores a Sound file (`63`) or a beat (`5C`) sent to it without a word: a program could
  not tell whether it was stored, nor fetch one beat of the project without the whole project.
- **Effect**: after a received `63` or `5C` the machine answers `F0 01 28 4F <63 or 5C> <code> F7`: `00` stored, `02`
  beat refused, `04` the file could not be written, `06` the path is empty or too long. Other messages get no status,
  as before. `F0 01 28 4C nn F7` (beat nn 0-15) returns the `5C nn` message of that beat, exactly as in a project dump;
  above 15 the answer is `F0 01 28 4F 4C 01 F7`. Byte layouts: [MIDI protocol](midi-protocol.md#files-on-the-machine).
- **Proof**: simulated with the firmware's own SysEx handling, file receiver and beat sender: `4C` equals the beat
  messages of request `42` for every beat on both cables; the status after every outcome of a `63` or `5C`, and none
  after any other message; round trips through the official receiver; every other message as on 1.7.0.0. 12
  deliberately wrong variants refused.
- **On a machine**: tried with 1.7.1.0-a (28 Nov, USB, sequencer stopped): a beat by number, the status after a stored
  sound.
- **Limits**: a `62` (Beat file) or `61` (Project file) gets no status. Not tried over DIN. With the sequencer playing (1.7.1.0, USB), the requests are answered and the playback goes on; a stored file stops it.

### n°77: a Sound file path longer than 63 bytes is refused

- **Problem**: the official OS does not check the length of the path of a received Sound file (`63`).
- **Effect**: a path longer than 63 bytes is refused: nothing is opened or written, and the status is `4F 63 06`. A
  path of 63 bytes or less is stored exactly as before.
- **Proof**: simulated with the firmware's own receiver on a model of the file system: every path of 64 bytes or more
  refused, every shorter path handled as on 1.7.0.0, every other message unchanged. 5 deliberately wrong variants
  refused.
- **On a machine**: tried with 1.7.1.0-a (28 Nov, USB): a Sound file with a 70-byte path refused with `4F 63 06`.
- **Limits**: none known.

### n°78: the files of a Sound folder listed (SysEx `49`)

- **Problem**: the official OS can show its folders only on its own screen.
- **Effect**: `F0 01 28 49 ff s1 s0 F7` lists the files of Sound folder ff (0-13: Kicks … User 4) from index s, 16
  names at a time, with the number of files in the folder. Read only: nothing on the machine changes.
- **Proof**: simulated on a model of the file system: every folder from 0 to 256 files, starts at the edges, the
  longest names, the file count equal to the machine's own count, the errors. 12 deliberately wrong variants refused.
- **On a machine**: tried with 1.7.1.0-a (28 Nov, USB): Sound folders listed.
- **Limits**: names come in the folder's own order; a file written between two requests shifts the list. The time the
  flash takes to read a folder is not simulated.

### n°79: a Sound file fetched by its name (SysEx `4B`)

- **Problem**: the official OS sends a stored Sound file only from its menu, one at a time, by hand.
- **Effect**: `F0 01 28 4B ff <name> F7` returns the `63` of that file, exactly what the menu's « Send Sound over MIDI »
  sends. The file is read whole first, so a file the machine cannot read gives a status (`4F 4B 02` not found, `04`
  read error) and never a cut message. A name with a `/` or too long is refused before anything is read.
- **Proof**: simulated: 38 names in 7 folders on both cables equal the menu's own message; refusals, read errors, and
  a round trip through the official receiver. 11 deliberately wrong variants refused.
- **On a machine**: tried with 1.7.1.0-a (28 Nov, USB): a sound fetched by name, and « not found » for a missing name.
- **Limits**: one request at a time: wait for each answer. Not tried over DIN.

### n°80: Beat and Project folders listed (SysEx `49`)

- **Problem**: as n°78, for beats and projects.
- **Effect**: the same request `49` lists the Beat folders (Factory, Beats 1 to Beats 9, the Beats root where the
  machine keeps « Init Beat ») and the Project folders (Factory, Projects 1 to Projects 9, the Projects root). Only
  files are listed, never sub-folders. Folder codes: [MIDI protocol](midi-protocol.md#files-on-the-machine).
- **Proof**: simulated: every Beat and Project folder from 0 to 256 files and every start edge on both cables, the
  file count equal to the machine's own, the roots without their sub-folders, the errors. 13 deliberately wrong
  variants refused.
- **On a machine**: tried with 1.7.1.0-a (28 Nov, USB): Beats 9, Beats 1, Factory, the Beats root (« Init Beat ») and
  Projects 9 listed.
- **Limits**: as n°78.

### n°81: a Beat or Project file fetched by its name (SysEx `4B`)

- **Problem**: as n°79, for beats and projects.
- **Effect**: request `4B` on a Beat or Project folder returns the `62` (beat) or `61` (project) of that file, exactly
  what the machine's own « send over MIDI » sends; sent back, it is stored again under the same path. The file is read
  whole first: a failure gives a status, never a cut message. A project is long: about 120 KB, 40 s over USB.
- **Proof**: simulated: 79 names in 11 folders, beat files of every size and a whole project, equal to the machine's
  own message; read failures without a cut message; round trip through the official receiver. 17 deliberately wrong
  variants refused.
- **On a machine**: tried with 1.7.1.0-a (28 Nov, USB): a beat file and a project file of about 123 KB, each byte for
  byte the file sent to the machine earlier.
- **Limits**: one request at a time; the main loop waits while a project is sent. Not tried over DIN. With the sequencer playing (1.7.1.0, USB), the requests are answered and the playback goes on; a stored file stops it.

### n°82: the number of files in every folder (SysEx `4D`)

- **Problem**: knowing what the machine holds took one listing per folder.
- **Effect**: `F0 01 28 4D 00 F7` answers the number of files of each of the 36 Sound, Beat and Project folders in one
  message.
- **Proof**: simulated: each count equals the count of a listing of that folder; refusals; 36 folders of 256 files
  each. 11 deliberately wrong variants refused.
- **On a machine**: tried with 1.7.1.0-a (28 Nov, USB): 36 counts answered.
- **Limits**: the time the flash takes to read every folder is not simulated; the machine's main loop waits meanwhile.

### n°83: MIDI acts again right after a received file

- **Problem**: after a Sound, Beat or Project received over SysEx, the machine stays on its « Receiving » screen, and
  that screen ignores every note, controller, channel pressure, pitch bend and Start / Continue / Stop until a panel
  key is pressed (public issue #13).
- **Effect**: once the reception is over, the first of these messages is handled as on the main pages and the screen
  is left as its exit key leaves it. Nothing changes while a reception is in progress.
- **Proof**: simulated with the firmware's own interface on its 35 screens and both cables: each message does what it
  does on a machine that received nothing. 15 deliberately wrong variants refused.
- **On a machine**: tried with 1.7.2.0-a (6 and 7 Dec, USB): after a sound or a beat sent again, the screen closed on
  the first note or controller (CC 14).
- **Limits**: not tried with Start as the first message.

### n°84: pads that listen on their own MIDI channel

- **Problem**: a pad can send on a MIDI channel of its own (n°58) but could not be played from it (public issue #15).
- **Effect**: an option, off by default. When it is on, a note, channel pressure or CC 1, 2, 11, 64 received on a
  channel that is neither Remote Pad IN nor Synth IN plays the first pad that has that channel, chromatically from the
  Synth Root Note, or at its own pitch for a « Fix » pad. On the Remote Pad IN channel, CC 18 = 71 turns the option
  on, CC 18 = 7 turns it off, CC 17 = 127 saves it with the System settings. Option off: every message as before.
- **Proof**: simulated on the 16 channels, DIN and USB: option off, identical to the version without the patch;
  option on, the pad plays through the firmware's own Synth IN path. 44 deliberately wrong variants refused.
- **On a machine**: tried with 1.7.2.0-a (6 Dec, USB): a pad on channel 5 silent with the option off, played
  chromatically with it on.
- **Limits**: not tried over DIN, on a « Fix » pad, with the option saved, nor while recording in real time. No
  light request reads the option back: app 0.1.13 sends it (Machine page, « Turn on » / « Turn off ») and shows no
  state. From 1.7.3.0 the machine shows and switches it itself (n°87).

### n°85: one file of the machine deleted by its name (SysEx `48`)

- **Problem**: a file of the machine could only be deleted from its own Save / Load menu (public issue #12).
- **Effect**: `F0 01 28 48 ff <28 name bytes> F7` deletes that file of a user folder (Sound folders `00`-`0D`, Beats
  1-9, Projects 1-9; never Factory nor a root) as the menu's Delete does, and answers `F0 01 28 4F 48 <code> F7`: `00`
  deleted, `01` folder not allowed, `02` no such file, `04` file-system error, `05` refused (the sequencer is not
  stopped, or the machine is not on one of its main pages), `06` bad name. A deleted file cannot be brought back.
  Byte layouts: [MIDI protocol](midi-protocol.md#files-on-the-machine).
- **Proof**: simulated with the firmware's own file system on a modelled flash chip: the result equals the menu's own
  Delete byte for byte, and every refusal comes before anything is written. 44 deliberately wrong variants refused.
- **On a machine**: tried with 1.7.2.0-a (7 Dec, USB): one throw-away Sound, Beat and Project file deleted, the
  listing and counts following; a Factory folder, a bad name, a missing file refused; refused while playing, with
  the Save / Load screen open and while the « Receiving » screen is up. The first build of 1.7.2.0-a refused every
  request (corrected).
- **Limits**: how long the flash takes and what becomes of MIDI received meanwhile are not measured. Not tried: a
  real file deleted from the System page, the machine's Sounds browser open on the folder. App 0.1.13 sends this
  request (Library, « Delete from the Tempest »): tried on the project's Tempest (7 Dec, USB) with one throw-away
  sound of User 4, the folder then listed empty and the rest of the memory unchanged; not tried from the app: a
  beat, a project, two files at once, a refusal while playing.

### n°86: a file request refuses a backslash (SysEx `4B`)

- **Problem**: the machine's file system reads a backslash as a folder separator, so a request `4B` with a backslash
  in its name could answer a file of another folder.
- **Effect**: such a request answers `F0 01 28 4F 4B 06 F7`.
- **Proof**: simulated with n°85; every other `4B` as on 1.7.1.0.
- **On a machine**: tried with 1.7.2.0-a (6 Dec, USB): refused.

### n°87: the pad channel option on the System menu

- **Problem**: the option of n°84 could be switched over MIDI only (CC 18), and the machine showed nothing of it
  (public issue #15).
- **Effect**: System > MIDI Remote Pad Play ends with one more line, « 36. Pads Listen On MIDI Ch », showing Off or
  On. Its soft knob switches it. A change is saved with the System settings when the System screen is left, as for
  the other lines; turning it off releases the notes held from MIDI. CC 18 and CC 17 work as before.
- **Proof**: simulated with the firmware's own System screen: the line is drawn, reached and edited in its category
  only, the other bits of the settings byte are kept, leaving the screen saves, and every other line, key and screen
  behaves as on 1.7.2.0. 35 deliberately wrong variants refused. No instruction of the official OS is changed.
- **On a machine**: tried with 1.7.3.0-a (7 Dec, USB): the line is there; turned On with its knob, the System
  settings read back show the option set and nothing else changed by it; turned Off again, they show it cleared.
  With 1.7.3.0 (7 Dec): the option, set On and saved, is still On after a power-off.
- **Limits**: not tried: a CC 18 shown on the line (expected at the screen's next redraw, not at once), what the save
  does to a playing beat.

## Tempester Voice

Tempester Voice is a Tempester build of the official **Voice OS 1.5**, the program of the six sound chips.

- It is optional: every Tempester OS works with the official Voice OS.
- It is built the same way, from your own `Tempest_Voice_1.5.syx`: SHA-256 checked, and the result checked against
  the SHA-256 of the version.
- It is sent with the machine's Voice OS update, which goes to **all six chips at once**.
- The boot page and each chip's own calibration page are never written by an update.

| Version | Builds on | Adds | Status |
|---|---|---|---|
| 1.5.1.0 (superseded) | official Voice 1.5 | the first Tempester Voice (below); version word `0016` | installed (14 Nov, six chips, with Main 1.6.6.0, then 1.6.7.0) |
| 1.5.1.1 (superseded) | 1.5.1.0 | the dump stream goes back to the beginning at the end of the flash; version word `0016` | installed (14 Nov, with Main 1.6.8.0) |
| **1.5.1.2** | 1.5.1.1 | a version word of its own, `0017` (n°66); **needs Main 1.6.9.0 or later first** | **installed** (15 Nov, six chips, after Main 1.6.9.0) |

The app offers 1.5.1.2 only; the superseded versions stay in its History (1.5.1.2 holds all their fixes).

What Tempester Voice changes (all in 1.5.1.2):

- **A cut sound message no longer silences a voice for good**: the chip finds its place again within a few
  milliseconds (on the official OS such a voice could stay silent for good).
- **A stray calibration command can no longer mute a voice**: the chip calibrates only when the Main really asks.
- **A full message queue no longer looks empty**: only a message that arrives when it is full is dropped, not a
  whole sound.
- **An internal error restarts the chip** with its voice number, instead of leaving it stuck.
- **A half-written calibration page is not used**: the chip falls back to its default tuning, as when no page was saved.
- **A note after a cut-off Note FX note** no longer plays with the previous sound's settings.
- **Release 101-127 rise smoothly up to 60 s at 127**; 0-100 sound exactly as before, and 124-127 no longer hold
  forever (with Main 1.6.7.0 or later the Release knobs go back up to 127, n°63).
- **The dump stream** goes back to the beginning at the Main's start and at the end of the flash, so no full backup or
  Debug-menu dump, whatever the Main, can stop the chip (1.5.1.1).
- **Each chip reports its own version** (« 1.7 » for 1.5.1.2 on the System screen; n°66): the machine and the app can
  tell it from 1.5.1.0 / 1.5.1.1 (« 1.6 ») and from the official OS (« 1.5 »).

- **Proof**: an instruction-level simulator of the Voice processor runs the chip's own code from your image. It
  checks:
  - the replies to the Main's reads, in time (no later than the official OS);
  - the five frame scenarios, the release curve for every index, the calibration check, the queue, the traps, the
    dump stream;
  - each check also on the official image and on deliberately wrong variants, which must fail (34 for 1.5.1.2);
  - the Voice update itself, on every built image.

  1.5.1.2 differs from 1.5.1.1 by one instruction's value.
- **On a machine**: each version installed on the six chips of the project's Tempest, with a full backup (n°62) right
  before and right after. Each chip's program pages equal the built image; its calibration page is unchanged.
- **Install order**: Main 1.6.9.0 or later first, then Tempester Voice 1.5.1.2.
  - On Main 1.6.7.0 or 1.6.8.0, a 1.5.1.2 chip keeps the Release knobs at 123 and is read once per power-on by the full
    backup. Nothing is damaged.
  - The app warns at send time when the machine reported an older Main, or none.
- **Risk**: one update goes to the six chips at once; there is no trying one chip first.
  - A power cut while the first 29 of its 41 pages are written leaves chips that only a programmer on their own ICSP
    header can bring back. This is the same risk as an official Voice update.
  - Make a full backup before and after. Never unplug during the update.
- **Way back**: send the official `Tempest_Voice_1.5.syx` (Sequential's update method, or the app's OS page:
  « Choose an OS .syx file to check », then send); it rewrites the same pages.
- **Limits**: the Compressor envelope retrigger and the dotted LFO values are not changed; a few rare paths are listed
  in [testing](testing.md#not-verified).

## How the patches are proved

- **Static checks**: every replaced word is checked against the input image (by SHA-256 of the whole file and of the
  result), no two patches overlap, the update page is never touched, and every version rebuilds to its recorded hashes.
- **Independent re-import**: the patched image is loaded again in a disassembler from scratch, and only the intended
  functions change.
- **Simulation**: an instruction-level MIPS simulator runs the firmware's own code from the user's image (MIDI input,
  panel handlers, SysEx senders and receivers, screen routines, interrupts and the voice link where needed); a
  simulator of the Voice processor does the same for Tempester Voice. The checks run on the patched image, on the
  unpatched one (which must fail) and on wrong variants (which must fail).
- **On a real machine**: after the author's go, over USB, one version at a time; see [testing](testing.md).

None of this is a guarantee. Read [Before you install](user-manual.md#before-you-install-a-tempester-version).

## Known defects not fixed

Among others:

- crossed note-offs lost in rare cases;
- the projection shift in odd-meter loops (n°8 limits);
- a latent defect in the factory update routine: a failed read-back of one row erases the whole 4 KB page and rewrites
  only that row. It never showed, and Tempester never modifies that page;
- several forum reports studied but not fixed: copy of a beat onto the playing beat, arpeggiator sync, and more;
- the « start offset as slave » report is not explained by the code. The first step plays a tenth of a millisecond
  after the first clock, and only the last quarter of each clock is late.
