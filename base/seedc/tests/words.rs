// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Levels 1 to 4 of the tower: the core reads a file and lists its words.

mod common;

use std::sync::OnceLock;

use common::Outcome;
use seedc::Source;

const FILES: [(&str, &str); 6] = [
    ("0-bits.sc", include_str!("../../seed/0-bits.sc")),
    (
        "1-characters.sc",
        include_str!("../../seed/1-characters.sc"),
    ),
    ("2-reading.sc", include_str!("../../seed/2-reading.sc")),
    ("3-ignoring.sc", include_str!("../../seed/3-ignoring.sc")),
    ("4-names.sc", include_str!("../../seed/4-names.sc")),
    ("list-words.sc", include_str!("../../seed/list-words.sc")),
];

fn run(program: impl AsRef<[u8]>) -> Outcome {
    static SEED: OnceLock<String> = OnceLock::new();
    let seed = SEED.get_or_init(|| {
        let sources = FILES.map(|(name, text)| Source { name, text });
        seedc::compile(&sources).expect("the tower compiles")
    });
    common::run(seed, program)
}

/// Every word on a line of its own.
fn lines(words: &[impl AsRef<str>]) -> String {
    words
        .iter()
        .flat_map(|word| [word.as_ref(), "\n"])
        .collect()
}

#[track_caller]
fn lists(program: impl AsRef<[u8]>, words: &[&str]) {
    run(program).prints(lines(words));
}

#[test]
fn a_file_without_words_lists_nothing() {
    for program in [
        "",
        " ",
        "\n",
        " \t\r\n ",
        "--",
        "-- a",
        "-- a\n",
        "  -- a\n -- b",
    ] {
        lists(program, &[]);
    }
}

#[test]
fn words_end_where_another_kind_begins() {
    lists("a", &["a"]);
    lists("fact $n:=>{", &["fact", "$", "n", ":=>", "{"]);
    lists("x<~5;y", &["x", "<~", "5", ";", "y"]);
    lists("_a1 1a", &["_a1", "1a"]);
}

#[test]
fn brackets_stay_alone() {
    lists("([{,;}])", &["(", "[", "{", ",", ";", "}", "]", ")"]);
}

#[test]
fn a_word_is_listed_once() {
    lists("b a b\na b", &["b", "a"]);
    // One is the beginning of the other.
    lists("ab a abc a ab abc", &["ab", "a", "abc"]);
}

#[test]
fn comments_end_with_their_line() {
    lists("a -- b c\nd", &["a", "d"]);
    lists("a--b", &["a"]);
    lists("a - - b", &["a", "-", "b"]);
    lists("<~--b\nc", &["<~", "c"]);
    lists("a ---- b\n-", &["a", "-"]);
}

#[test]
fn a_text_is_one_word() {
    lists(r#""a -- b" c"#, &[r#""a -- b""#, "c"]);
    lists(r#""a\"b"c"#, &[r#""a\"b""#, "c"]);
    lists(r#""a\\"b"#, &[r#""a\\""#, "b"]);
    lists(r#""""#, &[r#""""#]);
    lists(r#"a"b"c"#, &["a", r#""b""#, "c"]);
}

#[test]
fn letters_beyond_ascii_belong_to_names() {
    lists("größe<~1", &["größe", "<~", "1"]);
}

#[test]
fn a_text_has_to_end_on_its_line() {
    for program in ["\"", "\"a", "\"a\nb\"", "\"a\\", "\"a\\\"", "\"a\\\nb\""] {
        run(program).ends_with(1, "error: this text does not end\n");
    }
}

#[test]
fn characters_without_a_meaning_are_refused() {
    for byte in (0..32).chain([127]) {
        if matches!(byte, b'\t' | b'\r' | b'\n') {
            lists([b'a', byte, b'b'], &["a", "b"]);
        } else {
            run([b'a', byte, b'b']).ends_with(1, "error: a character that means nothing\n");
        }
    }
}

#[test]
fn control_characters_are_refused_in_a_text() {
    // Read as an end, the 0 would make one word of these two.
    run(b"\"a\0b\" \"a\0xdw\"").ends_with(1, "error: a character that means nothing\n");
    for byte in (0..32).chain([127]) {
        let program = [b'"', byte, b'"'];
        match byte {
            b'\t' => run(program).prints("\"\t\"\n"),
            b'\n' => run(program).ends_with(1, "error: this text does not end\n"),
            _ => run(program).ends_with(1, "error: a character that means nothing\n"),
        }
    }
}

#[test]
fn every_visible_character_has_its_kind() {
    for byte in (b'!'..=b'~').chain(128..=255) {
        let program = [b'a', byte, b'+', byte, b'a'];
        let parts: &[&[u8]] = match byte {
            b'(' | b')' | b'[' | b']' | b'{' | b'}' | b';' | b',' => &[b"a", &program[1..2], b"+"],
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | 128.. => {
                &[&program[..2], b"+", &program[3..]]
            }
            // Between two quotes stands a text, and all others are symbols.
            _ => &[b"a", &program[1..4]],
        };
        let mut lines = parts.join(&b'\n');
        lines.push(b'\n');
        if byte == b'a' {
            // `aa` stands there twice.
            lines = b"aa\n+\n".to_vec();
        }
        assert_eq!(run(program).output, lines, "for the byte {byte}");
    }
}

#[test]
fn there_is_room_for_16383_words() {
    let mut words: Vec<String> = (0..16_383).map(|n| format!("w{n}")).collect();
    // Many of them share a list, and all of them have to be found again.
    run(lines(&words).repeat(2)).prints(lines(&words));
    words.push(String::from("more"));
    run(lines(&words)).ends_with(1, "error: too many words\n");
}

#[test]
fn there_is_room_for_512_kib_of_text() {
    // One more for the 0 behind it.
    let word = "a".repeat(512 * 1024 - 2);
    lists(&word, &[&word]);
    run(format!("{word}aa")).ends_with(1, "error: too many words\n");
}

#[test]
fn a_known_word_takes_no_more_room() {
    let word = "a".repeat(1023);
    run(format!("{word}\n").repeat(600)).prints(format!("{word}\n"));
}

#[test]
fn random_files_give_the_same_words_as_a_simple_reader() {
    // xorshift32 with a fixed start, so that a failure comes back.
    let mut state = 0x0e50_ba5e_u32;
    let mut random = |limit: usize| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize % limit
    };
    let pieces = [
        "a",
        "b",
        "ab",
        "_",
        "1",
        "ä",
        "-",
        "--",
        "<",
        ":=>",
        "$",
        "(",
        "}",
        ";",
        " ",
        "\n",
        "\t",
        "\"a\"",
        "\"-- \\\" \"",
        "\"\\\\\"",
    ];
    for _ in 0..400 {
        let length = random(60);
        let program: String = (0..length).map(|_| pieces[random(pieces.len())]).collect();
        let words = words(&program);
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        lists(&program, &words);
    }
}

/// The same rules once more, as simple as possible. Knows no errors.
fn words(program: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut rest = program;
    let kind = |c: char| match c {
        '(' | ')' | '[' | ']' | '{' | '}' | ';' | ',' => 0,
        '"' => 1,
        _ if c == '_' || c.is_alphanumeric() => 2,
        _ => 3,
    };
    loop {
        rest = rest.trim_start();
        if rest.starts_with("--") {
            rest = rest.split_once('\n').map_or("", |(_, rest)| rest);
            continue;
        }
        let Some(first) = rest.chars().next() else {
            return words;
        };
        let length = match kind(first) {
            0 => 1,
            1 => {
                let mut end = 1;
                while !rest[end..].starts_with('"') {
                    end += if rest[end..].starts_with('\\') { 2 } else { 1 };
                }
                end + 1
            }
            same => {
                let ends = |(at, c): (usize, char)| {
                    c.is_whitespace() || kind(c) != same || rest[at..].starts_with("--")
                };
                let mut all = rest.char_indices();
                all.position(ends).map_or(rest.len(), |n| {
                    rest.chars().take(n).map(char::len_utf8).sum()
                })
            }
        };
        let (word, after) = rest.split_at(length);
        if words.iter().all(|known| known != word) {
            words.push(String::from(word));
        }
        rest = after;
    }
}
