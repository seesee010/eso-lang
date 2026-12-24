// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Level 9 of the tower: the lines without `#` become a C program.

mod common;
mod terms;
mod tower;

use std::fmt::Write;
use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, process};

use common::Outcome;
use terms::term;
use tower::Random;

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

fn compile(program: impl AsRef<[u8]>) -> Outcome {
    static SEED: OnceLock<String> = OnceLock::new();
    let seed = SEED.get_or_init(|| {
        // Base opens base/base.eso, starting from the current folder.
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        env::set_current_dir(root).expect("the repository is there");
        tower::compile("9-c.sc", include_str!("../../seed/base.sc"))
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
fn run_c_to_end(c: &str) -> (i32, String, String) {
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
fn program(text: &str, now: &str, later: &str) {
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
fn fails(program: &str, message: &str) {
    compile(program).ends_with(1, format!("error: {message}\n"));
}

#[test]
fn five_and_three_is_a_program_that_prints_eight() {
    program("!> 5 + 3", "", "8\n");
}

#[test]
fn a_program_has_variables_loops_and_definitions() {
    let text = "x <~ 40\nx <~ x + 2\n!> x\n\
                s <~ 0\n@> i : 1..10 { s <~ s + i }\n!> s\n\
                f $a :=> { ^ $a + 1 }\n!> f 41\n\
                g $a :=> { !> $a }\ng 7\n\
                x <~ 5\n!> x.0\n!> x.1\n";
    program(text, "", "42\n55\n42\n7\n1\n0\n");
}

#[test]
fn lines_with_a_hash_run_before_the_program_is_written() {
    let text = "f $a :=> { ^ $a + 1 }\n# !> 1 + 1\n!> f 2\n# !> f 3\n";
    program(text, "2\n4\n", "3\n");
}

#[test]
fn a_program_can_compare() {
    program(
        "!> 0 - 1 < 1\n!> 7 == 7\n!> 7 != 7\n!> 2 >= 3",
        "",
        "1\n1\n0\n0\n",
    );
}

#[test]
fn a_program_decides_while_it_runs() {
    let mut random = Random(0x0e50_000b);
    let mut text =
        String::from("sign $n :=> {\n  ?> $n < 0 { ^ 0 - 1 }\n  ?> $n == 0 { ^ 0 }\n  ^ 1\n}\n");
    let mut expected = String::new();
    for _ in 0..30 {
        text.push_str("!> sign (");
        let value = term(&mut random, 2, &mut text);
        text.push_str(")\n");
        writeln!(expected, "{}", value.signum()).unwrap();
    }
    text.push_str("y <~ 0\n?> y { !> 1 }\n?> 1 { z <~ 5 }\n!> z\n");
    expected.push_str("5\n");
    program(&text, "", &expected);
}

#[test]
fn a_program_loops_while_it_runs() {
    let text = "s <~ 0\nn <~ 0\n@> n < 100 { n <~ n + 1; s <~ s + n }\n!> s\n\
                x <~ 3\n@> x > 0 { !> x; x <~ x - 1 }\n";
    program(text, "", "5050\n3\n2\n1\n");
}

#[test]
fn a_program_can_call_itself() {
    let fact = "fact $n :=> {\n  ?> $n == 0 { ^ 1 }\n  ^ $n * fact ($n - 1)\n}\n";
    let fib = "fib $n :=> {\n  ?> $n < 2 { ^ $n }\n  ^ fib ($n - 1) + fib ($n - 2)\n}\n";
    let text = format!("{fact}{fib}x <~ 10\n!> fact x\n!> fact 12\n!> fib 15\n");
    program(&text, "", "3628800\n479001600\n610\n");
}

#[test]
fn a_program_that_calls_itself_too_deeply_stops() {
    let down = "down $n :=> {\n  ?> $n == 0 { ^ 7 }\n  ^ down ($n - 1)\n}\n";
    let output = compile(format!("{down}!> down 127\n!> down 128\n")).output;
    let output = String::from_utf8(output).unwrap();
    let (code, printed, errors) = run_c_to_end(&output);
    assert_eq!((code, printed.as_str()), (1, "7\n"));
    assert_eq!(errors, "error: this calls itself too deeply\n");
}

#[test]
fn a_program_prints_texts() {
    let text = "!> \"Hello, world!\"\nt <~ \"eso\"\n!> t\n!> \"\"\n\
                n <~ 2\n@> n > 0 { !> \"tick\"; n <~ n - 1 }\n";
    program(text, "", "Hello, world!\neso\n\ntick\ntick\n");
}

#[test]
fn without_lines_for_the_program_there_is_no_c() {
    compile("# !> 1").prints("1\n");
    compile("f $a :=> { ^ $a + 1 }\n# !> f 1").prints("2\n");
}

#[test]
fn arithmetic_in_the_program_is_right() {
    let mut random = Random(0x0e50_0009);
    let mut text = String::from("!> 0 - 2147483647 - 1\n");
    let mut expected = String::from("-2147483648\n");
    for _ in 0..40 {
        text.push_str("!> ");
        let value = term(&mut random, 3, &mut text);
        text.push('\n');
        writeln!(expected, "{value}").unwrap();
    }
    program(&text, "", &expected);
}

#[test]
fn the_program_and_compiling_do_not_share_variables() {
    let now = "was made while compiling, the program can not see it";
    let later = "only exists when the program runs";
    fails("# x <~ 1 + 1\n!> x", &format!("line 2: 'x' {now}"));
    fails("# x <~ 3\nx <~ 4", &format!("line 2: 'x' {now}"));
    fails("x <~ 1 + 1\n# !> x", &format!("line 2: 'x' {later}"));
    fails("x <~ 3\n# x <~ 4", &format!("line 2: 'x' {later}"));
}

#[test]
fn the_code_of_a_program_has_a_limit() {
    // `!> 1` needs three entries, `x <~ 1` two and `x` one. There is room for
    // 16383 of them.
    let full = "!> 1\n".repeat(5460) + "x <~ 1\nx\n";
    let outcome = compile(&full);
    assert_eq!(outcome.end, Ok(0));
    fails(
        &(full + "x\n"),
        "line 5463: this program needs too much code",
    );
}
