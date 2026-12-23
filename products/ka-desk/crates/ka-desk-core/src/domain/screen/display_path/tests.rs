use super::path_text;
use std::path::Path;

#[test]
fn display_path_keeps_the_existing_lossy_text_conversion() {
    assert_eq!(path_text(Path::new("/fixture/path")), "/fixture/path");
    assert_eq!(path_text(Path::new("")), "");
    #[cfg(unix)]
    {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        assert_eq!(
            path_text(Path::new(OsStr::from_bytes(b"/bad/\xff"))),
            "/bad/�"
        );
    }
}
