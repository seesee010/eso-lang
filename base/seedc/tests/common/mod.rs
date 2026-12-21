// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Runs a seed in the real core, inside of the test.

use std::fs::{self, File};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, process};

use eso_core::Machine;

/// What the core printed, and how it ended.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub output: Vec<u8>,
    pub end: Result<u8, String>,
}

impl Outcome {
    #[track_caller]
    pub fn prints(&self, output: impl AsRef<[u8]>) {
        self.ends_with(0, output);
    }

    #[track_caller]
    pub fn ends_with(&self, code: u8, output: impl AsRef<[u8]>) {
        let text = |bytes| String::from_utf8_lossy(bytes).into_owned();
        assert_eq!(text(&self.output), text(output.as_ref()));
        assert_eq!(self.end, Ok(code));
    }
}

/// Runs a seed with `program` as the main file.
pub fn run(seed: &str, program: impl AsRef<[u8]>) -> Outcome {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let count = COUNT.fetch_add(1, Ordering::Relaxed);
    let path = env::temp_dir().join(format!("seedc-{}-{count}", process::id()));
    fs::write(&path, program).expect("the temporary folder takes files");
    let file = File::open(&path).expect("the file was just written");
    fs::remove_file(&path).expect("the file was just written");

    let mut output = Vec::new();
    let machine = Machine::try_new(seed.as_bytes(), file, &mut output);
    let end = machine.and_then(Machine::run);
    Outcome {
        output,
        end: end.map_err(|error| error.to_string()),
    }
}
