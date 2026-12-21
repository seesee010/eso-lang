// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The command line of the core. Everything else is in the library.

use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::PathBuf;
use std::process::ExitCode;

use eso_core::{Error, Machine};

fn main() -> ExitCode {
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    let Ok([base, program]) = <[OsString; 2]>::try_from(arguments) else {
        complain("usage: eso-core base.seed main.eso");
        return ExitCode::from(2);
    };
    match run(PathBuf::from(base), PathBuf::from(program)) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            complain(&format!("error: {error}"));
            ExitCode::FAILURE
        }
    }
}

fn run(base: PathBuf, program: PathBuf) -> Result<u8, Error> {
    let Ok(seed) = fs::read(&base) else {
        return Err(Error::CannotOpenBase(base));
    };
    let Some(program_file) = eso_core::open_file(&program) else {
        return Err(Error::CannotOpenProgram(program));
    };
    Machine::try_new(&seed, program_file, BufWriter::new(stdout()?))?.run()
}

/// Stdout as a plain file. `io::stdout` would flush at every newline and hide
/// the error if it is not open for writing.
fn stdout() -> Result<File, Error> {
    use std::os::fd::AsFd;

    let descriptor = io::stdout().as_fd().try_clone_to_owned();
    descriptor.map(File::from).map_err(|_| Error::CannotWrite)
}

/// Like `eprintln!`, but does not panic if stderr is gone.
fn complain(message: &str) {
    use std::io::Write;

    let _ = io::stderr().write_all(format!("{message}\n").as_bytes());
}
