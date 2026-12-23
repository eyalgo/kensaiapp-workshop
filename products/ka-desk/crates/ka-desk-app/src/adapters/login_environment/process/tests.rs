use super::{OUTPUT_KEPT, read_kept};
use std::io::{self, Read};

#[test]
fn kept_output_preserves_the_bound_and_drains_the_stream() {
    let input = vec![b'x'; OUTPUT_KEPT + 9000];
    let mut stream = input.as_slice();
    assert_eq!(read_kept(&mut stream), input[..OUTPUT_KEPT]);
    assert!(stream.is_empty());
    assert!(read_kept(&[][..]).is_empty());
    assert_eq!(read_kept(&b"short"[..]), b"short");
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
    assert_eq!(read_kept(&mut stream), b"yes");
    assert_eq!(stream.step, 3);
}
