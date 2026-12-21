// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;
use std::path::PathBuf;

use crate::Layer;
use crate::files::MAX_FILES;
use crate::machine::{MAX_CALLS, MAX_CODE};

/// Everything that can stop the machine. `Display` gives the text from the
/// contract, without the leading `error: `.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    CannotChange(u32),
    NotYoursToLock(u32),
    NothingToLock(u32),
    NotDefined(u32),
    BelongsToBase(u32),
    OutsideOfWorld(u32),
    NoSuchLabel(u32),
    LabelExists(u32),
    /// The label is in code with more rights than the jumper has.
    JumpNotAllowed {
        from: Layer,
        to: Layer,
        label: u32,
    },
    /// Code would run on into code with more rights.
    RunsOn {
        from: Layer,
        to: Layer,
    },
    CloseNotAllowed(Layer),
    BorderNotAllowed(Layer),
    NoFileToClose,
    UnknownOperator(u8),
    TooMuchCode,
    TooManyLabels(u32),
    TooManyDefinitions(u32),
    TooDeep,
    TooManyFiles,
    TooManyLayers,
    /// Holds the number of instructions read before the broken one.
    BrokenSeed(usize),
    CannotOpenBase(PathBuf),
    CannotOpenProgram(PathBuf),
    /// Holds the layer of the file.
    CannotRead(Layer),
    CannotWrite,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CannotChange(k) => write!(f, "can not change ({k})"),
            Self::NotYoursToLock(k) => write!(f, "not yours to lock ({k})"),
            Self::NothingToLock(k) => write!(f, "nothing to lock ({k})"),
            Self::NotDefined(k) => write!(f, "is not defined ({k})"),
            Self::BelongsToBase(at) => write!(f, "this memory belongs to base ({at})"),
            Self::OutsideOfWorld(at) => write!(f, "address outside of the world ({at})"),
            Self::NoSuchLabel(k) => write!(f, "no such label ({k})"),
            Self::LabelExists(k) => write!(f, "label already exists ({k})"),
            Self::JumpNotAllowed { from, to, label } => {
                write!(f, "layer {from} tried to jump into layer {to} ({label})")
            }
            Self::RunsOn { from, to } => {
                write!(
                    f,
                    "layer {from} would run on into layer {to}, there is no 'e' between"
                )
            }
            Self::CloseNotAllowed(layer) => {
                write!(f, "layer {layer} tried to close a file, only base may")
            }
            Self::BorderNotAllowed(layer) => {
                write!(f, "layer {layer} tried to move the border, only base may")
            }
            Self::NoFileToClose => write!(f, "there is no file to close"),
            Self::UnknownOperator(op) => write!(f, "the core does not know this ({op})"),
            Self::TooMuchCode => write!(f, "too much code ({MAX_CODE})"),
            Self::TooManyLabels(k) => write!(f, "too many labels ({k})"),
            Self::TooManyDefinitions(k) => write!(f, "too many definitions ({k})"),
            Self::TooDeep => write!(f, "too deep ({MAX_CALLS})"),
            Self::TooManyFiles => write!(f, "too many files ({MAX_FILES})"),
            Self::TooManyLayers => write!(f, "too many layers ({})", Layer::MAX),
            Self::BrokenSeed(count) => {
                write!(f, "seed is broken after instruction ({count})")
            }
            Self::CannotOpenBase(path) => write!(f, "can not open base ({})", path.display()),
            Self::CannotOpenProgram(path) => {
                write!(f, "can not open program ({})", path.display())
            }
            Self::CannotRead(layer) => write!(f, "can not read a file ({layer})"),
            Self::CannotWrite => write!(f, "can not write (0)"),
        }
    }
}

impl std::error::Error for Error {}
