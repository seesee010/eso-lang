// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `seedc`, a helper that is not part of the language.
//!
//! The lowest part of base can not be written in eso yet, and nobody can check
//! thousands of bare NANDs. This turns names, macros, `if` and `loop` into the
//! seed text that the core reads. `README.md` describes the notation.
//!
//! `lexer` cuts the text into tokens, `parser` builds statements from them, and
//! `compiler` walks through those and writes `code`.

mod code;
mod compiler;
mod error;
mod lexer;
mod parser;

pub use error::Error;

/// One file with the name that messages use for it.
#[derive(Debug, Clone, Copy)]
pub struct Source<'text> {
    pub name: &'text str,
    pub text: &'text str,
}

/// Compiles files as if they were one, in the given order.
///
/// # Errors
///
/// The first thing that is wrong in the files.
pub fn compile(sources: &[Source]) -> Result<String, Error> {
    let mut program = Vec::new();
    for source in sources {
        program.extend(parser::parse(source)?);
    }
    compiler::compile(&program)
}
