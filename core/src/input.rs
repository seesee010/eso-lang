// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{BufReader, Read};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::{BASE, Error, Layer, MAIN, MAX_FILES};

/// Opens a file for reading, or gives `None` if that is not possible.
///
/// Linux opens directories without complaint and only fails when they are
/// read, so they are sorted out here.
#[must_use]
pub fn open_file(path: &Path) -> Option<File> {
    let file = File::open(path).ok()?;
    let is_directory = file.metadata().ok()?.is_dir();
    (!is_directory).then_some(file)
}

struct OpenFile {
    reader: BufReader<File>,
    /// `None` for data files.
    layer: Option<Layer>,
    /// Remembered, so that a terminal is not asked again after its end.
    ended: bool,
}

/// The stack of open files.
pub struct Files {
    stack: Vec<OpenFile>,
    /// The last layer that was given to a code file.
    last_layer: Layer,
}

impl Files {
    pub fn new(program: File) -> Self {
        let mut files = Self {
            stack: Vec::with_capacity(MAX_FILES),
            last_layer: MAIN,
        };
        files.push(program, Some(MAIN));
        files
    }

    fn push(&mut self, file: File, layer: Option<Layer>) {
        self.stack.push(OpenFile {
            reader: BufReader::new(file),
            layer,
            ended: false,
        });
    }

    /// Puts a file on top and tells if that worked. Code files opened while
    /// booting belong to base, later ones get a layer of their own.
    pub fn open(&mut self, name: &[u8], is_code: bool, booting: bool) -> Result<bool, Error> {
        let Some(file) = open_file(Path::new(OsStr::from_bytes(name))) else {
            return Ok(false);
        };
        if self.stack.len() >= MAX_FILES {
            return Err(Error::TooManyFiles);
        }
        let layer = match (is_code, booting) {
            (false, _) => None,
            (true, true) => Some(BASE),
            (true, false) => {
                self.last_layer = self.last_layer.checked_add(1).ok_or(Error::TooManyLayers)?;
                Some(self.last_layer)
            }
        };
        self.push(file, layer);
        Ok(true)
    }

    pub fn close(&mut self) -> Result<(), Error> {
        self.stack.pop().map(drop).ok_or(Error::NoFileToClose)
    }

    /// The next byte of the top file, or `None` if it has ended or no file is
    /// open.
    pub fn next_byte(&mut self) -> Result<Option<u8>, Error> {
        let Some(top) = self.stack.last_mut().filter(|file| !file.ended) else {
            return Ok(None);
        };
        // `bytes` also retries reads that were interrupted by a signal.
        let byte = top.reader.by_ref().bytes().next().transpose();
        let byte = byte.map_err(|_| Error::CannotRead(top.layer.unwrap_or(BASE)))?;
        top.ended = byte.is_none();
        Ok(byte)
    }

    /// The layer of the topmost code file. Data files above it do not count.
    pub fn code_layer(&self) -> Option<Layer> {
        self.stack.iter().rev().find_map(|file| file.layer)
    }
}
