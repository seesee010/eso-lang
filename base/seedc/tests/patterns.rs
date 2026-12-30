// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Level 7 of the tower and `base.eso`: patterns, types and `#`.

mod common;
mod terms;
mod tower;

use std::env;
use std::fmt::Write;
use std::sync::OnceLock;

use common::Outcome;
use terms::term;
use tower::Random;

fn run(program: impl AsRef<[u8]>) -> Outcome {
    static SEED: OnceLock<String> = OnceLock::new();
    let seed = SEED.get_or_init(|| {
        // Base opens base/base.eso, starting from the current folder.
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        env::set_current_dir(root).expect("the repository is there");
        tower::compile("9-c.sc", include_str!("../../seed/base.sc"))
    });
    common::run(seed, program)
}

#[track_caller]
fn fails(program: &str, message: &str) {
    run(program).ends_with(1, format!("error: {message}\n"));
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
fn comparisons_are_right() {
    let mut random = Random(0x0e50_000a);
    let edges = [0, 1, -1, i32::MIN, i32::MAX];
    let mut program = String::new();
    let mut expected = String::new();
    for round in 0..40 {
        let pick = |random: &mut Random| match random.below(3) {
            0 => edges[random.below(edges.len())],
            _ => (random.next() >> random.below(32)).cast_signed(),
        };
        let a = pick(&mut random);
        let b = if round % 4 == 0 { a } else { pick(&mut random) };
        // Written as a difference, because a number has no sign.
        let number = |n: i32| {
            format!(
                "(0 - {} - {})",
                n.unsigned_abs() / 2,
                n.unsigned_abs() - n.unsigned_abs() / 2
            )
        };
        let (a_text, b_text) = (
            if a < 0 { number(a) } else { a.to_string() },
            if b < 0 { number(b) } else { b.to_string() },
        );
        for (operator, value) in [
            ("==", a == b),
            ("!=", a != b),
            ("<", a < b),
            (">", a > b),
            ("<=", a <= b),
            (">=", a >= b),
        ] {
            writeln!(program, "# !> {a_text} {operator} {b_text}").unwrap();
            writeln!(expected, "{}", u8::from(value)).unwrap();
        }
    }
    run(&program).prints(&expected);
    // They come after `+` and `&`.
    run("# !> 1 + 2 == 3; # !> 1 == 1 & 0").prints("1\n0\n");
}

#[test]
fn when_decides() {
    // Known values decide while translating, the others while running.
    run("# ?> 1 { !> 1 }; # ?> 0 { !> 2 }; # ?> ~<bit> { !> 3 }").prints("1\n3\n");
    let program = "# x <~ 3\n\
                   # ?> x == 3 { !> 1 }\n# ?> x == 4 { !> 2 }\n# ?> x { !> 3 }\n\
                   # y <~ 0\n# ?> y { !> 4 }\n\
                   # ?> x > 1 { ?> x < 5 { !> 5 } }\n";
    run(program).prints("1\n3\n5\n");
    // `^` leaves a definition from inside of `?>`.
    let sign = "sign $n :=> {\n  ?> $n < 0 { ^ 0 - 1 }\n  ?> $n == 0 { ^ 0 }\n  ^ 1\n}\n";
    run(format!("{sign}# !> sign (0 - 5); # !> sign 0; # !> sign 7")).prints("-1\n0\n1\n");
}

#[test]
fn a_loop_runs_while_its_condition_holds() {
    run("# x <~ 3\n# @> x > 0 { !> x; x <~ x - 1 }\n# @> 0 { !> 9 }").prints("3\n2\n1\n");
    // Counting still wins where it fits, also inside.
    let program = "# n <~ 0\n# @> n < 2 { @> i : 0..1 { !> n + i }; n <~ n + 1 }";
    run(program).prints("0\n1\n1\n2\n");
}

const FACT: &str = "fact $n :=> {\n  ?> $n == 0 { ^ 1 }\n  ^ $n * fact ($n - 1)\n}\n";

#[test]
fn a_definition_can_call_itself() {
    run(format!("{FACT}# !> fact 5; # !> fact 12")).prints("120\n479001600\n");
    let fib = "fib $n :=> {\n  ?> $n < 2 { ^ $n }\n  ^ fib ($n - 1) + fib ($n - 2)\n}\n";
    run(format!("{fib}# !> fib 10")).prints("55\n");
    // 127 calls deep, but not 128.
    let down = "down $n :=> {\n  ?> $n == 0 { ^ 7 }\n  ^ down ($n - 1)\n}\n";
    run(format!("{down}# !> down 127")).prints("7\n");
    run(format!("{down}# !> down 128")).ends_with(1, "error: this calls itself too deeply\n");
}

#[test]
fn calling_itself_has_limits() {
    let other =
        "f $x :=> {\n  ?> $x == 0 { ^ 0 }\n  ^ g ($x - 1)\n}\ng $x :=> { ^ f $x }\n# !> f 3";
    run(other).ends_with(
        1,
        "error: line 5: 'f' calls itself through another definition, that does not work yet\n",
    );
    let big = "big $n :=> {\n  s <~ 0\n  @> i : 0..300 { s <~ s + i }\n  ?> $n == 0 { ^ s }\n  ^ big ($n - 1)\n}\n# !> big 1";
    run(big).ends_with(
        1,
        "error: line 5: 'big' needs too many cells to call itself\n",
    );
}

#[test]
fn texts_can_be_printed() {
    run("# !> \"hi\"; # !> \"\"; # !> \"say \\\"yes\\\"\"").prints("hi\n\nsay \"yes\"\n");
    let greet = "greet $x :=> {\n  ?> $x > 0 { ^ \"yes\" }\n  ^ \"no\"\n}\n";
    run(format!("{greet}# t <~ greet 1; # !> t; # !> greet 0")).prints("yes\nno\n");
    let message = "line 1: '+' does not know what to do with <str> and <int>";
    fails("# !> \"x\" + 1", message);
}

#[test]
fn levels_say_who_comes_first() {
    run("# !> 10 - 3 - 2; # !> 10 - (3 - 2)").prints("5\n9\n");
    // `*` before `+`, and only 32 bits count.
    run("# !> 2 + 3 * 4; # !> 65536 * 65536").prints("14\n0\n");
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
fn a_level_can_be_changed() {
    run("$a & $b z 90 :=> ^ ~($a !& $b)\n# !> 6 & 2 + 1").prints("3\n");
    run("$a <+> $b :=> ^ 1\n$a <+> $b z 90 :=> ^ $a - $b\n# !> 9 - 3 <+> 1").prints("7\n");
    // Also a lower one than in base.eso, where `&` comes before `==`.
    run("$a & $b z 10 :=> ^ 100\n# !> 1 == 3 & 1").prints("100\n");
}

#[test]
fn a_program_does_not_change_base() {
    // `+` uses `&`, `|`, `sum`, `carry` and `i`, but its own ones.
    run("$a & $b :=> ^ $a | $b\n# !> 1 + 1; # !> 1 & 2").prints("2\n3\n");
    run("$a | $b z 99 :=> ^ 0\n# !> 1 + 1").prints("2\n");
    run("sum :=> ^ 5\ncarry :=> ^ 1\ni :=> ^ 3\n# !> 1 + sum").prints("6\n");
    // `-` still uses the old `+`.
    run("$a + $b :=> ^ $a - $b\n# !> 5 + 3").prints("2\n");
    // The type decides everywhere, because its values can be everywhere.
    run("<nib> :=> [4] {\n  ~$x :=> ^ 7\n}\n# !> <nib> & <nib>").prints("7\n");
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
    let two = "error: line 3: '2' makes no sense here\n";
    run("f $x $y :=> ^ 1\nf $x.. :=> ^ 2\n# !> f 1 2").ends_with(1, two);
    run("f $x.. :=> ^ 2\nf $x $y :=> ^ 1\n# !> f 1 2").ends_with(1, two);
    run("a $x..  :=> ^ 1\na $x :=> ^ 2\n# !> a 3").prints("2\n");
    run("a $x :=> ^ 1\na $y :=> ^ 2\n# !> a 3").prints("2\n");
    run("a $x :=> ^ 1\na $x.. :=> ^ 2\na $x :=> ^ 3\n# !> a 0").prints("3\n");
    // Each one is in the list only once, or this would never end.
    fails(
        "a $x :=> ^ 1\na $x.. :=> ^ 2\na $x :=> ^ 3\n# !> a )",
        "line 4: ')' makes no sense here",
    );
}

#[test]
fn going_back_takes_no_time() {
    let program = format!(
        "f $a g :=> ^ $a\nf $a :=> ^ $a + 1\n# !> {}0",
        "f ".repeat(100)
    );
    run(program).prints("100\n");
    // Also with several patterns that do not fit.
    let program = "f $a g :=> ^ 0\nf $a k :=> ^ 0\nf $a l :=> ^ 0\nf $a :=> ^ $a + 1\n";
    run(format!("{program}# !> {}0", "f ".repeat(20))).prints("20\n");
    // And in a long file.
    let patterns: Vec<String> = (0..100)
        .map(|n| format!("p{n} $a q{n} :=> ^ $a\n"))
        .collect();
    let patterns = patterns.concat();
    let line = |n, depth: usize| {
        let (open, close) = ("(".repeat(depth), ")".repeat(depth));
        format!("# x <~ {open}p{n} 1 q{n}{close}\n")
    };
    let lines = (0..11).flat_map(|depth| (0..100).map(move |n| line(n, depth)));
    let lines: String = lines.collect();
    run(format!("{patterns}{lines}# !> x")).prints("1\n");
}

#[test]
fn a_pattern_that_does_not_fit_leaves_nothing_behind() {
    let program = "h $a $b :=> ^ $a + $b\no $z $w kkkk :=> ^ 0\n\
        o h $a $m j :=> ^ 0\no $z $w :=> ^ $z\n";
    run(format!("{program}# !> o h 1 2 - 5")).prints("3\n");
    let program = "$a ! $b k z 100 :=> ^ 0\n$a ! $b z 10 :=> ^ $a\n";
    run(format!("{program}# !> -1 ! 5.0")).prints("-1\n");
    // The first pattern ends its hole at `b`, the second one does not.
    let program = "$a b $c :=> ^ $a + $c\np $x.. b zz :=> ^ 0\np $x.. :=> ^ $x + $x\n";
    run(format!("{program}# !> p 1 b 2")).prints("6\n");
    // What the first pattern has read is not left over for the second.
    let nib = "$a ! $b ? :=> ^ 1\n<nib> :=> [4] {\n  $a ! :=> ^ 9\n}\n";
    run(format!("{nib}# !> <nib> ! - 6")).prints("3\n");
}

#[test]
fn a_hole_ends_where_the_text_of_its_pattern_goes_on() {
    let program = "$a if $c else $b z 20 :=> ^ $a + $c + $b\n";
    run(format!("{program}# !> 1 if 2 + 3 else 4 + 5")).prints("15\n");
    run(format!("{program}# !> 1 if (2 if 3 else 4) else 5")).prints("15\n");
    // Also in the middle of an operator, whatever its level is.
    let program = "$x == $y z 40 :=> ^ $x - $y\n$a jf $c else $b :=> ^ $a + $c + $b\n";
    run(format!("{program}# !> 1 jf 2 == 2 else 5")).prints("6\n");
    // The inner pattern has the same text, and the outer one still needs it.
    run("a $x b :=> ^ $x\nb :=> ^ 7\n# !> a a 1 b b").prints("1\n");
    run("a $x b :=> ^ $x\nb :=> ^ 7\n# !> a (a 1 b) b").prints("1\n");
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

#[test]
fn definitions_can_have_a_block() {
    let program = "f $x :=> {\n  y <~ $x + 1; y <~ y + y\n  ^ y\n}\n";
    run(format!("{program}# !> f 1 + f 2\n# !> f (f 1)")).prints("10\n10\n");
    // `^` ends the definition.
    run("f $x :=> {\n  ^ 1\n  !> 2\n}\n# !> f 0").prints("1\n");
    // What it uses may come later.
    run("f $x :=> { ^ g $x }\ng $x :=> ^ $x + 1\n# !> f 1").prints("2\n");
    // `#` changes nothing, definitions are always for the compiler.
    run("# f $x :=> ^ $x\n# !> f 3").prints("3\n");
    // Without `^` there is no value.
    fails("f $x :=> $x + 1\n# !> f 1", "line 2: this gives no value");
    // Every statement of a block can be as long as if it was alone.
    let block = "  y <~ (((((((((y)))))))))\n".repeat(1500) + &"  y <~ y !& y\n".repeat(1500);
    run(format!(
        "f $x :=> {{\n  y <~ $x\n{block}  ^ y\n}}\n# !> f 5"
    ))
    .prints("5\n");
    // A change counts for everything that is used after it.
    run("g $x :=> ^ 1\nf $x :=> { ^ g $x }\n# !> f 0\ng $x :=> ^ 2\n# !> f 0").prints("1\n2\n");
}

/// Base keeps what it has read of definitions with one line, and has only room for
/// some of them.
#[test]
fn definitions_can_be_used_again_and_again() {
    let define = |n| format!("f{n} $a :=> ^ (($a !& $a) !& ($a !& $a)) !& {n}\n");
    let definitions: Vec<String> = (0..400).map(define).collect();
    let definitions = definitions.concat();
    let expected = |n: i32| format!("{}\n", !(7 & n));
    // Each one alone, twice, and the first ones again when they are long gone.
    let order: Vec<i32> = (0..400).chain(0..400).chain([0, 399, 0]).collect();
    let uses: Vec<String> = order.iter().map(|n| format!("# !> f{n} 7\n")).collect();
    let results: Vec<String> = order.iter().copied().map(expected).collect();
    run(definitions.clone() + &uses.concat()).prints(results.concat());
    // All in a single statement. `^ 0` at the end shows that none was mixed up.
    let sum: Vec<String> = (0..400).map(|n| format!("  !> f{n} 7\n")).collect();
    let results: Vec<String> = (0..400).map(expected).collect();
    let program = format!(
        "{definitions}all :=> {{\n{0}{0}  ^ 0\n}}\n# !> all\n",
        sum.concat()
    );
    run(program).prints(results.concat().repeat(2) + "0\n");
    // A change counts at once, also through another definition.
    let program = "g :=> ^ 1\nf :=> ^ g\n# !> f; # !> f\ng :=> ^ 2\n# !> f; # !> g\n";
    run(program).prints("1\n1\n2\n2\n");
    // So does a new pattern that fits better to what is in there.
    run("f $x :=> ^ 5 - $x\n# !> f 3\n5 - $x :=> ^ 100\n# !> f 3").prints("2\n100\n");
    // Every statement can use definitions as if it was alone.
    let double = |n| format!("d{} $x :=> ^ d{n} (d{n} $x)\n", n + 1);
    let doubled: Vec<String> = (0..10).map(double).collect();
    let uses = "# x <~ d10 x\n".repeat(40);
    run(format!(
        "d0 $x :=> ^ $x\n{}# x <~ 5\n{uses}# !> x",
        doubled.concat()
    ))
    .prints("5\n");
}

/// When there is no room left, base begins to overwrite what it has kept. That must
/// not be something it is using.
#[test]
fn long_definitions_can_use_each_other() {
    let ones = " !& 1".repeat(250);
    let program = format!(
        "m $x :=> ^ $x{ones}\nn $x :=> ^ $x{ones}\n\
         e $x :=> ^ 100 + (m $x) + (n $x) + 1000 + $x\n{}",
        "# !> e 7\n".repeat(4)
    );
    run(program).prints("1105\n".repeat(4));
    // The same line is read again for another type.
    let program = format!(
        "w $x :=> ^ $x{}\n<num> :=> [8] {{ w $x :=> ^ $x{} }}\ns $x $y :=> ^ $y\n\
         e $x :=> ^ s (w $x) (100 + 5) !& 0\n# v <~ <num>\n# !> e 7\n# !> e v\n",
        " !& 1".repeat(300),
        " !& $x".repeat(8)
    );
    run(program).prints("-1\n-1\n");
}

#[test]
fn a_definition_has_its_own_variables() {
    run("f $x :=> { y <~ $x; ^ y }\n# y <~ 1; # !> f 5; # !> y").prints("5\n1\n");
    fails(
        "f $x :=> { ^ y }\n# y <~ 1\n# !> f 5",
        "line 1: 'y' is not defined",
    );
    fails(
        "f $x :=> ^ y\n# y <~ 1\n# !> f 5",
        "line 1: 'y' is not defined",
    );
}

#[test]
fn variables_change_from_left_to_right() {
    run("# x <~ 3; # !> x + (x <~ 5) + x").prints("13\n");
    run("# x <~ 3; # !> x !& (x <~ 5)").prints("-2\n");
    run("# x <~ y <~ 3; # x <~ x + 1; # !> x; # !> y").prints("4\n3\n");
    // A variable wins against a pattern.
    run("len $x :=> ^ 1\n# len <~ 7; # !> len + 1").prints("8\n");
}

#[test]
fn single_bits_can_be_used() {
    run("# !> 5.0; # !> 5.1; # !> 5.2; # !> 5.31").prints("1\n0\n1\n0\n");
    run("# x <~ 1; # x.4 <~ x.0; # x.0 <~ <bit>; # !> x").prints("16\n");
}

#[test]
fn a_loop_includes_both_ends() {
    run("# @> i : 2 .. 4 { !> i }").prints("2\n3\n4\n");
    run("# @> i : 2..1 { !> i }").prints("");
    // The name belongs to the loop, and what the block makes does not.
    run("# i <~ 9; # @> i : 1..2 { x <~ i }; # !> i; # !> x").prints("9\n2\n");
    run("# @> i : 0..1023 { @> j : 0..0 { } }").prints("");
    run("# x <~ 0; # @> i : 1..100 { x <~ x + i }; # !> x").prints("5050\n");
}

#[test]
fn types_have_their_own_definitions() {
    let nib = "<nib> :=> [4] {\n  ~$x :=> ^ 7\n  $a <+> $b :=> ^ 8\n  !> $x.. :=> { !> 9 }\n}\n";
    run(format!("{nib}# !> ~<nib>; # !> ~5; # !> <nib>")).prints("7\n-6\n9\n");
    run(format!("{nib}# !> <nib> <+> <nib>")).prints("8\n");
    let two = "<t> :=> [4] { f :=> { ^ 1 } 5 }";
    fails(two, "line 1: '5' makes no sense here");
    // What comes after the type does not belong to it.
    run(format!("{nib}f $x :=> ^ 1\n# !> f 5")).prints("1\n");
    // The same definition works for several types.
    run("f $x :=> { !> $x }\n# f 4; # f 4.2; # f 5").prints("4\n1\n5\n");
    fails(
        &format!("{nib}# !> <nib> <+> 1"),
        "line 6: '<+>' does not know what to do with <nib> and <int>",
    );
}

#[test]
fn a_type_can_get_more_definitions() {
    run("<bit> :=> [1] { $a and $b :=> ^ $a & $b }\n# !> 1 + 1; # !> 1.0 and 3.0").prints("2\n1\n");
    // `-` still uses the old `+`.
    let int = "<int> :=> [32] {\n  $a ** $b :=> ^ $a - $b\n  $a + $b :=> ^ 9\n}\n";
    run(format!("{int}# !> 5 ** 3; # !> 1 + 1; # !> 7 - 2")).prints("2\n9\n5\n");
    // A type of the program is the same everywhere.
    let nib = |n| format!("<nib> :=> [4] {{ ~$x :=> ^ {n} }}\n# !> <nib> & <nib>\n");
    run(nib(7) + &nib(8)).prints("7\n8\n");
}

#[test]
fn mistakes_are_explained() {
    for (program, message) in [
        ("# !> x", "'x' is not defined"),
        ("# ?> 1 !> 3", "this has to be a block"),
        ("# @> 1 !> 3", "this has to be a block"),
        (
            "# !> 1 < 2 < 3",
            "'<' does not know what to do with <bit> and <int>",
        ),
        ("# !> 1 +", "this statement is not finished"),
        ("# !> 1 +\n2", "this statement is not finished"),
        ("# @> i : 0..3\n{ }", "this statement is not finished"),
        ("f $x :=>\n1", "this statement is not finished"),
        ("# foo bar", "'foo' is not defined"),
        ("# 5.0 <~ <bit>", "there is nothing to assign to here"),
        ("f $x :=> $x.0 <~ <bit>; # f 1", "'$x' can not change here"),
        (
            "f $x :=> { $x.0 <~ <bit> }; # f 1",
            "'$x' can not change here",
        ),
        ("f $&x.. :=> 1", "only base can use '$&' and '$*' for now"),
        ("# !> 1 + )", "')' makes no sense here"),
        ("# !> 1 2", "'2' makes no sense here"),
        ("# !> (1 + 2", "this bracket does not end"),
        ("# @> i : 1..2 { !> i", "this block does not end"),
        ("<t> :=> [4] {\n~$x :=> ^ 1", "this block does not end"),
        ("<int> :=> [8] { }", "this type has another size already"),
        ("}", "'}' closes nothing"),
        ("# 1 <~ 2", "there is nothing to assign to here"),
        ("# ^ 1", "there is nobody to give this to"),
        ("# !> !> 1", "this gives no value"),
        (
            "# !> <bit> + 1",
            "'+' does not know what to do with <bit> and <int>",
        ),
        (
            "# x <~ 1; # x <~ <bit>",
            "'x' has been an <int> since line 1",
        ),
        (
            "# x <~ <bit>; # x <~ 1",
            "'x' has been a <bit> since line 1",
        ),
        ("# x <~ 1; # x.0 <~ 1", "a single bit can only be a <bit>"),
        ("# !> 1.32", "there is no such bit"),
        (
            "# x <~ 1; # !> 1.x",
            "this has to be a number that is known already",
        ),
        (
            "# @> i : 0..1024 { }",
            "a loop can only count to 1023 for now",
        ),
        ("# @> i : 1..2 3", "this has to be a block"),
        ("# @> i : 1..2 { i <~ 5 }", "'i' can not change here"),
        ("f $x :=> { $x <~ 1 }; # f 1", "'$x' can not change here"),
        (
            "f $x :=> { ^ f $x }; # f 1",
            "'f' calls itself before it gives a value",
        ),
        (
            "f $x :=> { ^ 1; ^ <bit> }; # f 1",
            "a definition can only give one type",
        ),
        ("f $x :=>> ^ 1", "':=>>' does not exist yet"),
        ("f $x :=>", "this statement is not finished"),
        (":=> 1", "a pattern needs text that belongs to it"),
        ("$a $b :=> 1", "a pattern needs text that belongs to it"),
        ("f $ x :=> 1", "a hole needs a name"),
        ("f $&x :=> 1", "only base can use '$&' and '$*' for now"),
        ("f $*x.. :=> 1", "only base can use '$&' and '$*' for now"),
        ("f :=> !cc> give", "only base can use '!cc>'"),
        ("f :=> !cc> lock", "only base can use '!cc>'"),
        ("$a <+> $b z 101 :=> 1", "a level is a number from 0 to 100"),
        ("$a <+> $b like <-> :=> 1", "there is no operator like this"),
        (
            "<t> :=> [65] { }",
            "a type is written like '<name>' and has a size from 1 to 64",
        ),
        (
            "<t> :=> [0] { }",
            "a type is written like '<name>' and has a size from 1 to 64",
        ),
        (
            "<t> :=> [4] { 1 }",
            "only definitions can be inside of a type",
        ),
        (
            "<t> :=> [4] { $&x <~ $v.. :=> 1 }",
            "this can not mean something else for a type",
        ),
    ] {
        // The message names the line, so put the mistake on the second one.
        let expected = message.replace("since line 1", "since line 2");
        fails(&format!("\n{program}"), &format!("line 2: {expected}"));
    }
    fails(
        "# !> 1 & <bit>",
        "line 1: base.eso line 23: '!&' does not know what to do with <int> and <bit>",
    );
}

const HOLES: &str = "$a $b $c $d $e $f $g $h $i $j $k $l $m $n";

#[test]
fn c_is_only_for_what_is_new() {
    let exists = |name| format!("'{name}' already exists, and C is only for new patterns");
    let c = ":=> !c> { $$ = 1; }";
    for (text, name) in [
        (format!("\n$a + $b {c}"), "+"),
        (format!("\n!> $x.. {c}"), "!>"),
        (format!("f :=> ^ 1\nf {c}"), "f"),
        (format!("f {c}\nf {c}"), "f"),
        (format!("$a + $b :=> ^ 1\n$x + $y {c}"), "+"),
        (format!("\n<int> :=> [32] {{ $a + $b {c} }}"), "+"),
        (format!("a $x b :=> ^ 1\na $y b {c}"), "a b"),
        (format!("\n<int> {c}"), "<int>"),
        // `..` does not make it another pattern.
        (format!("\n$a + $b.. {c}"), "+"),
        (format!("\n!> $x {c}"), "!>"),
        (format!("f $x.. y $z :=> ^ 1\nf $x y $z.. {c}"), "f y"),
        // `&` is for all types, so numbers have it too.
        (format!("\n<int> :=> [32] {{ $a & $b {c} }}"), "&"),
        (format!("<int> :=> [32] {{ f $a {c} }}\nf $a {c}"), "f"),
        (format!("<int> :=> [32] {{ f $a {c}\nf $a {c} }}"), "f"),
        // Without a hole, no type can decide who is meant.
        (
            format!("<int> :=> [32] {{ f :=> ^ 1 }}\n<bit> :=> [1] {{ f {c} }}"),
            "f",
        ),
        // The last one of as many holes as there can be counts as well.
        (format!("f {HOLES}.. :=> ^ 1\nf {HOLES} {c}"), "f"),
    ] {
        fails(&text, &format!("line 2: {}", exists(name)));
    }
    // What another type has does not matter.
    let text = format!("<t> :=> [4] {{ f $a :=> ^ 1 }}\n<int> :=> [32] {{ f $a {c} }}\n");
    run(text).prints("");
    // A hole is known up to the last one.
    run(format!("f {HOLES} :=> !c> {{ $$ = $n; }}\n")).prints("");
}

#[test]
fn mistakes_with_c_are_explained() {
    for (text, message) in [
        ("f :=> !c> $$ = 1;", "C stands in a block, like '!c> { }'"),
        ("f :=> !c>\n{ }", "C stands in a block, like '!c> { }'"),
        ("f :=> !c> { if (1) { }", "this block does not end"),
        ("f :=> !c> { /* } */", "this block does not end"),
        ("f :=> !c> { /* }", "this comment does not end"),
        ("f :=> !c> { /* }\n\n", "this comment does not end"),
        ("f :=> !c> { /*/ }", "this comment does not end"),
        ("f :=> !c> { \"}", "this text does not end"),
        ("f :=> !c> { 'a\n' }", "this text does not end"),
        ("f :=> !c> { \"\\", "this text does not end"),
        ("f :=> !c> { // }", "this block does not end"),
        ("f :=> !c> { // \\\n }", "this block does not end"),
        ("f :=> !c> { } }", "'}' closes nothing"),
        ("f $a :=> !c> { $$ = $b; }", "'$b' is not defined"),
        ("f $a :=> !c> { $$ = $ a; }", "a hole needs a name"),
        ("f $a :=> !c> { $", "a hole needs a name"),
        (
            "f $a $none :=> !c> { $none; }",
            "in C, '$none' is not a hole",
        ),
        (
            "f :=> !c> { $$ = (c_bit)1; $$ = (c_str){\"\", 0}; }",
            "a definition can only give one type",
        ),
        (
            "f $&a :=> !c> { }",
            "only base can use '$&' and '$*' for now",
        ),
        ("!c< stdio.h", "a header is written like '!c< \"stdio.h\"'"),
        ("!c< \"\"", "a header is written like '!c< \"stdio.h\"'"),
        ("!c<", "a header is written like '!c< \"stdio.h\"'"),
        ("!c< \"stdio.h\" 1", "'1' makes no sense here"),
        ("# !c< \"stdio.h\"", "'!' makes no sense here"),
        ("!> !c> { }", "'!' makes no sense here"),
        (
            "<t> :=> [4] { f $x :=> !c> { } }",
            "C only knows <int>, <bit> and <str> for now",
        ),
        (
            "f $x :=> !c> { }; <t> :=> [4] { }; f <t>",
            "'f' does not know what to do with <t>",
        ),
        (
            "f :=> !c> { }; # f\n\n",
            "C can not run while compiling yet",
        ),
        (
            "f :=> !c> { $$ = 1; }; g :=> { ^ f }; # !> g",
            "C can not run while compiling yet",
        ),
    ] {
        fails(&format!("\n{text}"), &format!("line 2: {message}"));
    }
    // The line is that of the `#`, wherever the C is used.
    let text = "f :=> !c> { }\ng :=> {\n  1\n  f\n}\n# g\n";
    fails(text, "line 6: C can not run while compiling yet");
}

#[test]
fn a_locked_pattern_can_not_change() {
    for (text, name) in [
        ("=!= +\n$a + $b :=> ^ 1", "+"),
        ("# =!= +\n$x + $y z 10 :=> ^ 1", "+"),
        // Nor can another one with the same text take its place.
        ("=!= +\n$a + $b.. :=> ^ 1", "+"),
        ("=!= +\n+ $a :=> ^ 1", "+"),
        ("=!= -\n-$a :=> ^ 1", "-"),
        ("=!= { * - }\n$a - $b :=> ^ 1", "-"),
        ("=!= { * - }\n<int> :=> [32] { $a * $b :=> ^ 1 }", "*"),
        ("=!= {-\n ; *}; $a * $b :=> ^ 1", "*"),
        ("a $x b $y :=> ^ 1; =!= a\na $x b $x :=> ^ 1", "a b"),
        ("~c $x :=> ^ 1; =!= ~c\n~c $x :=> ^ 1", "~c"),
        ("=!= <int>\n<int> :=> [32] { }", "<int>"),
        ("f :=> !c> { }; =!= f\nf :=> ^ 1", "f"),
        ("=!= ?>\n?> $c.. $b :=> ^ 1", "?>"),
        // Not even for a type that is new.
        ("=!= *\n<t> :=> [4] { $a * $b z 10 :=> ^ 7 }", "*"),
        ("k :=> ^ 1; =!= k\n<t> :=> [4] { k :=> ^ 7 }", "k"),
        // Base has locked the lock, so nobody can fake one or get in front of it.
        ("\n=!= $x.. :=> ^ 1", "=!="),
        ("\n=!= $x $y :=> ^ 1", "=!="),
        ("\n=!= f :=> ^ 1", "=!="),
        ("\n$a =!= $b :=> ^ 1", "=!="),
        ("\n<t> :=> [4] { =!= f :=> ^ 1 }", "=!="),
        ("\n=!=- :=> ^ 1", "=!="),
        ("\nf $x =!=> $y :=> ^ 1", "=!="),
    ] {
        fails(text, &format!("line 2: '{name}' can not change"));
    }
    let text = "=!= +\n<int> :=> [32] {\n\n$a + $b :=> ^ 1 }";
    fails(text, "line 4: '+' can not change");
    // It can still be used, and longer patterns are others.
    let text = "=!= +\n=!= +\n# !> 1 + 1\n$a + 7 :=> ^ 0\n# !> 1 + 7\n# !> 1 + 8\n";
    run(text).prints("2\n0\n9\n");
    run("=!= ~c\n~c :=> ^ 1").ends_with(1, "error: line 1: '~c' is not defined\n");
    run("~c :=> ^ 1\n=!= ~c\n~d :=> ^ 2\n# !> ~d").prints("2\n");
    // A name ends at the first hole, and only the whole name counts.
    let text = "=!= <\n<int> :=> [32] { sq $x :=> ^ $x * $x }\n$a <> $b :=> ^ 1\n# !> sq 3\n";
    run(text).prints("9\n");
    let text = "a b $x c :=> ^ 1\na $x :=> ^ 1\n=!= a b\na $x :=> ^ 2\n# !> a 3\na b $y c :=> ^ 3";
    run(text).ends_with(1, "2\nerror: line 6: 'a b c' can not change\n");
}

#[test]
fn a_lock_needs_patterns() {
    for (text, message) in [
        ("=!= foo", "'foo' is not defined"),
        ("=!= { + foo }", "'foo' is not defined"),
        ("=!= { +", "this block does not end"),
        ("=!=", "this statement is not finished"),
        ("=!= + -", "'+-' is not defined"),
        ("a b $x :=> ^ 1; =!= { a b }", "'a' is not defined"),
        (
            "f :=> =!= +; # f",
            "a lock can not be inside of something else",
        ),
        (
            "+ :=> ^ 1; # !> =!= +",
            "a lock can not be inside of something else",
        ),
        ("a $x b :=> ^ 1; =!= a b", "'a b' is not defined"),
        ("=!= { }", "'}' makes no sense here"),
        ("=!= { +\n-\n", "this block does not end"),
        (
            "f :=> { =!= f }; # f",
            "a lock can not be inside of something else",
        ),
    ] {
        fails(&format!("\n{text}"), &format!("line 2: {message}"));
    }
    let text = "f :=> {\n  !> 1\n  =!= +\n  !> 2\n}\n# f\n";
    fails(text, "line 3: a lock can not be inside of something else");
    // A pattern has at most 15 parts, so its name has, too.
    let name = |count| format!("=!={}", " a".repeat(count));
    let message = format!("line 1: '{}' is not defined", ["a"; 15].join(" "));
    fails(&name(15), &message);
    fails(&name(16), "line 1: this pattern has too many parts");
}

#[test]
fn a_locked_pattern_keeps_what_it_uses() {
    let text = "g $x :=> ^ $x\nf $x :=> ^ g $x + 1\n=!= f\ng $x :=> ^ 100\n\
                # !> f 5\n# !> g 5\nh $x :=> { ^ f $x + g $x }\n# !> h 1\n";
    run(text).prints("6\n100\n102\n");
    // What that uses counts too, and what is locked later does not.
    let text = "a :=> ^ 1\nb :=> { ^ a }\n=!= b\na :=> ^ 2\nc :=> ^ a + b\n=!= c\n\
                a :=> ^ 3\n# !> b\n# !> c\n# !> a + b\n";
    run(text).prints("1\n3\n4\n");
    // A lock that uses an older lock keeps both.
    let text =
        "a :=> ^ 1\nb :=> ^ a\n=!= b\na :=> ^ 2\nc :=> ^ b * 10 + a\n=!= c\na :=> ^ 3\n# !> c\n";
    run(text).prints("12\n");
    // Also a type that is made later adds nothing.
    let text = "$a @ $b :=> ^ 1\nf $x :=> ^ $x @ $x\n=!= f\n<t> :=> [4] { $a @ $b :=> ^ 7 }\n\
                # !> <t> @ <t>\n# !> f <t>\n# !> f 6\n";
    run(text).prints("7\n1\n1\n");
    let text = "f $x :=> ^ $x + 1\n=!= f\n<t> :=> [4] { $a + $b :=> ^ 7 }\n# f <t>";
    fails(
        text,
        "line 1: '+' does not know what to do with <t> and <int>",
    );
    // All locks share the code of base.eso, or a few would fill the program.
    let all = |line: fn(i32) -> String| (0..40).map(line).collect::<Vec<_>>().concat();
    let text = all(|i| format!("f{i} $x :=> ^ $x * {i}\n=!= f{i}\n# !> f{i} 5\n"));
    run(text).prints(all(|i| format!("{}\n", i * 5)));
}

#[test]
fn a_lock_and_the_rest_do_not_mix() {
    let f =
        "k :=> ^ 1\nline :=> ^ k\nblock :=> { ^ k }\nf :=> ^ line + block * 10\n=!= f\nk :=> ^ 2\n";
    // Finished code of one side is not used by the other one.
    let live = "# !> line + block * 10\n";
    run(format!("{f}{live}# !> f\n{live}# !> f\n")).prints("22\n11\n22\n11\n");
    // A second lock comes too late.
    run(format!("{f}=!= f\n# !> f\n")).prints("11\n");
    // Symbols are still cut in the same way.
    let text =
        "$a @ $b :=> ^ $a + $b\nf $x :=> ^ $x@-1\n=!= f\n$a @- $b :=> ^ 100\n# !> f 5\n# !> 5@-1\n";
    run(text).prints("4\n100\n");
    // A type that was there before the lock adds nothing to it.
    let text = "<t> :=> [4] { }\nf $x :=> ^ $x & $x\n=!= f\n<t> :=> [4] { ~$x :=> ^ 7 }\n\
                # !> <t> & <t>\n# !> (f <t>).0\n# !> f 6\n";
    run(text).prints("7\n0\n6\n");
    // base.eso sees the meanings of types as before.
    let text = "~$x :=> ^ 1\nf :=> ^ 1\n=!= f\n<t> :=> [4] { ~$x :=> ^ 7 }\n# !> <t> & <t>\n";
    run(text).prints("7\n");
}

/// Whatever a program defines after the lock, `f` gives the same as before.
#[test]
fn nothing_gets_into_a_locked_definition() {
    const SIGNS: [&str; 4] = ["@@", "@@%", "%%", "%"];
    const NAMES: [&str; 3] = ["g", "h", "k"];
    let mut random = Random(0x0e50_0010);
    let mut changed = 0;
    for _ in 0..12 {
        let mut define = |part: usize| {
            let (sign, other) = (
                SIGNS[random.below(4)],
                ["+", "-", "*", "&"][random.below(4)],
            );
            let (name, level) = (NAMES[random.below(3)], random.below(100));
            let number = random.below(100);
            match part {
                0 => format!("$a {sign} $b z {level} :=> ^ ($a {other} $b) + {number}\n"),
                1 => format!("{name} $x :=> ^ $x {other} {number}\n"),
                2 => format!("{name} $x :=> {{ y <~ $x {other} {number}; ^ y }}\n"),
                3 => format!("$a {other} $b z {level} :=> ^ ($a !& $b) !& {number}\n"),
                4 => format!("$a {sign} {number} :=> ^ {number}\n{name} 3 :=> ^ {number}\n"),
                5 => format!(
                    "<t> :=> [32] {{\n$a {other} $b z {level} :=> ^ {number}\n~$x :=> ^ $x\n}}\n"
                ),
                6 => format!("<int> :=> [32] {{\n$a {sign} $b.. :=> ^ {number}\n}}\n"),
                _ => format!("$a {sign}{sign} $b :=> ^ 1\n=!= {name}\n"),
            }
        };
        let mut text = String::new();
        for sign in SIGNS {
            writeln!(text, "$a {sign} $b z 50 :=> ^ $a - $b").unwrap();
        }
        for name in NAMES {
            writeln!(text, "{name} $x :=> ^ $x").unwrap();
        }
        for part in [0, 1, 2, 3, 0, 1, 3] {
            text.push_str(&define(part));
        }
        text.push_str(
            "f $x $y :=> {\n  z <~ g $x @@ h $y %% 4 + $x\n  ^ k z @@% $y % 3 - $x * 2 @@ $y\n}\n\
             e $x $y :=> ^ g $x @@ h $y %% 4 + k $x @@% $y % 3 - $x * 2 @@ $y\n",
        );
        let show = "# !> f 3 5\n# !> e 3 5\n";
        let before = run(format!("{text}{show}"));
        let output = String::from_utf8(before.output).unwrap();
        assert_eq!(before.end, Ok(0), "{text}{output}");
        let before = output;
        // The last part locks, so nothing may follow that changes what it locks.
        let mut later = String::new();
        for part in [0, 3, 1, 5, 4, 2, 6, 0, 3, 7] {
            later.push_str(&define(part));
        }
        let free = run(format!("{text}{later}{show}")).output;
        changed += usize::from(free != before.as_bytes());
        run(format!("{text}=!= {{ f e }}\n{later}{show}")).prints(&before);
        // Also if it was used before.
        run(format!("{text}{show}=!= {{ f e }}\n{later}{show}")).prints(before.repeat(2));
    }
    assert!(changed > 9, "{changed}");
}

#[test]
fn only_what_does_not_fit_is_refused() {
    let nested = |depth| format!("# !> {}1{}", "(".repeat(depth), ")".repeat(depth));
    run(nested(300)).prints("1\n");
    fails(&nested(3000), "line 1: this is nested too deep");

    let long = |count| format!("# !> 1{}", " + 1".repeat(count));
    run(long(200)).prints("201\n");
    fails(&long(3000), "line 1: this statement is too long");

    let hole = |count| format!("f{} :=> ^ 1", " $a".repeat(count));
    run(hole(14)).prints("");
    fails(&hole(15), "line 1: this pattern has too many parts");

    // Definitions of one line are copied, so this doubles with every line.
    let doubled = |count| {
        let lines = (1..=count).map(|n| format!("d{n} $x :=> ^ d{0} (d{0} $x)\n", n - 1));
        "d0 $x :=> ^ $x\n".to_string() + &lines.collect::<String>() + &format!("# !> d{count} 1")
    };
    // `d14` alone uses 32767 definitions, which is exactly the limit.
    run(doubled(14)).prints("1\n");
    let one_more = doubled(14).replace("# !> d14 1", "# !> d14 (d0 1)");
    let outcome = run(one_more);
    assert!(
        outcome
            .output
            .ends_with(b": this needs too much code at once\n")
    );
    let outcome = run(doubled(22));
    let output = String::from_utf8_lossy(&outcome.output).into_owned();
    assert!(
        output.ends_with(": this needs too much code at once\n"),
        "{output}"
    );
    assert_eq!(outcome.end, Ok(1));

    // The core has room for 1048576 instructions, but that is not its message.
    let loops = "# @> i : 0..1000 { x <~ x + i }\n".repeat(5);
    let outcome = run(format!("# x <~ 0\n{loops}"));
    let message = "error: line 5: the lines with '#' need too much code\n";
    outcome.ends_with(1, message);

    let types = |count| {
        let types = (0..count).map(|n| format!("<t{n}> :=> [1] {{ }}\n"));
        types.collect::<String>()
    };
    // After a lock, a type needs no more entries than before.
    let meanings = "$a @ $b :=> ^ 2\n".repeat(900);
    let text = format!("$a @ $b :=> ^ 1\nf :=> ^ 1\n=!= f\n<t> :=> [4] {{\n{meanings}}}\n");
    run(text).prints("");
    // Three of 62 are `<int>`, `<bit>` and `<str>`.
    run(types(59)).prints("");
    fails(&types(60), "line 60: too many types");
}

/// Whatever the program is, base has to end with a message of its own.
#[test]
fn nonsense_does_no_harm() {
    const PIECES: [&str; 33] = [
        "=!=", "#", "!>", "<~", "+", "-", "~", "><", "!&", "^", "(", ")", "{", "}", "[4]", "$x",
        "$&y", "$z..", ".", "..", ":", "@>", ":=>", "z 45", "like +", "1", "7", "x", "f", "<int>",
        "<bit>", ";", "\n",
    ];
    const LINES: [&str; 7] = [
        "=!= { + f }",
        "f $x :=> ^ $x + 1",
        "x <~ 3",
        "!> f x",
        "<nib> :=> [4] { ~$a :=> ^ $a }",
        "@> i : 0..3 { !> i }",
        "$a plus $b z 70 :=> { y <~ $a; ^ y + $b }",
    ];
    let mut random = Random(0x0e50_0070);
    for _ in 0..150 {
        let mut program = String::new();
        for _ in 0..=random.below(6) {
            let mut words: Vec<&str> = LINES[random.below(LINES.len())].split(' ').collect();
            if !words.contains(&":=>") {
                words.insert(0, "#");
            }
            for _ in 0..random.below(3) {
                let piece = PIECES[random.below(PIECES.len())];
                let place = random.below(words.len());
                if random.below(2) == 0 {
                    words.insert(place, piece);
                } else {
                    words[place] = piece;
                }
            }
            program.push_str(&words.join(" "));
            program.push('\n');
        }
        let outcome = run(&program);
        let output = String::from_utf8(outcome.output).expect("the output is text");
        let last = output.lines().last().unwrap_or_default();
        match outcome.end {
            Ok(0) => assert!(!last.starts_with("error"), "{program}\n{output}"),
            Ok(1) => assert!(last.starts_with("error: line "), "{program}\n{output}"),
            end => panic!("{program}\n{output}\n{end:?}"),
        }
    }
}

/// Whatever stands in a block, base has to find its end or a mistake.
#[test]
fn nonsense_in_c_does_no_harm() {
    const PIECES: [&str; 20] = [
        "{", "}", "}", "\"", "'", "/", "*", "/*", "*/", "//", "\\", "\n", "$", "$$", "$a", "$none",
        "=", "(c_str)", "x", " ",
    ];
    let mut random = Random(0x0e50_00c0);
    let mut good = 0;
    for _ in 0..400 {
        let pieces = (0..random.below(12)).map(|_| PIECES[random.below(PIECES.len())]);
        let text = format!("f $a :=> !c> {{ {} }}\n", pieces.collect::<String>());
        let outcome = run(&text);
        let output = String::from_utf8(outcome.output).unwrap();
        match outcome.end {
            Ok(0) => good += usize::from(output.is_empty()),
            Ok(1) => assert!(output.starts_with("error: line "), "{text}\n{output}"),
            end => panic!("{text}\n{output}\n{end:?}"),
        }
    }
    assert!(good > 20, "{good}");
}
