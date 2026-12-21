// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Levels 5 and 6 of the tower: arithmetic, and numbers as text.

mod common;
mod tower;

use std::fmt::Write;
use std::sync::OnceLock;

use common::Outcome;
use tower::Random;

/// Prints all numbers of the program.
fn run(program: impl AsRef<[u8]>) -> Outcome {
    static SEED: OnceLock<String> = OnceLock::new();
    let seed = SEED
        .get_or_init(|| tower::compile("6-numbers.sc", include_str!("../../seed/show-numbers.sc")));
    common::run(seed, program)
}

/// Numbers around every power of two and of ten, and random ones of any size.
fn interesting() -> Vec<u32> {
    let twos = (0..32).map(|bit| 1 << bit);
    let tens = (0..10).map(|zeros| 10_u32.pow(zeros));
    let mut numbers: Vec<u32> = twos
        .chain(tens)
        .flat_map(|number| [number - 1, number, number + 1])
        .chain([u32::MAX - 1, u32::MAX])
        .collect();
    let mut random = Random(0x0e50_0006);
    numbers.extend((0..300).map(|n| random.next() >> (n % 32)));
    numbers
}

#[test]
fn numbers_come_out_the_way_they_went_in() {
    let text: String = interesting().iter().map(|n| n.to_string() + "\n").collect();
    run(&text).prints(&text);
}

#[test]
fn zeros_in_front_do_not_count() {
    run("007 00 0").prints("7\n0\n0\n");
    run(format!("{}42", "0".repeat(1000))).prints("42\n");
}

#[test]
fn only_words_of_digits_are_numbers() {
    run("a 1a a1 1_ _1 \"1\" 1ä - ( x2").prints("");
    // A dash is a word of its own.
    run("-5 x+6;(7)").prints("5\n6\n7\n");
    run("8 -- 9").prints("8\n");
}

#[test]
fn a_name_may_begin_with_a_large_number() {
    run("4294967296a 0123456789abcdef 20261221104116_log 7").prints("7\n");
}

#[test]
fn a_number_can_lie_anywhere_in_the_stored_text() {
    // The pointer to its digits carries into the next higher bits.
    for length in [1020, 2044, 4092, 8188] {
        run(format!("{} 1234567", "a".repeat(length))).prints("1234567\n");
    }
}

#[test]
fn numbers_above_32_bits_are_refused() {
    let more = "9".repeat(1000);
    for number in [
        "4294967296",
        "4294967300",
        "8589934592",
        "17179869184",
        "34359738368",
        "42949672950",
        "68719476736",
        &more,
    ] {
        let message = "error: line 2: this number is too big\n";
        run(format!("1\n{number}")).ends_with(1, format!("1\n{message}"));
    }
}

#[test]
fn a_message_can_name_a_line_with_many_digits() {
    let program = "\n".repeat(70_000) + "4294967296";
    run(program).ends_with(1, "error: line 70001: this number is too big\n");
}

#[test]
fn add_gives_the_sum_and_what_is_over() {
    let numbers = interesting();
    let mut random = Random(0x0e50_0005);
    let mut text = String::new();
    let mut expected = String::new();
    for _ in 0..200 {
        let [a, b] = [0; 2].map(|_| numbers[random.below(numbers.len())]);
        let (sum, over) = a.overflowing_add(b);
        // Once with a new place for the sum, once in place, once with a number
        // that is known while compiling.
        writeln!(
            text,
            "repeat i 1 {{
               cells a 32 = {a}; cells b 32 = {b}; cells over
               add print_me a b 32 over; show over
               add a a b 32 over; copy print_me a 32; show over
               add_value b b {a} 32 over; copy print_me b 32; show over
             }}"
        )
        .unwrap();
        let line = format!("{sum} {}\n", u8::from(over));
        expected += &line.repeat(3);
    }
    let show = "cells blank 8 = ' '; cells no 8 = '0'; cells yes 8 = '1'
        macro show over {
          call print_number; output blank
          if over { output yes } else { output no }
          output newline
        }\n";
    common::run(
        &tower::compile("6-numbers.sc", &format!("{show}{text}")),
        "",
    )
    .prints(expected);
}

#[test]
fn dividing_by_10_leaves_the_rest() {
    let mut text = String::new();
    let mut expected = String::new();
    for a in interesting().into_iter().step_by(4) {
        writeln!(
            text,
            "repeat i 1 {{
               cells a 32 = {a}; cells rest 32
               divide_by_10 a rest
               copy print_me a 32; call print_number; output newline
               copy print_me rest 32; call print_number; output newline
             }}"
        )
        .unwrap();
        writeln!(expected, "{}\n{}", a / 10, a % 10).unwrap();
    }
    common::run(&tower::compile("6-numbers.sc", &text), "").prints(expected);
}
