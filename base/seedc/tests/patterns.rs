// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Level 7 of the tower and `base.eso`: patterns, types and `#`.

mod common;
mod tower;

use std::env;
use std::fmt::Write;
use std::sync::OnceLock;

use common::Outcome;
use tower::Random;

fn run(program: impl AsRef<[u8]>) -> Outcome {
    static SEED: OnceLock<String> = OnceLock::new();
    let seed = SEED.get_or_init(|| {
        // Base opens base/base.eso, starting from the current folder.
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        env::set_current_dir(root).expect("the repository is there");
        tower::compile("7-9-files.sc", include_str!("../../seed/base.sc"))
    });
    common::run(seed, program)
}

#[test]
fn an_empty_program_does_nothing() {
    run("").prints("");
    run("-- nothing\n\n;;\n").prints("");
}

#[test]
fn one_and_one_is_two() {
    run("# !> 1 + 1").prints("2\n");
}

/// Writes a random term, and gives its value and its level.
fn term(random: &mut Random, depth: u32, text: &mut String) -> i32 {
    if depth == 0 || random.below(4) == 0 {
        let number = random.next() >> random.below(32);
        text.push_str(&number.to_string());
        return number.cast_signed();
    }
    // Always with brackets. The levels have a test of their own.
    let operator = ["-", "~", "+", "-", "&", "><", "|", "!&"][random.below(8)];
    let is_prefix = random.below(4) == 0;
    text.push('(');
    let value = if is_prefix {
        text.push_str(if operator == "-" { "-" } else { "~" });
        let a = term(random, depth - 1, text);
        if operator == "-" {
            a.wrapping_neg()
        } else {
            !a
        }
    } else {
        let operator = if operator == "~" { "+" } else { operator };
        let a = term(random, depth - 1, text);
        write!(text, " {operator} ").expect("a string takes text");
        let b = term(random, depth - 1, text);
        match operator {
            "+" => a.wrapping_add(b),
            "-" => a.wrapping_sub(b),
            "&" => a & b,
            "><" => a ^ b,
            "|" => a | b,
            _ => !(a & b),
        }
    };
    text.push(')');
    value
}

#[test]
fn arithmetic_is_right() {
    let mut random = Random(0x0e50_0007);
    for _ in 0..12 {
        let mut program = String::new();
        let mut expected = String::new();
        for _ in 0..5 {
            program.push_str("# !> ");
            let value = term(&mut random, 3, &mut program);
            program.push('\n');
            writeln!(expected, "{value}").expect("a string takes text");
        }
        run(&program).prints(&expected);
    }
}

#[test]
fn levels_say_who_comes_first() {
    run("# !> 10 - 3 - 2; # !> 10 - (3 - 2)").prints("5\n9\n");
    // `&` before `><` before `|`, and all of them after `+`.
    run("# !> 1 | 6 >< 3 & 2 + 1; # !> -1 + 3").prints("5\n2\n");
    run("$a <+> $b z 90 :=> ^ $a + $b + $b\n# !> 1 - 1 <+> 2 - 1").prints("-5\n");
    run("$a <+> $b z 10 :=> ^ $a + $b + $b\n# !> 1 - 1 <+> 2 - 1").prints("2\n");
    // Without a level it is 45, with `like` that of the other operator.
    run("$a <+> $b :=> ^ $a - $b\n# !> 9 <+> 1 | 2").prints("6\n");
    run("$a <+> $b like + :=> ^ $a - $b\n# !> 9 - 1 <+> 2 + 1").prints("7\n");
}

#[test]
fn a_changed_definition_keeps_its_level() {
    let program = "$a <+> $b z 90 :=> ^ 1\n$x <+> $y :=> ^ $x + $y + $y\n";
    run(format!("{program}# !> 1 - 1 <+> 2")).prints("-4\n");
}

#[test]
fn the_best_pattern_wins() {
    // The longer text.
    run("a $x :=> ^ 1\na $x b :=> ^ 2\na $x c :=> ^ 3\n# !> a 0\n# !> a 0 b\n# !> a 0 c")
        .prints("1\n2\n3\n");
    run("a $x b :=> ^ 2\na $x :=> ^ 1\n# !> a 0 b").prints("2\n");
    run("1 + 1 :=> ^ 3\n# !> 1 + 1\n# !> 1 + 2").prints("3\n3\n");
    // Then fewer holes, then the newer one.
    run("ab $x $y :=> ^ 1\na b $x :=> ^ 2\n# !> a b 0").prints("2\n");
    run("a $x..  :=> ^ 1\na $x :=> ^ 2\n# !> a 3").prints("2\n");
    run("a $x :=> ^ 1\na $y :=> ^ 2\n# !> a 3").prints("2\n");
}

#[test]
fn a_hole_ends_where_the_text_of_its_pattern_goes_on() {
    let program = "$a if $c else $b z 20 :=> ^ $a + $c + $b\n";
    run(format!("{program}# !> 1 if 2 + 3 else 4 + 5")).prints("15\n");
    run(format!("{program}# !> 1 if (2 if 3 else 4) else 5")).prints("15\n");
    // Afterwards the text is an ordinary word again.
    run("a $x b :=> ^ $x\n# b <~ 5\n# !> a 1 b + b").prints("6\n");
    // A prefix takes one thing only, unless the hole has `..`.
    run("f $x :=> ^ $x + $x\n# !> f 3 + 1").prints("7\n");
    run("f $x.. :=> ^ $x + $x\n# !> f 3 + 1").prints("8\n");
}

#[test]
fn symbols_are_cut_where_a_known_one_ends() {
    run("# !> 5--1 is a comment").prints("5\n");
    run("# !> ~-1").prints("0\n");
    run("$a <+ $b :=> ^ 1\n# !> 1<+-2").prints("1\n");
    run("$a <+ $b :=> ^ 1\n$a <+- $b :=> ^ 2\n# !> 1<+-2").prints("2\n");
}
