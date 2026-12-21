// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The program itself: what it writes where, and its exit codes.

use std::fs::File;
use std::process::{Command, Output, Stdio};

const BITS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../seed/0-bits.sc");
const CHARACTERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../seed/1-characters.sc");

fn seedc(arguments: &[&str], stdout: impl Into<Stdio>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_seedc"));
    let child = command
        .args(arguments)
        .stdout(stdout)
        .stderr(Stdio::piped())
        .spawn();
    child.unwrap().wait_with_output().unwrap()
}

#[track_caller]
fn check(output: &Output, code: i32, message: &str) {
    assert_eq!(String::from_utf8_lossy(&output.stderr), message);
    assert_eq!(output.status.code(), Some(code));
}

#[test]
fn the_seed_goes_to_stdout() {
    let output = seedc(&[BITS, CHARACTERS], Stdio::piped());
    check(&output, 0, "");
    assert!(output.stdout.starts_with(b"n1,0,0;\n"));
}

#[test]
fn without_a_file_it_explains_itself() {
    let output = seedc(&[], Stdio::piped());
    check(&output, 2, "usage: seedc file.sc... > base.seed\n");
}

#[test]
fn a_problem_writes_no_seed() {
    // The second file needs the first one.
    let output = seedc(&[CHARACTERS], Stdio::piped());
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.starts_with(&format!("error: {CHARACTERS}:")));
    assert!(message.ends_with(": 'load_all' is not defined\n"));
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");

    let output = seedc(&["missing.sc"], Stdio::piped());
    assert!(output.stderr.starts_with(b"error: missing.sc: "));
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_full_disk_is_an_error_and_no_crash() {
    let full = File::options().write(true).open("/dev/full").unwrap();
    let output = seedc(&[BITS], full);
    assert!(
        output
            .stderr
            .starts_with(b"error: can not write the seed: ")
    );
    assert_eq!(output.status.code(), Some(1));
}
