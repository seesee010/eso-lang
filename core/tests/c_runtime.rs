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

#[test]
fn nand_has_the_right_table() {
    let mut code = String::from("int main(void) {\n  m[1] = !(m[0] & m[0]);\n");
    for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let _ = writeln!(code, "  m[8] = !(m[{a}] & m[{b}]);");
        code += "  (void)putchar(byte(8));\n";
    }
    code += "  return 0;\n}\n";
    Program::new(&[], &code).expect("", b"", &ok(&[1, 1, 1, 0]));
}

/// A program with one case per function of the header that takes a cell. The
/// address of the case is read from `argv[1]` as `letter` and number.
const EDGES: &str = "
int main(int argc, char **argv) {
  uint32_t at = argc > 1 ? (uint32_t)strtoul(argv[1] + 1, NULL, 10) : 0u;
  eso_set(0, 32, at);
  switch (argc > 1 ? argv[1][0] : ' ') {
  case 'r': m[40] = m[addr(0)]; break;
  case 'w': m[addr(0)] = m[40]; break;
  case 'a': m[40] = m[addr(at)]; break;
  case 'b': (void)putchar(byte(at)); break;
  case 'g': eso_getchar(at); break;
  case 'i': eso_set_int(at, eso_get_int(at)); break;
  case 'I': eso_set_int(at, -1); break;
  case 't': eso_set_bit(at, eso_get_bit(at)); break;
  case 'T': eso_set_bit(at, 1); break;
  default: return 2;
  }
  return 0;
}
";

#[test]
fn edges_of_the_world() {
    for (defines, cells) in [(&[][..], CELLS), (&["-DESO_CELLS=100"][..], 100)] {
        let program = Program::new(defines, EDGES);
        // letter, cells it touches, output for a good address
        let cases = [
            ("r", 1, &b""[..]),
            ("w", 1, b""),
            ("a", 32, b""),
            ("b", 8, b"\0"),
            ("g", 9, b""),
            ("i", 32, b""),
            ("I", 32, b""),
            ("t", 1, b""),
            ("T", 1, b""),
        ];
        for (letter, width, output) in cases {
            let last = cells - width;
            program.expect(&format!("{letter}{last}"), b"", &ok(output));
            // From the first bad address on, `cells` is the first missing cell.
            let first = format!("{letter}{}", last + 1);
            program.expect(&first, b"", &outside(cells));
            for wild in [cells, cells + 1, 1 << 31, u32::MAX - 7, u32::MAX] {
                program.expect(&format!("{letter}{wild}"), b"", &outside(wild));
            }
        }
    }
}

#[test]
fn a_wild_world_size_does_not_compile() {
    let folder = Folder::new();
    let source = folder.write(
        "bad.c",
        "#include \"eso_rt.h\"\nint main(void) { return 0; }\n",
    );
    for compiler in compilers() {
        for size in ["0", "4294967296"] {
            let mut command = Command::new(&compiler[0]);
            command
                .args(&compiler[1..])
                .args(["-std=c99", "-fsyntax-only", "-I", INCLUDE])
                .arg(format!("-DESO_CELLS={size}"))
                .arg(&source);
            let result = run(&mut command, b"", COMPILE_LIMIT);
            assert_ne!(result.code, Some(0), "{command:?}");
            assert!(
                result.stderr.contains("ESO_CELLS must be"),
                "{}",
                result.stderr
            );
        }
    }
}

/// Copies stdin to stdout, then prints the character and the flag at the end.
const COPY: &str = "
int main(void) {
  m[1] = !(m[0] & m[0]);
L1:
  eso_getchar(60);
  if (m[68]) goto L2;
  (void)putchar(byte(60));
  if (m[1]) goto L1;
L2:
  eso_getchar(60);
  (void)putchar(byte(60));
  (void)putchar(m[68]);
  return 0;
}
";

#[test]
fn every_byte_and_the_end_flag() {
    let program = Program::new(&[], COPY);
    let all: Vec<u8> = (0..=255).collect();
    program.expect("", &all, &ok(&[&all[..], &[0, 1]].concat()));
    program.expect("", b"", &ok(&[0, 1]));
}

/// The flag is written, not only set, and the byte before it is cleared.
#[test]
fn input_overwrites_all_nine_cells() {
    let code = "int main(void) {\n\
                \x20 eso_set(60, 9, 0x1ffu);\n\
                \x20 eso_getchar(60);\n\
                \x20 (void)putchar(byte(60));\n\
                \x20 (void)putchar(m[68]);\n\
                \x20 eso_set(60, 9, 0x0ffu);\n\
                \x20 eso_getchar(60);\n\
                \x20 (void)putchar(byte(60));\n\
                \x20 (void)putchar(m[68]);\n\
                \x20 return 0;\n\
                }\n";
    Program::new(&[], code).expect("", b"\x05", &ok(&[5, 0, 0, 1]));
}

#[cfg(unix)]
#[test]
fn a_read_error_is_not_the_end() {
    let program = Program::new(&[], COPY);
    for (name, binary) in &program.binaries {
        // Opening a directory works, reading it fails.
        let folder = File::open(std::env::temp_dir()).unwrap();
        let outcome = run_from(&mut Command::new(binary), folder, RUN_LIMIT);
        assert_eq!(outcome, failed(b"", "can not read a file (0)"), "{name}");
    }
}

/// Each number goes cells -> `int32_t` -> cells, and is also printed by C.
#[test]
fn int_bridge() {
    let mut random = Random(0x0e50_0e50);
    let mut values = vec![0, 1, u32::MAX, 1 << 31, (1 << 31) - 1, (1 << 31) + 1, 2];
    values.extend((0..1000).map(|_| random.next()));

    let code = "#include <inttypes.h>\n\
                int main(void) {\n\
                \x20 m[1] = !(m[0] & m[0]);\n\
                L1:\n\
                \x20 eso_getchar(100);\n\
                \x20 if (m[108]) goto L2;\n\
                \x20 eso_getchar(108);\n\
                \x20 eso_getchar(116);\n\
                \x20 eso_getchar(124);\n\
                \x20 {\n\
                \x20   int32_t v = eso_get_int(100);\n\
                \x20   eso_set_int(200, v);\n\
                \x20   (void)printf(\"%\" PRId32 \"\\n\", v);\n\
                \x20 }\n\
                \x20 (void)putchar(byte(200));\n\
                \x20 (void)putchar(byte(208));\n\
                \x20 (void)putchar(byte(216));\n\
                \x20 (void)putchar(byte(224));\n\
                \x20 if (m[1]) goto L1;\n\
                L2:\n\
                \x20 return 0;\n\
                }\n";
    let input: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut output = Vec::new();
    for v in &values {
        output.extend(format!("{}\n", v.cast_signed()).bytes());
        output.extend(v.to_le_bytes());
    }
    Program::new(&[], code).expect("", &input, &ok(&output));
}

#[test]
fn bit_bridge() {
    let code = "int main(void) {\n\
                \x20 eso_set_bit(8, 1);\n\
                \x20 (void)putchar((int)eso_get_bit(8));\n\
                \x20 eso_set_bit(8, 0);\n\
                \x20 (void)putchar((int)eso_get_bit(8));\n\
                \x20 eso_set_bit(8, 0x80000000u);\n\
                \x20 (void)putchar(m[8]);\n\
                \x20 (void)putchar(m[7] | m[9]);\n\
                \x20 return 0;\n\
                }\n";
    Program::new(&[], code).expect("", b"", &ok(&[1, 0, 1, 0]));
}

#[test]
fn the_end_gives_the_exit_code() {
    for code in [0, 7, 255] {
        let main = format!("int main(void) {{\n  (void)putchar('A');\n  eso_end({code});\n}}\n");
        let expected = Outcome {
            code: Some(code),
            ..ok(b"A")
        };
        Program::new(&[], &main).expect("", b"", &expected);
    }
}

/// Once lost at the last flush, once long before it.
#[cfg(target_os = "linux")]
#[test]
fn the_end_notices_lost_output() {
    for count in [1, 1_000_000] {
        let main = format!(
            "int main(void) {{\n\
             \x20 for (long i = 0; i < {count}; i++) (void)putchar('A');\n\
             \x20 eso_end(0);\n\
             }}\n"
        );
        for (name, binary) in &Program::new(&[], &main).binaries {
            let folder = Folder::new();
            let errors = folder.0.join("errors");
            let mut command = Command::new(binary);
            command
                .stdin(Stdio::null())
                .stdout(File::options().write(true).open("/dev/full").unwrap())
                .stderr(File::create(&errors).unwrap());
            let status = finish(&mut command, RUN_LIMIT);
            assert_eq!(status.code(), Some(1), "{name}");
            let text = fs::read_to_string(&errors).unwrap();
            assert_eq!(text, "error: can not write (0)\n", "{name}");
        }
    }
}

#[test]
fn output_comes_before_the_error() {
    let code = format!(
        "int main(void) {{\n\
         {}\
         \x20 m[101] = 1;\n\
         \x20 m[106] = 1;\n\
         \x20 (void)putchar(byte(100));\n\
         \x20 m[20] = m[addr(40)];\n\
         \x20 (void)putchar(byte(100));\n\
         \x20 return m[20];\n\
         }}\n",
        set32(40, u32::MAX)
    );
    let error = "address outside of the world (4294967295)";
    let program = Program::new(&[], &code);
    program.expect("", b"", &failed(b"B", error));

    // Into one file, so that the order is visible too.
    for (name, binary) in &program.binaries {
        let folder = Folder::new();
        let path = folder.0.join("both");
        let file = File::create(&path).unwrap();
        let mut command = Command::new(binary);
        command
            .stdin(Stdio::null())
            .stdout(file.try_clone().unwrap())
            .stderr(file);
        let status = finish(&mut command, RUN_LIMIT);
        assert_eq!(status.code(), Some(1), "{name}");
        let both = fs::read_to_string(&path).unwrap();
        assert_eq!(both, format!("Berror: {error}\n"), "{name}");
    }
}
