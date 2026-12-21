// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

/// How many rights code has. 0 is base, 1 the main program, 2 and up are
/// libraries. Higher means fewer rights.
///
/// A type of its own, because cells and bytes are `u8` as well and stand next
/// to a layer in many calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Layer(pub(crate) u8);

impl Layer {
    pub const BASE: Self = Self(0);
    pub const MAIN: Self = Self(1);
    /// The last one that a library can get.
    pub const MAX: Self = Self(u8::MAX);

    /// The layer with the next fewer rights, or `None` after the last one.
    pub(crate) fn next(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }
}

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
