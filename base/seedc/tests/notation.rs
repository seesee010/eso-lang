// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the notation of seedc means, checked by running the seeds.

mod common;

use std::fmt::Write;

use common::Outcome;
use seedc::Source;

const NAME: &str = "test.sc";

fn compile(text: &str) -> Result<String, String> {
    let source = Source { name: NAME, text };
    seedc::compile(&[source]).map_err(|error| error.to_string())
}

fn run(text: &str) -> Outcome {
    let seed = compile(text).expect("the text compiles");
    common::run(&seed, "")
}

#[track_caller]
fn fails(text: &str, message: &str) {
    assert_eq!(compile(text), Err(format!("{NAME}:{message}")));
}

/// Prints one of two letters, depending on a cell.
const SHOW: &str = "
    cells yes 8 = 'Y'
    cells no 8 = 'N'
    macro show cell { if cell { output yes } else { output no } }
";

fn shows(text: &str, output: &str) {
    run(&format!("{SHOW}{text}")).prints(output);
}

#[test]
fn nothing_compiles_to_a_program_that_ends() {
    run("").prints("");
    run("-- only a comment").prints("");
}

#[test]
fn cells_start_with_their_value() {
    run("cells a 8 = 'A'; output a").prints("A");
    run("cells a 8; output a").prints("\0");
    run("cells a 8 = '\\0'; output a").prints("\0");
    shows("cells a = 1; cells b; show a; show b", "YN");
}

#[test]
fn small_cells_fill_the_gaps_before_large_ones() {
    // `b` has to begin at 64, so `c` fits in front of it, at 8. 64 - 8 is '8'.
    run("cells a; cells b 64; cells c 8; cells d 8 = b - c; output d").prints("8");
}

#[test]
fn cells_start_at_a_multiple_of_their_count() {
    let code = "cells a; cells b 5; cells c 32; cells d 3; cells e 33";
    for (name, count) in [("a", 1), ("b", 8), ("c", 32), ("d", 4), ("e", 64)] {
        for bit in 0..6 {
            // The address itself is known while compiling.
            let test = format!("{code}; const odd = {name} % {count} >> {bit} & 1; show odd");
            shows(&test, "N");
        }
    }
}

#[test]
fn a_text_ends_with_a_0() {
    let code = r#"text t "a\"\\\n"; output t; output t.8; output t.16; output t.24; output t.32"#;
    run(code).prints("a\"\\\n\0");
}

#[test]
fn arithmetic_follows_the_usual_order() {
    for (expression, value) in [
        ("1 + 2 * 3", 7),
        ("(1 + 2) * 3", 9),
        ("10 - 3 - 2", 5),
        ("7 / 2 * 2", 6),
        ("17 % 5", 2),
        ("12 >> 1 + 1", 3),
        ("13 >> 1 & 3", 2),
        ("1 >> 32", 0),
        ("4.2 * 3", 10),
        ("4294967295 - 4294967290", 5),
    ] {
        run(&format!("cells a 8 = {expression}; output a")).prints([value]);
    }
}

#[test]
fn if_takes_one_of_two_ways() {
    shows("show one; show zero", "YN");
    shows("if one { output yes }; if zero { output no }", "Y");
    shows("if one { if zero { output no } else { output yes } }", "Y");
}

#[test]
fn a_loop_runs_until_somebody_leaves() {
    let count =
        "cells a; cells b; loop { output yes; leave b; nand b a a; nand b b b; nand a zero zero }";
    shows(count, "YYY");
    // Only the innermost loop ends.
    shows(
        "loop { loop { leave one; output no }; output yes; leave one }",
        "Y",
    );
}

#[test]
fn repeat_counts_from_0() {
    run("repeat i 4 { cells a 8 = '0' + i; output a }").prints("0123");
    run("repeat i 0 { quit one }").prints("");
}

#[test]
fn procs_can_be_used_before_they_are_defined() {
    shows(
        "call b; call a; call b
         proc a { output yes }
         proc b { output no; call a }",
        "NYYNY",
    );
}

#[test]
fn code_does_not_run_on_into_a_proc() {
    shows("proc a { output no }; output yes", "Y");
}

#[test]
fn a_macro_can_not_see_who_uses_it() {
    fails(
        "macro m { output local }\nproc p { cells local 8; m }",
        "1: 'local' is not defined",
    );
    fails(
        "macro m { leave one }\nloop { m }",
        "1: there is no loop to leave",
    );
}

#[test]
fn every_use_of_a_macro_has_its_own_cells() {
    shows(
        "macro once { cells used; if used { output no } else { output yes }; nand used zero zero }
         once; once",
        "YY",
    );
}

#[test]
fn names_of_a_block_end_with_it() {
    fails("if one { cells a }\noutput a", "2: 'a' is not defined");
    shows("cells a = 1; if one { cells a; show a }; show a", "NY");
}

#[test]
fn files_are_one_program() {
    let first = Source {
        name: "1.sc",
        text: "cells a 8 = 'A'",
    };
    let second = Source {
        name: "2.sc",
        text: "output a\noutput b",
    };
    let error = seedc::compile(&[first, second]).unwrap_err();
    assert_eq!(error.to_string(), "2.sc:2: 'b' is not defined");
}

#[test]
fn load_and_store_use_pointers() {
    shows(
        "cells a = 1; cells b; cells p 32 = a; load b p; show b",
        "Y",
    );
    shows("cells a; cells p 32 = a; store p one; show a", "Y");
}

#[test]
fn a_program_can_write_code_and_run_it() {
    // The letter of the instruction, then the cell it is for.
    let code = "cells print 104 = 'o' + yes * 256; cells print_at 32 = print
        cells end 104 = 'e'; cells end_at 32 = end
        define 65535; append print_at; append print_at; append end_at
        run 65535; run 65535";
    shows(code, "YYYY");
}

#[test]
fn a_proc_has_a_number() {
    shows("const P = proc p; run P; proc p { output yes }", "Y");
    fails("const P = proc p", "1: 'p' is not defined");
}

#[test]
fn a_program_can_open_a_file() {
    let code = "text name \"Cargo.toml\"; text no_name \"no such file\"; cells ok
        open no_name ok zero; show ok; open name ok zero; show ok
        cells next 9; input next; output next; close; input next; show next.8";
    shows(code, "NY[Y");
}

#[test]
fn broken_text_is_refused() {
    for (text, message) in [
        ("cells a ~", "1: '~' has no meaning here"),
        ("\ncells 1a", "2: 'a' has no meaning here"),
        ("text a \"b", "1: this text does not end"),
        ("text a \"b\\", "1: this text does not end"),
        ("text a \"\\x\"", "1: '\\x' does not exist"),
        (
            "const a = 'ab'",
            "1: '' needs exactly one character of one byte",
        ),
        (
            "const a = 'ä'",
            "1: '' needs exactly one character of one byte",
        ),
        ("const a = 4294967296", "1: this number is too big"),
        ("const a 1", "1: expected '=', found 1"),
        (
            "const a =",
            "1: expected a number or a cell, found the end of the line",
        ),
        ("text a b", "1: expected a text, found 'b'"),
        ("proc a", "1: expected '{', found the end of the line"),
        ("cells a 8 }", "1: expected a name, found '}'"),
        ("output (1", "1: expected ')', found the end of the line"),
        ("output 1 = 2", "1: expected the end of the line, found '='"),
        ("one = 2", "1: expected the end of the line, found '='"),
        ("\nproc a {\noutput a", "2: this block does not end"),
    ] {
        fails(text, message);
    }
}

#[test]
fn broken_programs_are_refused() {
    for (text, message) in [
        ("output a", "1: 'a' is not defined"),
        ("a 1", "1: 'a' is not defined"),
        ("\ncall a", "2: 'a' is not defined"),
        ("cells a; cells a", "1: 'a' already exists"),
        ("cells one", "1: 'one' already exists"),
        ("proc a { }; proc a { }", "1: 'a' already exists"),
        ("macro nand { }", "1: 'nand' already exists"),
        ("macro loop { }", "1: 'loop' already exists"),
        ("macro m a b a { }", "1: 'a' already exists"),
        ("macro m { }; output m", "1: 'm' is no number and no cell"),
        ("cells a; a 1", "1: 'a' is no macro"),
        ("nand 1 2", "1: 'nand' takes 3 arguments, found 2"),
        ("macro m a { }; m", "1: 'm' takes 1 arguments, found 0"),
        ("leave one", "1: there is no loop to leave"),
        (
            "if one { proc a { } }",
            "1: 'proc' is only allowed outside of blocks",
        ),
        (
            "loop { macro a { } }",
            "1: 'macro' is only allowed outside of blocks",
        ),
        ("const a = 1 - 2", "1: the result does not fit into 32 bits"),
        ("const a = 1 / 0", "1: the result does not fit into 32 bits"),
        ("cells a 0", "1: there have to be cells to reserve"),
        (
            "cells a 8 = 256",
            "1: the value does not fit into these cells",
        ),
        ("cells a 16777217", "1: the world has no cells left"),
        (
            "cells a 8388608; cells b 8388608",
            "1: the world has no cells left",
        ),
        ("macro m { m }; m", "1: this is nested too deep"),
        (
            "repeat i 1048576 { output one }",
            "1: this is more code than the core takes",
        ),
        (
            "repeat i 32769 { loop { } }",
            "1: these are more labels than the core has",
        ),
    ] {
        fails(text, message);
    }
}

#[test]
fn the_largest_values_still_fit() {
    assert!(compile("cells a 8 = 255").is_ok());
    assert!(compile("cells a 32 = 4294967295").is_ok());
    assert!(compile("cells a 8388608").is_ok());
    // These are all cells but the first two.
    let all = "repeat i 23 { cells a (8388608 >> i) }";
    assert!(compile(all).is_ok());
    fails(&format!("{all}; cells b"), "1: the world has no cells left");
    assert!(compile("repeat i 32768 { loop { } }").is_ok());
    let labels = "repeat i 32768 { loop { } }; if one { }";
    fails(labels, "1: these are more labels than the core has");
    // The first cell and the end take one instruction each.
    let seed = compile("repeat i 1048574 { output one }").unwrap();
    common::run(&seed, "").end.unwrap();
    fails(
        "repeat i 1048575 { output one }",
        "1: this is more code than the core takes",
    );
}

#[test]
fn there_are_65536_procs_at_most() {
    let procs = |count| {
        let procs = (0..count).map(|n| format!("proc p{n} {{ }}"));
        procs.collect::<Vec<String>>().join("\n")
    };
    assert!(compile(&procs(65_536)).is_ok());
    fails(
        &procs(65_537),
        "65537: these are more procs than the core has",
    );
}

#[test]
fn blocks_can_be_100_levels_deep() {
    let loops = |count| format!("{}{}", "loop { ".repeat(count), "}".repeat(count));
    assert!(compile(&loops(100)).is_ok());
    fails(&loops(101), "1: this is nested too deep");
    let brackets = |count| format!("output {}1{}", "(".repeat(count), ")".repeat(count));
    assert!(compile(&brackets(100)).is_ok());
    fails(&brackets(101), "1: this is nested too deep");
    // Neither the macro nor the loops alone are too many.
    let both = |count| format!("macro m {{ {} }}\nloop {{ m }}", loops(count));
    assert!(compile(&both(98)).is_ok());
    fails(&both(99), "1: this is nested too deep");
}

#[test]
fn deep_nesting_is_an_error_and_no_crash() {
    let deep =
        |open: &str, close: &str| format!("{}{}", open.repeat(100_000), close.repeat(100_000));
    fails(&deep("loop { ", "}"), "1: this is nested too deep");
    fails(
        &format!("output {}", deep("(", ")")),
        "1: this is nested too deep",
    );
    fails(
        &format!("output 1{}", " + 1".repeat(100_000)),
        "1: this is nested too deep",
    );
    // Each macro is fine alone, but together they have 9900 levels.
    let mut macros = String::from("macro m0 { }\n");
    for n in 1..100 {
        let (open, close) = ("loop { ".repeat(98), "}".repeat(98));
        writeln!(macros, "macro m{n} {{ {open} m{} {close} }}", n - 1).unwrap();
    }
    fails(&format!("{macros}m99"), "99: this is nested too deep");
}
