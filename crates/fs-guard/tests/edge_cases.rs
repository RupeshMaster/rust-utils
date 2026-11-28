use std::fs;
use std::path::Path;
use rsutil_fs::{Error, read_file_bounded, validate_archive_entry};

#[test]
fn bounded_read_accepts_exact_limit_and_empty_files() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("payload");
    fs::write(&path, b"1234").expect("write fixture");
    assert_eq!(read_file_bounded(&path, 4).unwrap(), b"1234");
    assert!(matches!(
        read_file_bounded(&path, 3),
        Err(Error::TooLarge { maximum: 3 })
    ));

    fs::write(&path, []).expect("empty fixture");
    assert_eq!(read_file_bounded(&path, 0).unwrap(), b"");
}

#[test]
fn archive_validation_rejects_empty_components_and_nul() {
    assert!(validate_archive_entry("folder//file").is_err());
    assert!(validate_archive_entry("folder/./file").is_err());
    assert!(validate_archive_entry("folder/../file").is_err());
    assert!(validate_archive_entry("folder/\0file").is_err());
}

#[test]
fn archive_validation_does_not_accept_root_paths() {
    assert!(rsutil_fs::validate_relative_path(Path::new("/")).is_err());
}
