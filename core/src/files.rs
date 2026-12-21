// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{BufReader, Read};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::{Error, Layer};

/// Most files open at once, the main program included.
pub const MAX_FILES: usize = 64;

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
    layer: Layer,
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
            last_layer: Layer::MAIN,
        };
        files.push(program, Layer::MAIN);
        files
    }

    fn push(&mut self, file: File, layer: Layer) {
        self.stack.push(OpenFile {
            reader: BufReader::new(file),
            layer,
            ended: false,
        });
    }

    /// Puts a file on top and tells if that worked. Code files opened while
    /// booting belong to base, later ones get a layer of their own. Data gets
    /// the layer that opens it, or a library could have its data read with the
    /// rights of whoever comes next on the stack.
    pub fn open(
        &mut self,
        name: &[u8],
        is_code: bool,
        booting: bool,
        acting: Layer,
    ) -> Result<bool, Error> {
        let Some(file) = open_file(Path::new(OsStr::from_bytes(name))) else {
            return Ok(false);
        };
        if self.stack.len() >= MAX_FILES {
            return Err(Error::TooManyFiles);
        }
        let layer = match (is_code, booting) {
            (false, _) => acting,
            (true, true) => Layer::BASE,
            (true, false) => {
                self.last_layer = self.last_layer.next().ok_or(Error::TooManyLayers)?;
                self.last_layer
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
        let byte = byte.map_err(|_| Error::CannotRead(top.layer))?;
        top.ended = byte.is_none();
        Ok(byte)
    }

    pub fn count(&self) -> usize {
        self.stack.len()
    }

    pub fn top_layer(&self) -> Option<Layer> {
        self.stack.last().map(|file| file.layer)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::{env, fs, process};

    use super::*;

    #[test]
    fn the_end_of_a_file_is_final() {
        let path = env::temp_dir().join(format!("eso-core-end-{}", process::id()));
        let mut writer = File::create(&path).unwrap();
        writer.write_all(b"a").unwrap();
        let mut files = Files::new(File::open(&path).unwrap());
        fs::remove_file(&path).unwrap();
        assert_eq!(files.next_byte(), Ok(Some(b'a')));
        assert_eq!(files.next_byte(), Ok(None));
        writer.write_all(b"b").unwrap();
        assert_eq!(files.next_byte(), Ok(None));
    }
}
