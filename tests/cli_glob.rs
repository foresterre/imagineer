#![deny(clippy::all)]

#[macro_use]
pub mod common;

use common::{SicTestCommandBuilder, setup_output_path};
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn keep_format() {
    const OUT: &str = "globtest/unmodified_format";

    let mut process = SicTestCommandBuilder::new()
        .glob_input_from_resources("*.png")
        .glob_output_in_target(OUT)
        .spawn_child();

    let exit_status = process.wait().unwrap();

    assert!(exit_status.success());

    let check_path = setup_output_path(OUT);
    assert!(count_files_with_ext_in_folder(check_path, "png") >= 12)
}

#[test]
fn modify_format() {
    const OUT: &str = "globtest/modified_format_and_ext/";

    let mut process = SicTestCommandBuilder::new()
        .glob_input_from_resources("*.png")
        .glob_output_in_target(OUT)
        .with_args(["--output-format", "jpg"])
        .spawn_child();

    let exit_status = process.wait().unwrap();
    assert!(exit_status.success());

    let check_path = setup_output_path(OUT);
    assert!(count_files_with_ext_in_folder(check_path, "jpg") >= 12)
}

#[cfg(feature = "heic-decoder")]
#[test]
fn convert_heic() {
    const OUT: &str = "globtest/convert_heic";

    let mut process = SicTestCommandBuilder::new()
        .glob_input_from_resources("*.heic")
        .glob_output_in_target(OUT)
        .with_args(["--output-format", "png"])
        .with_feature("heic-decoder")
        .spawn_child();

    let exit_status = process.wait().unwrap();
    assert!(exit_status.success());

    let check_path = setup_output_path(OUT);
    assert_eq!(count_files_with_ext_in_folder(check_path, "png"), 1)
}

#[cfg(feature = "heic-decoder")]
#[test]
fn unsupported_output_format_keeps_the_input_file() {
    let folder = setup_output_path("globtest/keep_input");
    let path = folder.join("input.heic");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(common::setup_input_path("quad_64x48.heic"), &path).unwrap();
    let before = std::fs::read(&path).unwrap();

    let mut process = SicTestCommandBuilder::new()
        .input(&path)
        .output(&path)
        .with_feature("heic-decoder")
        .spawn_child();

    assert_not!(process.wait().unwrap().success());
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

fn count_files_with_ext_in_folder<P: AsRef<Path>, S: AsRef<OsStr>>(path: P, ext: S) -> usize {
    std::fs::read_dir(path)
        .unwrap()
        .filter_map(|entry| {
            if let Ok(entry) = entry
                && let Some(found_ext) = entry.path().extension()
                && found_ext == ext.as_ref()
            {
                return Some(found_ext.to_os_string());
            }
            None
        })
        .count()
}
