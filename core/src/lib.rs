// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The eso core: a bit machine with 16 instructions, layers and locks.
//!
//! `README.md` next to this crate is the contract. The machine reads a seed
//! (`seed`), keeps its cells in `world`, its open files in `files`, and runs
//! in `machine`. Who may do what depends on the [`Layer`] of the code.
//! Everything that can go wrong is one variant of [`Error`].

mod error;
mod files;
mod instruction;
mod layer;
mod machine;
mod seed;
mod world;

pub use error::Error;
pub use files::open_file;
pub use layer::Layer;
pub use machine::Machine;
