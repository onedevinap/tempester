//! The two ways the worker talks to the machine besides the single packets of NRPN and notes: a request that waits
//! for its answer, and a paced SysEx send with progress. Both refuse to run during an OS update.

use std::time::Duration;

use tempest_midi::{collect_sysex, dsi_command, request, send_paced, CancelToken, MidiError};
use tempest_proto::machine_files::{decode_status, Status, CMD_STATUS};

use super::Machine;
use crate::error::AppError;
use crate::event::Event;

impl Machine {
    /// Sends `request_bytes` and returns the DSI message whose command byte is `answer`.
    pub(super) fn ask(
        &mut self,
        request_bytes: &[u8],
        answer: u8,
        timeout: Duration,
    ) -> Result<Vec<u8>, AppError> {
        let session = self.idle_session()?;
        let reply = request(
            session.transport.as_ref(),
            &session.listener,
            request_bytes,
            timeout,
            &dsi_command(answer),
        );
        reply.map_err(|e| self.failed(e.into()))
    }

    /// Sends `bytes` at the cable rate, reporting `progress` events (about 100 per send) tagged with `kind`.
    pub(super) fn send_sysex(&mut self, kind: &'static str, bytes: &[u8]) -> Result<(), AppError> {
        // A sound, a beat or a library item replaces what the editing tools believe the machine holds.
        self.edit_forget();
        self.send_sysex_aside(kind, bytes)
    }

    /// As `send_sysex`, for a message that leaves the machine's current sound and beat alone (a file stored in a
    /// folder of its flash): the editing tools keep their sound.
    pub(super) fn send_sysex_aside(
        &mut self,
        kind: &'static str,
        bytes: &[u8],
    ) -> Result<(), AppError> {
        let session = self.idle_session()?;
        let emit = self.emit.clone();
        let mut last_percent = usize::MAX;
        let result = send_paced(
            session.transport.as_ref(),
            bytes,
            self.rate,
            &CancelToken::new(),
            &mut |progress| {
                let percent = progress.sent * 100 / progress.total.max(1);
                if percent != last_percent {
                    last_percent = percent;
                    emit(
                        Event::new("progress")
                            .with("kind", kind)
                            .with("sent", progress.sent)
                            .with("total", progress.total),
                    );
                }
            },
        );
        result.map_err(|e| self.failed(e.into()))
    }

    /// Sends `bytes` (`send_sysex_aside`), then waits up to `wait` for the status `4F <command> <code>` that Tempester
    /// 1.7.1.0 sends after a received `63` or `5C`; `None` when the machine says nothing (an older OS).
    pub(super) fn send_for_status(
        &mut self,
        kind: &'static str,
        bytes: &[u8],
        command: u8,
        wait: Duration,
    ) -> Result<Option<u8>, AppError> {
        self.idle_session()?.listener.drain();
        self.send_sysex_aside(kind, bytes)?;
        let session = self.idle_session()?;
        let is_status = |m: &[u8]| decode_status(m).is_some_and(|s| s.command == command);
        match collect_sysex(&session.listener, wait, &mut |all| {
            all.last().is_some_and(|m| is_status(m))
        }) {
            Ok(mut all) => Ok(all.pop().and_then(|m| decode_status(&m)).map(|s| s.code)),
            Err(MidiError::Timeout) => Ok(None),
            Err(e) => Err(self.failed(e.into())),
        }
    }

    /// `ask`, also taking the status `4F <request's command> <code>` as the answer: `Ok(Err(status))` for a refusal,
    /// `Ok(Ok(message))` for the answer, `Err(Timeout)` when the machine says nothing.
    pub(super) fn ask_or_status(
        &mut self,
        request_bytes: &[u8],
        answer: u8,
        timeout: Duration,
    ) -> Result<Result<Vec<u8>, Status>, AppError> {
        let asked = request_bytes.get(3).copied().unwrap_or_default();
        let wanted = dsi_command(answer);
        let refusal = move |m: &[u8]| {
            dsi_command(CMD_STATUS)(m) && decode_status(m).is_some_and(|s| s.command == asked)
        };
        let session = self.idle_session()?;
        let reply = request(
            session.transport.as_ref(),
            &session.listener,
            request_bytes,
            timeout,
            &|m| wanted(m) || refusal(m),
        )
        .map_err(|e| self.failed(e.into()))?;
        Ok(decode_status(&reply)
            .filter(|s| s.command == asked)
            .map_or(Ok(reply), Err))
    }

    /// Notes a failure on the connection state and hands the error back.
    pub(super) fn failed(&mut self, error: AppError) -> AppError {
        self.note_failure(&error);
        error
    }
}
