// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The part "Seed text" of README.md. The overview is in `core.rs`.

#[allow(dead_code, reason = "every test file uses another part of it")]
mod common;

use common::{A, B, Seed, World};

/// Every instruction with its number of operands.
const TABLE: [(char, usize); 16] = [
    ('n', 3),
    ('j', 2),
    ('r', 2),
    ('w', 2),
    ('i', 1),
    ('o', 1),
    ('f', 3),
    ('z', 0),
    ('q', 1),
    ('l', 1),
    ('a', 1),
    ('d', 1),
    ('c', 1),
    ('e', 0),
    ('x', 1),
    ('g', 1),
];

#[track_caller]
fn is_broken_after(seed: impl AsRef<[u8]>, count: usize) {
    common::run_text(seed).fails(&format!("seed is broken after instruction ({count})"));
}

#[test]
fn an_empty_seed_is_done_at_once() {
    common::run_text("").prints("");
    common::run_text("\n\n\n").prints("");
}

#[test]
fn newlines_between_instructions_are_skipped() {
    let mut seed = Seed::new();
    seed.run(format!("\n\no{A};\n\n\no{B};o{A};\n\n"));
    common::run(&seed).prints("ABA");
}

#[test]
fn the_last_newline_is_not_needed() {
    let mut seed = Seed::new();
    seed.run(format!("o{A};"));
    World::new()
        .run_bytes(seed.text().trim_end().as_bytes(), b"")
        .prints("A");
}

#[test]
fn every_operator_loads_with_its_operands_only() {
    for (operator, right) in TABLE {
        for count in 0..=5 {
            // The e comes first, so a good line is loaded and never executed.
            let line = format!("e;{operator}{};", vec!["1"; count].join(","));
            if count == right {
                common::run_text(line).prints("");
            } else {
                is_broken_after(line, 1);
            }
        }
    }
}

#[test]
fn operands_go_up_to_4294967295() {
    common::run_text("e;n4294967295,4294967295,4294967295;").prints("");
    common::run_text("c4294967295;").fails("is not defined (4294967295)");
    is_broken_after("e;c4294967296;", 1);
    is_broken_after("e;n4294967296,0,0;", 1);
    is_broken_after("e;n0,0,4294967296;", 1);
    // Neither the multiplication nor the addition of a digit may wrap around.
    is_broken_after("e;c5000000000;", 1);
    is_broken_after("e;c99999999999;", 1);
    is_broken_after("e;c18446744073709551617;", 1);
    is_broken_after("e;c340282366920938463463374607431768211457;", 1);
}

#[test]
fn a_missing_semicolon_is_broken() {
    is_broken_after("e", 0);
    is_broken_after("e;e", 1);
    is_broken_after("e;c1", 1);
    is_broken_after("e;c1\n", 1);
    is_broken_after("e;n1,0,0\ne;", 1);
    is_broken_after("e;n1,0,0e;", 1);
}

#[test]
fn operands_are_plain_decimal_numbers() {
    for operand in ["+1", "-1", "0x1", "1.0", "1_0", "a", "\u{661}"] {
        is_broken_after(format!("e;c{operand};"), 1);
        is_broken_after(format!("e;n0,{operand},0;"), 1);
    }
}

#[test]
fn commas_stand_between_operands_only() {
    for line in ["c1,;", "c,1;", "c,;", "e,;", "n1,,0;", "n,,;", "n1,0,0,;"] {
        is_broken_after(format!("e;{line}"), 1);
    }
}

#[test]
fn only_newlines_are_skipped() {
    for space in [" ", "\t", "\r", "\0", "\u{b}", "\u{feff}"] {
        is_broken_after(format!("e;{space}c1;"), 1);
        is_broken_after(format!("e;c{space}1;"), 1);
        is_broken_after(format!("e;c1{space};"), 1);
        is_broken_after(format!("e;n1,{space}0,0;"), 1);
        is_broken_after(format!("e;{space}"), 1);
    }
}

#[test]
fn newlines_inside_an_instruction_are_broken() {
    for line in ["c\n1;", "c1\n;", "n1,\n0,0;", "n1\n,0,0;", "e\n;"] {
        is_broken_after(format!("e;{line}"), 1);
    }
}

#[test]
fn windows_line_ends_are_broken() {
    is_broken_after("e;\r\ne;\r\n", 1);
}

#[test]
fn the_count_is_the_number_of_good_instructions_before() {
    is_broken_after("n;", 0);
    is_broken_after("\n\ne;e;\n\ne;n1;e;", 3);
}

#[test]
fn a_broken_seed_does_not_run_at_all() {
    let mut seed = Seed::new();
    seed.run(format!("o{A};e;"));
    let count = seed.count();
    seed.run("e");
    common::run(&seed).fails(&format!("seed is broken after instruction ({count})"));
}

#[test]
fn unknown_operators_load_with_0_to_3_operands() {
    for operator in ["Z", "N", "?", " ", "\r", "\0", "0"] {
        for operands in ["", "1", "1,2", "1,2,3"] {
            common::run_text(format!("e;{operator}{operands};")).prints("");
        }
        is_broken_after(format!("e;{operator}1,2,3,4;"), 1);
    }
    is_broken_after("e;Z4294967296;", 1);
    is_broken_after("e;Z1", 1);
}

#[test]
fn unknown_operators_fail_when_executed() {
    let mut seed = Seed::new();
    seed.run(format!("o{A};Z1,2,3;o{A};"));
    common::run(&seed).prints_and_fails("A", "the core does not know this (90)");
    common::run_text("N;").fails("the core does not know this (78)");
    common::run_text("\0;").fails("the core does not know this (0)");
    common::run_text(b"\xff7;").fails("the core does not know this (255)");
}

#[test]
fn unknown_operators_can_be_appended_and_fail_when_executed() {
    let mut seed = Seed::new();
    seed.append("Z1,2,3;").run(format!("o{A};e;"));
    common::run(&seed).prints("A");

    let mut seed = Seed::new();
    seed.append("Z1,2,3;").run(format!("o{A};"));
    common::run(&seed).prints_and_fails("A", "the core does not know this (90)");

    // 104 empty cells are the operator 0.
    let mut seed = Seed::new();
    let empty = seed.fresh(104);
    let pointer = seed.pointer(empty);
    seed.run(format!("a{pointer};"));
    common::run(&seed).fails("the core does not know this (0)");
}

#[test]
fn seed_instructions_have_layer_0_after_boot_too() {
    let mut seed = Seed::after_boot();
    seed.run("n500,0,0;").show(500).run("g2000;z;");
    common::run(&seed).prints("1");
}
