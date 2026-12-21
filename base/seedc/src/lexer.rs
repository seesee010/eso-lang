// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::rc::Rc;

use crate::Source;
use crate::error::{Error, Place, Problem};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Token {
    Name(String),
    Number(u32),
    Text(Vec<u8>),
    Symbol(&'static str),
    /// A line break or `;`.
    End,
}

/// Longer ones first, so that they win.
const SYMBOLS: [&str; 13] = [
    ">>", "{", "}", "(", ")", "=", ".", "+", "-", "*", "/", "%", "&",
];

/// Cuts a file into tokens. Every token knows its place.
pub(crate) fn tokens(source: &Source) -> Result<Vec<(Token, Place)>, Error> {
    let file: Rc<str> = Rc::from(source.name);
    let mut tokens = Vec::new();
    for (index, line) in source.text.lines().enumerate() {
        let place = Place {
            file: Rc::clone(&file),
            line: index + 1,
        };
        let mut rest = line;
        loop {
            rest = rest.trim_start();
            if rest.is_empty() || rest.starts_with("--") {
                break;
            }
            let (token, after) = token(rest).map_err(|problem| problem.at(&place))?;
            tokens.push((token, place.clone()));
            rest = after;
        }
        tokens.push((Token::End, place));
    }
    Ok(tokens)
}

fn token(text: &str) -> Result<(Token, &str), Problem> {
    if let Some(rest) = text.strip_prefix(';') {
        return Ok((Token::End, rest));
    }
    if let Some(rest) = text.strip_prefix('"') {
        let (bytes, rest) = quoted(rest, '"')?;
        return Ok((Token::Text(bytes), rest));
    }
    if let Some(rest) = text.strip_prefix('\'') {
        let (bytes, rest) = quoted(rest, '\'')?;
        let [byte] = bytes[..] else {
            return Err(Problem::NotOneCharacter);
        };
        return Ok((Token::Number(u32::from(byte)), rest));
    }
    for symbol in SYMBOLS {
        if let Some(rest) = text.strip_prefix(symbol) {
            return Ok((Token::Symbol(symbol), rest));
        }
    }
    let is_word = |character: char| character.is_ascii_alphanumeric() || character == '_';
    let end = text.find(|character| !is_word(character));
    let (word, rest) = text.split_at(end.unwrap_or(text.len()));
    let Some(first) = word.chars().next() else {
        let unknown = text.chars().next().unwrap_or_default();
        return Err(Problem::UnknownCharacter(unknown));
    };
    if first.is_ascii_digit() {
        return number(word).map(|number| (Token::Number(number), rest));
    }
    Ok((Token::Name(String::from(word)), rest))
}

fn number(word: &str) -> Result<u32, Problem> {
    if let Some(letter) = word.chars().find(|character| !character.is_ascii_digit()) {
        return Err(Problem::UnknownCharacter(letter));
    }
    word.parse().map_err(|_| Problem::NumberTooBig)
}

/// The bytes up to `end`, and what comes after it.
fn quoted(text: &str, end: char) -> Result<(Vec<u8>, &str), Problem> {
    let mut bytes = Vec::new();
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        let character = match character {
            '\\' => match characters.next().ok_or(Problem::TextWithoutEnd)? {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '0' => '\0',
                same @ ('\\' | '\'' | '"') => same,
                other => return Err(Problem::UnknownEscape(other)),
            },
            _ if character == end => return Ok((bytes, characters.as_str())),
            _ => character,
        };
        bytes.extend(character.encode_utf8(&mut [0; 4]).bytes());
    }
    Err(Problem::TextWithoutEnd)
}
