use super::{OUTPUT_KEPT, read_kept};
use ka_desk_core::{MockLog, Warning};
use std::io::{self, Read};

#[test]
fn kept_output_preserves_the_bound_and_drains_the_stream() {
    let input = vec![b'x'; OUTPUT_KEPT + 9000];
    let mut stream = input.as_slice();
    // A mock with no expectation fails the test on any call, so it asserts that no warning is written.
    let log = MockLog::new();
    assert_eq!(read_kept(&mut stream, &log), input[..OUTPUT_KEPT]);
    assert!(stream.is_empty());
    assert!(read_kept(&[][..], &log).is_empty());
    assert_eq!(read_kept(&b"short"[..], &log), b"short");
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
    let expected = Warning {
        adapter: "login_environment",
        failed: "read_the_output",
        continuing_because: "the output read before the failure is kept, and the run's exit decides the result",
        context: vec![("category", "broken pipe".to_owned())],
    };
    let mut log = MockLog::new();
    log.expect_warning()
        .withf(move |warning| *warning == expected)
        .times(1)
        .return_const(());
    assert_eq!(read_kept(&mut stream, &log), b"yes");
    assert_eq!(stream.step, 3);
    log.checkpoint();
}
