//! Tests for `c/eso_rt.h`, the C part. They write small C programs in the style
//! that base generates, compile them with real C compilers and run them. The
//! differential tests run the same instructions in the Rust core as well.

use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

const CORE: &str = env!("CARGO_BIN_EXE_eso-core");
const INCLUDE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/c");
const CELLS: u32 = 16_777_216;

const WARNINGS: [&str; 6] = [
    "-std=c99",
    "-Wall",
    "-Wextra",
    "-Wconversion",
    "-Wpedantic",
    "-Werror",
];
const OPTIMIZED: &[&str] = &["-O2"];
const SANITIZED: &[&str] = &[
    "-O1",
    "-g",
    "-fsanitize=address,undefined",
    "-fno-sanitize-recover=all",
];

const COMPILE_LIMIT: Duration = Duration::from_secs(120);
const RUN_LIMIT: Duration = Duration::from_secs(20);

// ---- Running things ----

/// A folder of its own, removed when the test ends, also when it fails.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("eso-c-runtime-{}-{n}", std::process::id());
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                // Left over from a killed run with the same process id.
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => panic!("can not create {}: {e}", path.display()),
            }
        }
    }

    fn write(&self, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, content).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: String,
}

/// Run a command to its end, but not longer than `limit`.
fn finish(command: &mut Command, limit: Duration) -> ExitStatus {
    let mut child = command
        .spawn()
        .unwrap_or_else(|e| panic!("can not start {command:?}: {e}"));
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{command:?} did not end within {limit:?}");
        }
        sleep(Duration::from_millis(1));
    }
}

/// Input and output go through files, so a full pipe can not block anyone.
fn run(command: &mut Command, input: &[u8], limit: Duration) -> Outcome {
    let folder = Folder::new();
    let stdin = folder.write("in", input);
    run_from(command, File::open(stdin).unwrap(), limit)
}

fn run_from(command: &mut Command, stdin: File, limit: Duration) -> Outcome {
    let folder = Folder::new();
    let (stdout, stderr) = (folder.0.join("out"), folder.0.join("err"));
    command
        .stdin(stdin)
        .stdout(File::create(&stdout).unwrap())
        .stderr(File::create(&stderr).unwrap());
    let status = finish(command, limit);
    Outcome {
        code: status.code(),
        stdout: fs::read(stdout).unwrap(),
        stderr: String::from_utf8_lossy(&fs::read(stderr).unwrap()).into_owned(),
    }
}

/// `$CC` or `cc`, and also gcc and clang if they are there. Two names for the
/// same compiler count once.
fn compilers() -> Vec<Vec<String>> {
    let cc = std::env::var("CC").unwrap_or_default();
    let mut main: Vec<String> = cc.split_whitespace().map(String::from).collect();
    if main.is_empty() {
        main.push("cc".into());
    }
    let first = version(&main);
    assert!(
        first.is_some(),
        "no C compiler: `{}` does not run. Install one or set CC.",
        main.join(" ")
    );
    let mut seen = vec![first];
    let mut all = vec![main];
    for name in ["gcc", "clang"] {
        let command = vec![name.to_string()];
        let version = version(&command);
        if version.is_some() && !seen.contains(&version) {
            seen.push(version);
            all.push(command);
        }
    }
    all
}

/// The version text without the first word, which is only the called name.
fn version(compiler: &[String]) -> Option<String> {
    let output = Command::new(&compiler[0])
        .args(&compiler[1..])
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let rest = text.split_once(' ').map_or("", |(_, rest)| rest);
    output.status.success().then(|| rest.to_string())
}

/// One C source, compiled by every compiler, optimized and with sanitizers.
struct Program {
    binaries: Vec<(String, PathBuf)>,
    _folder: Folder,
}

impl Program {
    /// `defines` such as `-DESO_CELLS=64`, `code` is everything after the include.
    fn new(defines: &[&str], code: &str) -> Self {
        let folder = Folder::new();
        let text = format!("#include \"eso_rt.h\"\n\n{code}");
        let source = folder.write("program.c", &text);
        let mut binaries = Vec::new();
        for compiler in compilers() {
            for mode in [OPTIMIZED, SANITIZED] {
                let binary = folder.0.join(format!("program{}", binaries.len()));
                let mut command = Command::new(&compiler[0]);
                command
                    .args(&compiler[1..])
                    .args(WARNINGS)
                    .args(mode)
                    .args(defines)
                    .args([OsStr::new("-I"), OsStr::new(INCLUDE), OsStr::new("-o")])
                    .args([&binary, &source]);
                let result = run(&mut command, b"", COMPILE_LIMIT);
                assert!(
                    result.code == Some(0) && result.stderr.is_empty(),
                    "{command:?} failed:\n{}\n{}",
                    result.stderr,
                    excerpt(&text)
                );
                binaries.push((format!("{} {}", compiler.join(" "), mode[0]), binary));
            }
        }
        Self {
            binaries,
            _folder: folder,
        }
    }

    /// Run every binary and compare. `case` ends up in `argv[1]`.
    fn expect(&self, case: &str, input: &[u8], expected: &Outcome) {
        for (name, binary) in &self.binaries {
            let outcome = run(Command::new(binary).arg(case), input, RUN_LIMIT);
            assert_eq!(&outcome, expected, "{name}, case {case:?}");
        }
    }
}

fn excerpt(text: &str) -> String {
    text.lines().take(60).collect::<Vec<_>>().join("\n")
}

fn ok(stdout: &[u8]) -> Outcome {
    Outcome {
        code: Some(0),
        stdout: stdout.to_vec(),
        stderr: String::new(),
    }
}

fn failed(stdout: &[u8], message: &str) -> Outcome {
    Outcome {
        code: Some(1),
        stdout: stdout.to_vec(),
        stderr: format!("error: {message}\n"),
    }
}

fn outside(at: u32) -> Outcome {
    failed(b"", &format!("address outside of the world ({at})"))
}

/// xorshift32, so that every run sees the same values.
struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// A number from `low` up to and without `high`.
    fn within(&mut self, low: u32, high: u32) -> u32 {
        low + self.next() % (high - low)
    }
}

// ---- The header alone ----

/// C code that sets a number of 32 cells.
fn set32(at: u32, value: u32) -> String {
    (0..32).fold(String::new(), |mut text, i| {
        let _ = writeln!(text, "  m[{}] = {};", at + i, value >> i & 1);
        text
    })
}

#[test]
fn unused_parts_give_no_warnings() {
    Program::new(&[], "int main(void) { return 0; }\n").expect("", b"", &ok(b""));
    Program::new(&["-DESO_CELLS=1"], "int main(void) { return m[0]; }\n").expect("", b"", &ok(b""));
}

/// C blocks bring their own headers, before or after ours.
#[test]
fn works_next_to_other_headers() {
    let code = "#include <errno.h>\n#include <math.h>\n#include <string.h>\n#include <time.h>\n\
                #include \"eso_rt.h\"\n\
                int main(void) { return m[0]; }\n";
    Program::new(&[], code).expect("", b"", &ok(b""));
}

#[test]
fn the_five_kinds_of_lines() {
    // 'A' = 65 is built bit by bit, then copied to 50 through a pointer.
    let code = format!(
        "static void f31(void);\n\
         static void f31(void) {{\n\
         {}\
         \x20 m[12] = !(m[4] & m[5]);\n\
         \x20 m[13] = !(m[12] & m[12]);\n\
         \x20 m[20] = m[12];\n\
         \x20 m[26] = m[12];\n\
         \x20 m[50] = m[addr(100)];\n\
         \x20 m[addr(140)] = m[26];\n\
         \x20 if (m[13]) goto L7;\n\
         \x20 (void)putchar(byte(50));\n\
         \x20 if (m[12]) goto L8;\n\
         L7:\n\
         \x20 m[51] = !(m[0] & m[0]);\n\
         \x20 (void)putchar(byte(50));\n\
         L8:\n\
         \x20 return;\n\
         }}\n\
         int main(void) {{\n\
         \x20 f31();\n\
         \x20 f31();\n\
         \x20 return 0;\n\
         }}\n",
        set32(100, 20) + &set32(140, 56)
    );
    Program::new(&[], &code).expect("", b"", &ok(b"AA"));
}
