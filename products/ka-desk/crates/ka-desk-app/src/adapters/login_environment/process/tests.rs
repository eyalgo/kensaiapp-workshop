use super::{OUTPUT_KEPT, read_kept};
use ka_desk_core::{Failure, Log, Warning};
use std::io::{self, Read};
use std::sync::{Mutex, PoisonError};

/// A [`Log`] that keeps every warning it is handed.
#[derive(Default)]
struct RecordingLog(Mutex<Vec<Warning>>);

impl RecordingLog {
    fn warnings(&self) -> Vec<Warning> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Log for RecordingLog {
    fn failure(&self, _failure: &Failure) {}

    fn warning(&self, warning: &Warning) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(warning.clone());
    }
}

#[test]
fn kept_output_preserves_the_bound_and_drains_the_stream() {
    let input = vec![b'x'; OUTPUT_KEPT + 9000];
    let mut stream = input.as_slice();
    let log = RecordingLog::default();
    assert_eq!(read_kept(&mut stream, &log), input[..OUTPUT_KEPT]);
    assert!(stream.is_empty());
    assert!(read_kept(&[][..], &log).is_empty());
    assert_eq!(read_kept(&b"short"[..], &log), b"short");
    assert!(log.warnings().is_empty());
}

struct InterruptedThenFailed {
    step: usize,
}
impl Read for InterruptedThenFailed {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.step += 1;
        match self.step {
            1 => Err(io::Error::from(io::ErrorKind::Interrupted)),
            2 => {
                buffer[..3].copy_from_slice(b"yes");
                Ok(3)
            }
            _ => Err(io::Error::from(io::ErrorKind::BrokenPipe)),
        }
    }
}

#[test]
fn kept_output_preserves_interrupted_and_failed_reads() {
    let mut stream = InterruptedThenFailed { step: 0 };
    let log = RecordingLog::default();
    assert_eq!(read_kept(&mut stream, &log), b"yes");
    assert_eq!(stream.step, 3);
    assert_eq!(
        log.warnings(),
        vec![Warning {
            adapter: "login_environment",
            failed: "read_the_output",
            continuing_because: "the output read before the failure is kept, and the run's exit decides the result",
            context: vec![("category", "broken pipe".to_owned())],
        }]
    );
}
