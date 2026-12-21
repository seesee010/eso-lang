// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;
use std::rc::Rc;

/// Where something stands in the files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) file: Rc<str>,
    pub(crate) line: usize,
}

/// What is wrong, without the place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Problem {
    UnknownCharacter(char),
    TextWithoutEnd,
    NotOneCharacter,
    UnknownEscape(char),
    NumberTooBig,
    Expected {
        wanted: &'static str,
        found: String,
    },
    BlockWithoutEnd,
    TooDeep,
    NotDefined(String),
    AlreadyDefined(String),
    NotANumber(String),
    NotAMacro(String),
    ArgumentCount {
        name: String,
        wanted: usize,
        found: usize,
    },
    LeaveOutsideLoop,
    NotAtTheTop(&'static str),
    BadArithmetic,
    NoCells,
    ValueTooBig,
    WorldFull,
    TooMuchCode,
    TooManyLabels,
    TooManyProcs,
}

impl Problem {
    pub(crate) fn at(self, place: &Place) -> Error {
        Error {
            place: place.clone(),
            problem: self,
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCharacter(character) => write!(f, "{character:?} has no meaning here"),
            Self::TextWithoutEnd => write!(f, "this text does not end"),
            Self::NotOneCharacter => write!(f, "'' needs exactly one character of one byte"),
            Self::UnknownEscape(character) => write!(f, "'\\{character}' does not exist"),
            Self::NumberTooBig => write!(f, "this number is too big"),
            Self::Expected { wanted, found } => write!(f, "expected {wanted}, found {found}"),
            Self::BlockWithoutEnd => write!(f, "this block does not end"),
            Self::TooDeep => write!(f, "this is nested too deep"),
            Self::NotDefined(name) => write!(f, "'{name}' is not defined"),
            Self::AlreadyDefined(name) => write!(f, "'{name}' already exists"),
            Self::NotANumber(name) => write!(f, "'{name}' is no number and no cell"),
            Self::NotAMacro(name) => write!(f, "'{name}' is no macro"),
            Self::ArgumentCount {
                name,
                wanted,
                found,
            } => write!(f, "'{name}' takes {wanted} arguments, found {found}"),
            Self::LeaveOutsideLoop => write!(f, "there is no loop to leave"),
            Self::NotAtTheTop(what) => write!(f, "'{what}' is only allowed outside of blocks"),
            Self::BadArithmetic => write!(f, "the result does not fit into 32 bits"),
            Self::NoCells => write!(f, "there have to be cells to reserve"),
            Self::ValueTooBig => write!(f, "the value does not fit into these cells"),
            Self::WorldFull => write!(f, "the world has no cells left"),
            Self::TooMuchCode => write!(f, "this is more code than the core takes"),
            Self::TooManyLabels => write!(f, "these are more labels than the core has"),
            Self::TooManyProcs => write!(f, "these are more procs than the core has"),
        }
    }
}

/// Why the files could not be compiled, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    place: Place,
    problem: Problem,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Place { file, line } = &self.place;
        write!(f, "{file}:{line}: {}", self.problem)
    }
}

impl std::error::Error for Error {}
