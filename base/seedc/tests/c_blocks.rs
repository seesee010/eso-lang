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
fn c_gets_and_gives_every_type() {
    let int = "minus $n :=> !c> { $$ = -$n; }\n!> minus 5\n!> minus (minus 7)\n";
    program(int, "", "-5\n7\n");
    // Everything but 0 is a 1.
    let bit = "even $n :=> !c> { $$ = (c_bit)($n % 2 == 0); }\n\
               both $a $b :=> !c> { $$ = ( c_bit ) (2 * ($a & $b)); }\n\
               !> even 4\n!> even 5\n!> both 1.0 (even 2)\n?> even 6 { !> 6 }\n";
    program(bit, "", "1\n0\n1\n6\n");
    let text = "tail $t :=> !c> { $$ = (c_str){$t.p + 1, $t.n - 1}; }\n\
                empty :=> !c> { $$ = (c_str){\"\", 0}; }\n\
                ends $t :=> !c> { $$ = $t.p[$t.n]; }\n\
                !> tail \"abc\"\n!> tail (tail \"abc\")\n!> empty\n!> ends \"abc\"\n";
    program(text, "", "bc\nc\n\n0\n");
    // A cast that is part of the C says nothing.
    let sum = "sum $a $b :=> !c> { $$ = (int32_t)((unsigned)$a + (unsigned)$b); }\n\
               big $a :=> !c> { $$ = (unsigned)$a / 2 == 20; }\n!> sum 40 2\n!> big 40\n";
    program(sum, "", "42\n1\n");
    // The result is taken before the variables of the block are gone.
    let local = "abc $n :=> !c> {\n  char s[4] = \"abc\";\n  s[0] = (char)('a' + $n);\n  \
                 $$ = (c_str){s, 3};\n}\n!> abc 1\nx <~ abc 2\n!> abc 3\n!> x\n";
    program(local, "", "bbc\ndbc\ncbc\n");
    // Without an assignment it is 0 or empty.
    let none = "f $a :=> !c> { if ($a) $$ = 5; }\ng $a :=> !c> { if ($a) $$ = (c_bit)1; }\n\
                h $a :=> !c> { if ($a) $$ = (c_str){\"x\", 1}; }\n\
                !> f 0\n!> g 0\n!> h 0\n!> f 1\n!> g 1\n!> h 1\n";
    program(none, "", "0\n0\n\n5\n1\nx\n");
    // Once for each combination of types.
    let any = "size $x $y :=> !c> { $$ = (int32_t)(sizeof $x + sizeof $y); }\n\
               !> size 1 2\n!> size 1.0 2\n!> (size \"a\" 1) - size \"a\" \"b\" < 0\n";
    program(any, "", "8\n8\n1\n");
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
fn a_block_of_c_is_there_once() {
    // A new definition does not make another one, but other types do.
    let text = "tick $x :=> !c> { static int32_t n = 0; $$ = ++n; }\n!> tick 1\nf :=> ^ 1\n\
                !> tick 1\n!> tick 1.0\n!> tick 5\n";
    program(text, "", "1\n2\n1\n3\n");
}

#[test]
fn c_that_gives_nothing_ends_the_program() {
    let text = "\nroot $n :=> !c> {\n  if ($n < 0) $none;\n  $$ = 0;\n  \
                while ($$ * $$ < $n) $$ += 1;\n}\n!> root 49\n!> root (0 - 1)\n!> 5\n";
    stops(text, 1, "7\n", "error: line 2: this gives nothing\n");
}

/// Base looks for the end of the block and for holes, but not in quotes and comments.
#[test]
fn quotes_and_comments_are_left_alone() {
    let text = "f $a :=> !c> {\n\
                \x20 const char *s = \"} $a $$ \\\" '\"; /* } $x \" */\n\
                \x20 char c = '}', d = '\\'', e = '\"'; // } $x '\n\
                \x20 if ($a) { (void)puts(s); }\n\
                \x20 $$ = c + d + e;\n\
                }\n!> f 1\n";
    program(text, "", "} $a $$ \" '\n198\n");
    // The last line of a block can be a comment or a line for the preprocessor.
    program("f :=> !c> { $$ = 3; // three\n}\n!> f\n", "", "3\n");
    program(
        "f :=> !c> {\n#define SIX 6\n  $$ = SIX;\n#undef SIX }\n!> f\n",
        "",
        "6\n",
    );
}

#[test]
fn c_can_have_line_ends_with_two_characters() {
    let text = "f $a :=> !c> {\r\n  $$ = (c_str){\"abc\\\r\ndef\", 6};\r\n}\r\n!> f 1\r\n";
    program(text, "", "abcdef\n");
    // The comment goes on, so the block does not end there.
    fails("f :=> !c> { // \\\r\n }", "line 1: this block does not end");
}

/// `!c>` and `!c<` are no symbols, C begins with them only where it can stand.
#[test]
fn other_lines_can_still_look_like_c() {
    let text =
        "!$x :=> ^ ~$x\nc <~ 3\n!> !c<5\n!> !c>5\nf :=> !c>{ $$ = 1; }\n!> f\n!c<\"stdio.h\"\n";
    program(text, "", "1\n0\n1\n");
}

#[test]
fn names_in_c_belong_to_c() {
    // The holes and the result have names of their own there.
    let text = "f $int $r $eso_r :=> !c> { int32_t r = $int; $$ = r - $r + $eso_r; }\n!> f 9 4 1\n";
    program(text, "", "6\n");
    // With two holes of one name the last one counts, as in eso.
    let text = "f $a $a :=> !c> { $$ = $a; }\ng $a $a :=> ^ $a\n!> f 1 2\n!> g 1 2\n";
    program(text, "", "2\n2\n");
}

#[test]
fn c_goes_everywhere_where_eso_goes() {
    let text = "inc $n :=> !c> { $$ = $n + 1; }\n\
                down $n :=> {\n  ?> $n == 0 { ^ inc 0 }\n  ^ inc (down ($n - 1))\n}\n!> down 5\n\
                x <~ 0\n@> x < 3 { x <~ inc x }\n!> x\n\
                @> i : 1..2 { !> inc i }\n\
                !> x + inc (x <~ 5) + x\n\
                <int> :=> [32] { $a /// $b z 90 :=> !c> { $$ = $a / $b; } }\n!> 9 /// 2\n";
    program(text, "", "6\n3\n2\n3\n14\n4\n");
    // What a line with `#` prints comes first, and needs no C.
    let text = "inc $n :=> !c> { $$ = $n + 1; }\n!> inc 1\n# !> 7\n";
    program(text, "7\n", "2\n");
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

#[test]
fn c_and_eso_can_replace_each_other() {
    let c = ":=> !c> { $$ = 1; }";
    let text = format!("<t> :=> [4] {{ one {c} }}\nf {c}\nf :=> ^ 2\n!> f\n!> one\n");
    program(&text, "", "2\n1\n");
    // More holes or more text make another pattern.
    let text = format!("f $a :=> ^ 5\nf $a $b {c}\n$a + 7 {c}\n!> f 1\n!> 5 + 7\n!> 5 + 8\n");
    program(&text, "", "5\n1\n13\n");
    // Another meaning may use C, only it can not be C itself.
    let text = "plus $a $b :=> !c> { $$ = $a + $b; }\n$a + $b :=> ^ plus $a $b\n!> 20 + 22\n";
    program(text, "", "42\n");
}

/// So a mistake in C is reported with the line in the eso file.
#[test]
fn the_c_compiler_knows_the_lines_of_eso() {
    let text = "f :=> !c> {\n  $$ = 1;\n}\n\ng $a :=> !c> { $$ = __LINE__;\n  $$ += __LINE__ * 100; }\n!> f + g 1\n";
    program(text, "", "606\n");
    let output = String::from_utf8(compile(text).output).unwrap();
    assert!(output.contains("\n#line 5 \"program.eso\"\n"));
}

/// C gets a copy, which nobody else could free.
#[test]
fn copies_of_texts_are_freed() {
    let text = "f $a $s $t :=> !c> { $$ = $a + (int32_t)($s.n + $t.n); }\n!> f 1 \"ab\" \"c\"\n";
    program(text, "", "4\n");
    let output = String::from_utf8(compile(text).output).unwrap();
    assert!(output.contains("(const int32_t eso_h0, const c_str eso_h1, const c_str eso_h2);\n"));
    let free = |hole| format!("  eso_free_str(eso_h{hole});\n");
    assert!(output.contains(&(free(1) + &free(2) + "}\n")));
    assert!(!output.contains(&free(0)));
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
