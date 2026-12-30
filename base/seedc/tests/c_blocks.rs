// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Level 9 of the tower: definitions in C, `!c>`, and headers, `!c<`.

mod c;
mod common;
mod tower;

use std::fmt::Write;

use c::{compile, fails, program, run_c_to_end};
use tower::Random;

/// Compiles `text` into a program that has to stop with `code` and `errors`.
#[track_caller]
fn stops(text: &str, code: i32, printed: &str, errors: &str) {
    let output = compile(text).output;
    let ended = run_c_to_end(&String::from_utf8(output).unwrap());
    assert_eq!(ended, (code, printed.to_string(), errors.to_string()));
}

#[test]
fn a_new_pattern_can_mean_c() {
    let text = "$a / $b z 90 :=> !c> { $$ = $a / $b; }\n\
                $a % $b z 90 :=> !c> {\n  $$ = $a % $b;\n  if ($$ < 0) $$ += $b;\n}\n\
                !> 42 / 5\n!> -7 % 5\n!> 1 + 20 / 4\n\
                half $n :=> { ^ $n / 2 }\n!> half (half 100)\n";
    program(text, "", "8\n3\n6\n25\n");
}

#[test]
fn numbers_survive_the_way_to_c_and_back() {
    let mut random = Random(0x0e50_000c);
    let mut text = String::from("$a xor $b :=> !c> { $$ = $a ^ $b; }\n");
    let mut expected = String::new();
    for _ in 0..40 {
        let mut value = || match random.below(8) {
            0 => 0,
            1 => 1 << 31,
            _ => random.next(),
        };
        let (a, b) = (value(), value());
        writeln!(text, "!> {a} xor {b}").unwrap();
        writeln!(expected, "{}", (a ^ b).cast_signed()).unwrap();
    }
    program(&text, "", &expected);
}

#[test]
fn c_without_a_result_only_does_something() {
    let text = "say $t $b :=> !c> {\n  if (!$b) $none;\n  (void)printf(\"%s!\\n\", $t.p);\n}\n\
                say \"one\" 1.0\nsay \"two\" 0.0\nsay \"three\" 1.0\nnothing :=> !c> { }\nnothing\n";
    program(text, "", "one!\nthree!\n");
    fails("f :=> !c> { }\n!> f", "line 2: this gives no value");
    // Without a program there is no C.
    compile("f :=> !c> { }\n# !> 1").prints("1\n");
    let output = compile("!> 1").output;
    assert!(!String::from_utf8(output).unwrap().contains("c_str"));
}

#[test]
fn c_that_gives_nothing_ends_the_program() {
    let text = "\nroot $n :=> !c> {\n  if ($n < 0) $none;\n  $$ = 0;\n  \
                while ($$ * $$ < $n) $$ += 1;\n}\n!> root 49\n!> root (0 - 1)\n!> 5\n";
    stops(text, 1, "7\n", "error: line 2: this gives nothing\n");
}

#[test]
fn headers_come_before_everything() {
    let text = "!> biggest\n!c< \"limits.h\"\nbiggest :=> !c> { $$ = INT_MAX; }\n!> biggest";
    fails(text, "line 1: 'biggest' is not defined");
    let text =
        "biggest :=> !c> { $$ = INT_MAX; }\n!> biggest\n!c< \"limits.h\"; !c< \"stdio.h\"\n!> 1";
    program(text, "", "2147483647\n1\n");
    compile("!c< \"limits.h\"\n# !> 1").prints("1\n");
}

/// The characters of all texts that C gives have room for 524288.
#[test]
fn texts_from_c_have_a_limit() {
    let text = "f $n :=> !c> { static char c[600000]; $$ = (c_str){c, (size_t)$n}; }\n\
                x <~ f 524287\nx <~ f 1\n!> 1\nx <~ f 0\n!> 2\nx <~ f 1\n!> 3\n";
    stops(
        text,
        1,
        "1\n2\n",
        "error: no room for more texts (16777216)\n",
    );
}
