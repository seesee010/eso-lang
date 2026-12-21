// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::Layer;

/// What an instruction does. The names follow the table in the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    Nand,
    Jump,
    ReadPointer,
    WritePointer,
    Input,
    Output,
    Open,
    Close,
    Quit,
    Label,
    Append,
    Define,
    Call,
    Return,
    Lock,
    Border,
    /// Legal to store, fails only when it is executed.
    Unknown(u8),
}

impl From<u8> for Op {
    fn from(byte: u8) -> Self {
        match byte {
            b'n' => Self::Nand,
            b'j' => Self::Jump,
            b'r' => Self::ReadPointer,
            b'w' => Self::WritePointer,
            b'i' => Self::Input,
            b'o' => Self::Output,
            b'f' => Self::Open,
            b'z' => Self::Close,
            b'q' => Self::Quit,
            b'l' => Self::Label,
            b'a' => Self::Append,
            b'd' => Self::Define,
            b'c' => Self::Call,
            b'e' => Self::Return,
            b'x' => Self::Lock,
            b'g' => Self::Border,
            other => Self::Unknown(other),
        }
    }
}

impl Op {
    /// How many operands the seed text must give, or `None` if any number
    /// that fits is fine.
    pub(crate) fn operand_count(self) -> Option<usize> {
        match self {
            Self::Close | Self::Return => Some(0),
            Self::Input
            | Self::Output
            | Self::Quit
            | Self::Label
            | Self::Append
            | Self::Define
            | Self::Call
            | Self::Lock
            | Self::Border => Some(1),
            Self::Jump | Self::ReadPointer | Self::WritePointer => Some(2),
            Self::Nand | Self::Open => Some(3),
            Self::Unknown(_) => None,
        }
    }
}

/// One stored instruction, 16 bytes. Operands that `op` does not use are kept
/// but never looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Instruction {
    pub(crate) op: Op,
    pub(crate) layer: Layer,
    pub(crate) operands: [u32; 3],
}
