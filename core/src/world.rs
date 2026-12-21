// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::{Error, Layer};

/// Number of cells in the world.
const CELLS: u32 = 16_777_216;
/// Longest file name in bytes that `f` tries to open.
const MAX_NAME: usize = 255;

/// The cells and the border below which only base may write.
///
/// Each cell takes a whole byte that is 0 or 1: that costs 16 MiB, but a NAND
/// needs no shifting.
pub(crate) struct World {
    cells: Box<[u8; CELLS as usize]>,
    border: u32,
}

impl World {
    pub(crate) fn new() -> Self {
        Self {
            // Through a `Vec`, because an array would first be built on the
            // stack, and it does not fit there.
            cells: vec![0; CELLS as usize]
                .try_into()
                .expect("the length is the same constant"),
            border: 0,
        }
    }

    pub(crate) fn set_border(&mut self, border: u32) {
        self.border = border;
    }

    /// The `N` cells starting at `at`.
    #[inline]
    fn read<const N: usize>(&self, at: u32) -> Result<&[u8; N], Error> {
        self.cells
            .get(at as usize..)
            .and_then(|cells| cells.first_chunk())
            .ok_or_else(|| outside(at))
    }

    #[inline]
    pub(crate) fn bit(&self, at: u32) -> Result<u8, Error> {
        let bit = self.cells.get(at as usize).copied();
        bit.ok_or_else(|| outside(at))
    }

    #[inline]
    pub(crate) fn byte(&self, at: u32) -> Result<u8, Error> {
        self.read(at).copied().map(gather)
    }

    #[inline]
    pub(crate) fn number(&self, at: u32) -> Result<u32, Error> {
        let (bytes, _) = self.read::<32>(at)?.as_chunks::<8>();
        Ok(bytes
            .iter()
            .rev()
            .fold(0, |number, bits| number << 8 | u32::from(gather(*bits))))
    }

    /// The file name at `at` without its final 0 byte, or `None` if it is too
    /// long.
    pub(crate) fn name(&self, mut at: u32) -> Result<Option<Vec<u8>>, Error> {
        let mut name = Vec::new();
        while name.len() <= MAX_NAME {
            match self.byte(at)? {
                0 => return Ok(Some(name)),
                byte => name.push(byte),
            }
            // Can not overflow: the read above showed that `at` is in the world.
            at += 8;
        }
        Ok(None)
    }

    /// `N` cells to write to, for an instruction of layer `own`. Only its own
    /// layer counts here, because base keeps books while it works for others.
    #[inline]
    pub(crate) fn writable<const N: usize>(
        &mut self,
        own: Layer,
        at: u32,
    ) -> Result<&mut [u8; N], Error> {
        let cells = self
            .cells
            .get_mut(at as usize..)
            .and_then(|cells| cells.first_chunk_mut())
            .ok_or_else(|| outside(at))?;
        if at < self.border && own != Layer::BASE {
            return Err(Error::BelongsToBase(at));
        }
        Ok(cells)
    }

    #[inline]
    pub(crate) fn set_bit(&mut self, own: Layer, at: u32, bit: u8) -> Result<(), Error> {
        let [cell] = self.writable(own, at)?;
        *cell = bit;
        Ok(())
    }
}

/// Packs 8 cells into a byte, lowest bit first.
///
/// Every pointer access does this four times, so it is one multiplication
/// instead of a loop: the factor moves cell i, which sits at bit 8 * i, to bit
/// 56 + i, and no two of the other products meet, so nothing carries.
#[inline]
fn gather(bits: [u8; 8]) -> u8 {
    let product = u64::from_le_bytes(bits).wrapping_mul(0x0102_0408_1020_4080);
    let [.., top] = product.to_le_bytes();
    top
}

/// The error for an access that starts at `at` and leaves the world. If the
/// start still exists, the first missing cell is the one right after the end.
#[cold]
fn outside(at: u32) -> Error {
    Error::OutsideOfWorld(at.max(CELLS))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gathers_every_byte() {
        for byte in 0..=u8::MAX {
            let bits = std::array::from_fn(|index| byte >> index & 1);
            assert_eq!(gather(bits), byte);
        }
    }

    #[test]
    fn numbers_have_the_lowest_bit_first() {
        let mut world = World::new();
        for at in [100, 109, 131] {
            world.set_bit(Layer::BASE, at, 1).unwrap();
        }
        assert_eq!(world.number(100), Ok(1 | 1 << 9 | 1 << 31));
    }

    #[test]
    fn names_the_first_missing_cell() {
        let world = World::new();
        assert_eq!(world.number(16_777_184), Ok(0));
        for (at, missing) in [
            (16_777_185, 16_777_216),
            (16_777_216, 16_777_216),
            (16_777_217, 16_777_217),
            (u32::MAX, u32::MAX),
        ] {
            assert_eq!(world.number(at), Err(Error::OutsideOfWorld(missing)));
        }
    }

    #[test]
    fn border_stops_everyone_but_base() {
        let mut world = World::new();
        world.set_border(100);
        assert_eq!(
            world.set_bit(Layer::MAIN, 99, 1),
            Err(Error::BelongsToBase(99))
        );
        assert_eq!(world.set_bit(Layer::MAIN, 100, 1), Ok(()));
        assert_eq!(world.set_bit(Layer::BASE, 99, 1), Ok(()));
        assert_eq!(world.bit(99), Ok(1));
    }
}
