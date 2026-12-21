// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Builds seeds from the levels of the tower, and random input for them.

use seedc::Source;

/// The levels of the tower, from the bottom to the top.
const LEVELS: [(&str, &str); 7] = [
    ("0-bits.sc", include_str!("../../../seed/0-bits.sc")),
    (
        "1-characters.sc",
        include_str!("../../../seed/1-characters.sc"),
    ),
    ("2-reading.sc", include_str!("../../../seed/2-reading.sc")),
    ("3-ignoring.sc", include_str!("../../../seed/3-ignoring.sc")),
    ("4-names.sc", include_str!("../../../seed/4-names.sc")),
    (
        "5-arithmetic.sc",
        include_str!("../../../seed/5-arithmetic.sc"),
    ),
    ("6-numbers.sc", include_str!("../../../seed/6-numbers.sc")),
];

/// Compiles the whole tower with `text` on top of it.
pub fn compile(text: &str) -> String {
    let mut files = LEVELS.to_vec();
    files.push(("top.sc", text));
    let sources: Vec<Source> = files
        .into_iter()
        .map(|(name, text)| Source { name, text })
        .collect();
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
