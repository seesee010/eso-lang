// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Runs the real binary in a throwaway folder and writes readable seeds.

use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{env, thread};

/// Number of cells in the world, so also the first address outside of it.
pub const CELLS: u32 = 16_777_216;
/// Last cell of the world.
pub const LAST: u32 = CELLS - 1;
/// Cell that always holds 0. Nothing ever writes it.
pub const ZERO: u32 = 0;
/// Cell that always holds 1, set by `Seed::new`.
pub const ONE: u32 = 1;
/// The letters A, B, C and D, set by `Seed::new`. `o{A}` prints an A.
pub const A: u32 = 100;
pub const B: u32 = 108;
pub const C: u32 = 116;
pub const D: u32 = 124;
/// The border that most layer tests use. Everything above is below it.
pub const BORDER: u32 = 1000;
/// Cells from here to `FRESH` are free for the tests.
pub const FREE: u32 = 2000;

const FRESH: u32 = 4_000_000;
const SLOT: u32 = 8_000_000;
const SLOT_POINTER: u32 = 8_000_104;
const INSTRUCTION: u32 = 104;
const TIMEOUT: Duration = Duration::from_secs(30);

/// What `f` takes a file for.
#[derive(Clone, Copy)]
pub enum FileKind {
    Data,
    Code,
}

/// Writes a seed. Helpers that prepare cells only set the 1 bits, so they need
/// cells that are still 0, and they have to stand where they really run.
#[derive(Clone)]
pub struct Seed {
    text: String,
    fresh: u32,
    slot: u128,
}

impl Seed {
    pub fn new() -> Self {
        let mut seed = Self {
            text: String::new(),
            fresh: FRESH,
            slot: 0,
        };
        seed.run(format!("n{ONE},0,0;"));
        for (at, letter) in [(A, 'A'), (B, 'B'), (C, 'C'), (D, 'D')] {
            seed.number(at, u32::from(letter), 8);
        }
        seed.number(SLOT_POINTER, SLOT, 32);
        seed
    }

    /// Like `new`, with the boot phase already over and the border at `BORDER`.
    pub fn after_boot() -> Self {
        let mut seed = Self::new();
        seed.run(format!("g{BORDER};"));
        seed
    }

    /// Adds seed instructions as they are.
    pub fn run(&mut self, instructions: impl AsRef<str>) -> &mut Self {
        self.text.push_str(instructions.as_ref());
        self.text.push('\n');
        self
    }

    /// `count` cells that nothing else uses.
    pub fn fresh(&mut self, count: u32) -> u32 {
        let at = self.fresh;
        self.fresh += count;
        at
    }

    /// Stores a number, lowest bit first.
    pub fn number(&mut self, at: u32, value: u32, bits: u32) -> &mut Self {
        self.ones(at, u128::from(value), bits)
    }

    /// Sets the cells where `value` has a 1 bit.
    fn ones(&mut self, at: u32, value: u128, bits: u32) -> &mut Self {
        for bit in 0..bits {
            if value >> bit & 1 == 1 {
                self.run(format!("n{},0,0;", at + bit));
            }
        }
        self
    }

    /// Stores bytes, 8 cells each. The 0 byte after them is already there.
    pub fn bytes(&mut self, at: u32, bytes: &[u8]) -> &mut Self {
        for (cell, byte) in (at..).step_by(8).zip(bytes) {
            self.number(cell, u32::from(*byte), 8);
        }
        self
    }

    /// A fresh pointer to `target`.
    pub fn pointer(&mut self, target: u32) -> u32 {
        let at = self.fresh(32);
        self.number(at, target, 32);
        at
    }

    /// Stores one instruction the way `a` wants it.
    pub fn store(&mut self, at: u32, instruction: &str) -> &mut Self {
        self.ones(at, encode(instruction), INSTRUCTION)
    }

    /// Stores one instruction in fresh cells and returns the operand for `a`.
    pub fn stored(&mut self, instruction: &str) -> u32 {
        let at = self.fresh(INSTRUCTION);
        self.store(at, instruction).pointer(at)
    }

    /// Lets the seed append these instructions with `a`.
    pub fn append(&mut self, instructions: impl AsRef<str>) -> &mut Self {
        for instruction in instructions.as_ref().split_terminator(';') {
            let bits = encode(instruction);
            for bit in 0..INSTRUCTION {
                let input = match (self.slot >> bit & 1, bits >> bit & 1) {
                    (0, 1) => ZERO,
                    (1, 0) => ONE,
                    _ => continue,
                };
                self.run(format!("n{},{input},{input};", SLOT + bit));
            }
            self.slot = bits;
            self.run(format!("a{SLOT_POINTER};"));
        }
        self
    }

    /// `d k` and the instructions behind it.
    pub fn define(&mut self, k: u32, instructions: impl AsRef<str>) -> &mut Self {
        self.run(format!("d{k};")).append(instructions)
    }

    /// Opens a file with `f` and returns the cell that says if it worked.
    pub fn open(&mut self, name: impl AsRef<[u8]>, kind: FileKind) -> u32 {
        let name = name.as_ref();
        let length = u32::try_from(name.len()).unwrap();
        let at = self.fresh(8 * (length + 1));
        let worked = self.fresh(1);
        let is_code = match kind {
            FileKind::Data => ZERO,
            FileKind::Code => ONE,
        };
        self.bytes(at, name)
            .run(format!("f{at},{worked},{is_code};"));
        worked
    }

    pub fn open_code(&mut self, name: impl AsRef<[u8]>) -> u32 {
        self.open(name, FileKind::Code)
    }

    pub fn open_data(&mut self, name: impl AsRef<[u8]>) -> u32 {
        self.open(name, FileKind::Data)
    }

    /// Prints a cell as the character 0 or 1.
    pub fn show(&mut self, cell: u32) -> &mut Self {
        let not = self.fresh(1);
        let digit = self.fresh(8);
        self.number(digit, u32::from('0'), 8).run(format!(
            "n{not},{cell},{ONE};n{digit},{not},{ONE};o{digit};"
        ))
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn count(&self) -> usize {
        self.text.matches(';').count()
    }
}

/// Op, a, b and c as the 104 bits of the contract. The `;` is optional.
fn encode(instruction: &str) -> u128 {
    let (op, operands) = instruction.trim_end_matches(';').split_at(1);
    let mut bits = u128::from(op.as_bytes()[0]);
    let operands = operands.split(',').filter(|operand| !operand.is_empty());
    for (operand, shift) in operands.zip([8, 40, 72]) {
        let operand: u32 = operand.parse().unwrap();
        bits |= u128::from(operand) << shift;
    }
    bits
}

/// A temporary folder with the files of one test. Gone when dropped.
pub struct World {
    folder: PathBuf,
}

impl World {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let folder = env::temp_dir().join(format!(
            "eso-core-{}-{}-{}",
            process::id(),
            time.as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&folder).unwrap();
        Self { folder }
    }

    pub fn path(&self) -> &Path {
        &self.folder
    }

    pub fn file(&self, name: impl AsRef<Path>, content: impl AsRef<[u8]>) -> &Self {
        fs::write(self.folder.join(name), content).unwrap();
        self
    }

    pub fn folder(&self, name: impl AsRef<Path>) -> &Self {
        fs::create_dir(self.folder.join(name)).unwrap();
        self
    }

    /// The binary, ready to run in the folder. Arguments are still missing.
    pub fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_eso-core"));
        command.current_dir(&self.folder).stdin(Stdio::null());
        command
    }

    /// Runs a seed with an empty main program.
    pub fn run(&self, seed: &Seed) -> Outcome {
        self.run_main(seed, b"")
    }

    pub fn run_main(&self, seed: &Seed, main: &[u8]) -> Outcome {
        self.run_bytes(seed.text().as_bytes(), main)
    }

    pub fn run_bytes(&self, seed: &[u8], main: &[u8]) -> Outcome {
        self.file("base.seed", seed).file("main.eso", main);
        self.run_arguments(&["base.seed", "main.eso"])
    }

    pub fn run_arguments(&self, arguments: &[&str]) -> Outcome {
        let mut command = self.command();
        command.args(arguments);
        finish(&mut command)
    }
}

impl Drop for World {
    fn drop(&mut self) {
        match fs::remove_dir_all(&self.folder) {
            Err(error) if error.kind() != ErrorKind::NotFound && !thread::panicking() => {
                panic!("can not remove {}: {error}", self.folder.display())
            }
            _ => {}
        }
    }
}

/// Runs a command to its end, with both outputs captured.
pub fn finish(command: &mut Command) -> Outcome {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).unwrap();
        bytes
    });
    let (stderr, code) = stderr_and_code(&mut child);
    Outcome {
        stdout: reader.join().unwrap(),
        stderr,
        code,
    }
}

/// Waits for a child whose stdout is somebody else's business.
pub fn stderr_and_code(child: &mut Child) -> (String, Option<i32>) {
    let mut stderr = child.stderr.take().unwrap();
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).unwrap();
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let status = wait(child);
    (reader.join().unwrap(), status.code())
}

fn wait(child: &mut Child) -> ExitStatus {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if start.elapsed() > TIMEOUT {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("still running after {TIMEOUT:?}");
        }
        thread::sleep(Duration::from_millis(1));
    }
}

pub struct Outcome {
    pub stdout: Vec<u8>,
    pub stderr: String,
    pub code: Option<i32>,
}

impl Outcome {
    #[track_caller]
    pub fn exits(&self, code: i32, stdout: impl AsRef<[u8]>, stderr: &str) {
        let expected = stdout.as_ref();
        assert_eq!(
            (
                self.stdout.escape_ascii().to_string(),
                self.stderr.as_str(),
                self.code
            ),
            (expected.escape_ascii().to_string(), stderr, Some(code)),
            "stdout, stderr, exit code"
        );
    }

    /// Exit 0, nothing on stderr.
    #[track_caller]
    pub fn prints(&self, stdout: impl AsRef<[u8]>) {
        self.exits(0, stdout, "");
    }

    /// Exit 1 with this message and nothing on stdout.
    #[track_caller]
    pub fn fails(&self, message: &str) {
        self.prints_and_fails("", message);
    }

    #[track_caller]
    pub fn prints_and_fails(&self, stdout: impl AsRef<[u8]>, message: &str) {
        self.exits(1, stdout, &format!("error: {message}\n"));
    }
}

/// Runs a seed alone, without files and with an empty main program.
pub fn run(seed: &Seed) -> Outcome {
    World::new().run(seed)
}

/// Runs a seed given as plain text.
pub fn run_text(seed: impl AsRef<[u8]>) -> Outcome {
    World::new().run_bytes(seed.as_ref(), b"")
}

/// A file that opens but can not be read, where the system has one.
pub fn unreadable() -> Option<&'static str> {
    let name = "/proc/self/mem";
    let mut file = File::open(name).ok()?;
    file.read(&mut [0]).is_err().then_some(name)
}
