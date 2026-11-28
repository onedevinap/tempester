//! A project read from the data of a project file (`/P/<folder>/<name>`, the body of a `61` message): the `5E` data
//! (parameters and Play Lists, as `read_header` reads them), then the 16 beats' data one after the other, nothing
//! after. The inverse of what `flash_file::project_file` writes; the project's messages are the standard `5E` and
//! `5C n`, the ones the library keeps and the machine's receivers read.

use super::{read_header, Project, ProjectBeat, ProjectError, BEATS};
use crate::beat;

/// The complete project a project file's `data` holds.
pub fn from_file_data(data: &[u8]) -> Result<Project, ProjectError> {
    let (header, header_len) = read_header(data)?;
    let mut at = header_len;
    let mut beats = Vec::with_capacity(BEATS);
    for index in 0..BEATS as u8 {
        let (dump, used) = beat::read_unpacked_prefix(&data[at..])
            .map_err(|error| ProjectError::Beat { index, error })?;
        beats.push(ProjectBeat {
            index,
            dump,
            data: data[at..at + used].to_vec(),
        });
        at += used;
    }
    if at != data.len() {
        return Err(ProjectError::FileTrailing(data.len() - at));
    }
    let mut project = Project {
        header,
        beats,
        header_data: data[..header_len].to_vec(),
        messages: Vec::new(),
    };
    project.messages = project.send_messages();
    Ok(project)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{beat_message, header_message, ProjectAssembler};
    use crate::sound::Sound;

    fn beat_data(name: &str) -> Vec<u8> {
        let sounds = std::array::from_fn(|_| Sound::with_defaults());
        beat::synthetic_beat_data(name, &[(0, 1)], 100, &sounds)
    }

    fn project(lists: usize) -> Project {
        let mut assembler = ProjectAssembler::new();
        assembler.accept(&header_message(lists)).unwrap();
        for n in 0..BEATS as u8 {
            let data = beat_data(&format!("Beat {n:02}"));
            assembler.accept(&beat_message(n, &data)).unwrap();
        }
        assembler.finish().unwrap()
    }

    fn file_data(project: &Project) -> Vec<u8> {
        let mut data = project.header_data().to_vec();
        for beat in &project.beats {
            data.extend(beat.data());
        }
        data
    }

    #[test]
    fn test_from_file_data_when_header_and_16_beats_returns_the_same_project_in_standard_messages()
    {
        for lists in [0, 2] {
            let sent = project(lists);

            let read = from_file_data(&file_data(&sent)).unwrap();

            assert_eq!(read.header, sent.header);
            assert_eq!(read.header_data(), sent.header_data());
            assert_eq!(read.beats, sent.beats);
            assert_eq!(
                read.standard(),
                sent.standard(),
                "the 5E and 16 5C the library keeps"
            );
            assert_eq!(read.raw(), read.standard());
        }
    }

    #[test]
    fn test_from_file_data_when_cut_or_followed_by_more_returns_an_error() {
        let data = file_data(&project(1));

        // counter-proof: one beat short, one byte short, two bytes more
        let header_len = project(1).header_data().len();
        let fifteen = &data[..data.len() - project(1).beats[15].data().len()];
        assert!(matches!(
            from_file_data(fifteen),
            Err(ProjectError::Beat { index: 15, .. })
        ));
        assert!(matches!(
            from_file_data(&data[..data.len() - 1]),
            Err(ProjectError::Beat { index: 15, .. })
        ));
        let mut longer = data.clone();
        longer.extend([0, 0]);
        assert_eq!(from_file_data(&longer), Err(ProjectError::FileTrailing(2)));
        assert!(from_file_data(&data[..header_len - 2]).is_err());
        assert!(from_file_data(&data).is_ok());
    }
}
