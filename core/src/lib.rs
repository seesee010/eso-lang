// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The eso core: a bit machine with 16 instructions, layers and locks.
//!
//! `README.md` next to this crate is the contract. The machine reads a seed
//! (`seed`), keeps its cells in `world`, its open files in `files`, and runs
//! in `machine`. Everything that can go wrong is one variant of [`Error`].

mod error;
mod files;
mod instruction;
mod machine;
mod seed;
mod world;

pub use error::Error;
pub use files::open_file;
pub use machine::Machine;

/// Number of cells in the world.
pub const CELLS: u32 = 16_777_216;
/// Most instructions, counting the seed and everything appended.
pub const MAX_CODE: usize = 1_048_576;
/// Labels are numbered below this.
pub const MAX_LABELS: usize = 65_536;
/// Definitions are numbered below this.
pub const MAX_DEFINITIONS: usize = 65_536;
/// Most nested calls.
pub const MAX_CALLS: usize = 4096;
/// Most files open at once, the main program included.
pub const MAX_FILES: usize = 64;
/// Longest file name in bytes that `f` tries to open.
pub const MAX_NAME: usize = 255;

/// How many rights code has. 0 is base, 1 the main program, 2 and up are
/// libraries. Higher means fewer rights.
pub type Layer = u8;
/// The layer of base.
pub const BASE: Layer = 0;
/// The layer of the main program.
pub const MAIN: Layer = 1;
