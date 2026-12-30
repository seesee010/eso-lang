// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Compiles programs with the whole tower, builds the C and runs it.

use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, process};

use crate::common::{self, Outcome};
use crate::tower;

const INCLUDE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../core/c");
const WARNINGS: [&str; 6] = [
    "-std=c99",
    "-Wall",
    "-Wextra",
    "-Wconversion",
    "-Wpedantic",
    "-Werror",
];
const HEAD: &str = "#include \"eso_rt.h\"\n";

pub fn compile(program: impl AsRef<[u8]>) -> Outcome {
    static SEED: OnceLock<String> = OnceLock::new();
    let seed = SEED.get_or_init(|| {
        // Base opens base/base.eso, starting from the current folder.
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        env::set_current_dir(root).expect("the repository is there");
        tower::compile("9-c.sc", include_str!("../../../seed/base.sc"))
    });
    common::run(seed, program)
}

/// gcc and clang, as far as they are there.
fn compilers() -> Vec<&'static str> {
    let works = |name: &&str| Command::new(name).arg("--version").output().is_ok();
    ["gcc", "clang"].into_iter().filter(works).collect()
}

/// Builds the C with every compiler, runs it, and gives what it printed.
fn run_c(c: &str) -> String {
    let (code, output, errors) = run_c_to_end(c);
    assert!(code == 0 && errors.is_empty(), "{code}: {errors}");
    output
}

/// Like `run_c`, but gives the exit code and stderr too.
pub fn run_c_to_end(c: &str) -> (i32, String, String) {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let count = COUNT.fetch_add(1, Ordering::Relaxed);
    let folder = env::temp_dir().join(format!("seedc-c-{}-{count}", process::id()));
    fs::create_dir_all(&folder).expect("the temporary folder takes folders");
    let source = folder.join("program.c");
    fs::write(&source, c).expect("the folder was just made");
    let mut printed: Option<(i32, String, String)> = None;
    for compiler in compilers() {
        let binary = folder.join(format!("program-{compiler}"));
        let built = Command::new(compiler)
            .args(WARNINGS)
            .args(["-I", INCLUDE, "-o"])
            .args([&binary, &source])
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&built.stderr);
        assert!(
            built.status.success() && errors.is_empty(),
            "{compiler}: {errors}"
        );
        let ran = Command::new(&binary).output().unwrap();
        let output = (
            ran.status.code().unwrap(),
            String::from_utf8(ran.stdout).unwrap(),
            String::from_utf8(ran.stderr).unwrap(),
        );
        if let Some(earlier) = &printed {
            assert_eq!(earlier, &output, "{compiler} differs");
        }
        printed = Some(output);
    }
    fs::remove_dir_all(&folder).unwrap();
    printed.expect("there is a C compiler")
}

/// Compiles `text`, which has to print `now` while compiling and then the C
/// program, which has to print `later`.
#[track_caller]
pub fn program(text: &str, now: &str, later: &str) {
    let outcome = compile(text);
    assert_eq!(
        outcome.end,
        Ok(0),
        "{}",
        String::from_utf8_lossy(&outcome.output)
    );
    let output = String::from_utf8(outcome.output).unwrap();
    let begin = output.find(HEAD).expect("there is C");
    assert_eq!(&output[..begin], now);
    assert_eq!(run_c(&output[begin..]), later);
}

#[track_caller]
pub fn fails(program: &str, message: &str) {
    compile(program).ends_with(1, format!("error: {message}\n"));
}
