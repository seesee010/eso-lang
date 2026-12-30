// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Builds seeds from the levels of the tower, and random input for them.

use seedc::Source;

/// The files of the tower, from the bottom to the top.
macro_rules! tower {
    ($($name:literal)*) => {
        [$(Source { name: $name, text: include_str!(concat!("../../../seed/", $name)) }),*]
    };
}
const TOWER: [Source; 19] = tower! {
    "0-bits.sc"
    "1-characters.sc"
    "2-reading.sc"
    "3-ignoring.sc"
    "4-names.sc"
    "5-arithmetic.sc"
    "6-numbers.sc"
    "7-1-records.sc"
    "7-2-tokens.sc"
    "7-3-patterns.sc"
    "7-4-trees.sc"
    "7-5-code.sc"
    "7-6-meaning.sc"
    "7-7-uses.sc"
    "7-8-core-words.sc"
    "7-9-files.sc"
    "7-9-locks.sc"
    "9-c-blocks.sc"
    "9-c.sc"
};

/// Compiles the tower up to the file `last`, with `text` on top of it.
pub fn compile(last: &str, text: &str) -> String {
    let last = TOWER.iter().position(|source| source.name == last);
    let mut sources = TOWER[..=last.expect("the file is in the list")].to_vec();
    sources.push(Source {
        name: "top.sc",
        text,
    });
    seedc::compile(&sources).expect("the tower compiles")
}

/// Random numbers (xorshift32) that are the same in every run, so that a
/// failure comes back.
pub struct Random(pub u32);

impl Random {
    pub fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// A number below `limit`.
    pub fn below(&mut self, limit: usize) -> usize {
        self.next() as usize % limit
    }
}
