// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::instruction::{Instruction, Op};
use crate::{Error, Layer};

/// Reads seed text one instruction at a time, so the first problem in the
/// file is also the one that gets reported.
pub(crate) struct Seed<'text> {
    rest: &'text [u8],
    count: usize,
}

impl<'text> Seed<'text> {
    pub(crate) fn new(text: &'text [u8]) -> Self {
        Self {
            rest: text,
            count: 0,
        }
    }

    fn next_byte(&mut self) -> Option<u8> {
        self.rest.split_off_first().copied()
    }

    fn skip(&mut self, byte: u8) -> bool {
        let Some(rest) = self.rest.strip_prefix(&[byte]) else {
            return false;
        };
        self.rest = rest;
        true
    }

    /// The part after the operator byte, or `None` if the text is broken.
    fn instruction(&mut self, operator: u8) -> Option<Instruction> {
        let op = Op::from(operator);
        let mut operands = [0; 3];
        let mut count = 0;
        while !self.skip(b';') {
            if count > 0 && !self.skip(b',') {
                return None;
            }
            *operands.get_mut(count)? = self.number()?;
            count += 1;
        }
        let expected = op.operand_count().unwrap_or(count);
        (count == expected).then_some(Instruction {
            op,
            layer: Layer::BASE,
            operands,
        })
    }

    fn number(&mut self) -> Option<u32> {
        let digits = self.rest.iter().take_while(|byte| byte.is_ascii_digit());
        let (digits, rest) = self.rest.split_at(digits.count());
        self.rest = rest;
        // This also refuses an empty text and a number that is too big.
        str::from_utf8(digits).ok()?.parse().ok()
    }
}

impl Iterator for Seed<'_> {
    type Item = Result<Instruction, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        while self.skip(b'\n') {}
        let operator = self.next_byte()?;
        let Some(instruction) = self.instruction(operator) else {
            // The rest has no known start, so there is nothing more to read.
            self.rest = &[];
            return Some(Err(Error::BrokenSeed(self.count)));
        };
        self.count += 1;
        Some(Ok(instruction))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &[u8]) -> Result<Vec<(Op, [u32; 3])>, Error> {
        Seed::new(text)
            .map(|item| item.map(|i| (i.op, i.operands)))
            .collect()
    }

    #[test]
    fn reads_instructions_and_skips_newlines() {
        assert_eq!(
            read(b"\nn1000,0,4294967295;\n\nj007,2;e;\n"),
            Ok(vec![
                (Op::Nand, [1000, 0, u32::MAX]),
                (Op::Jump, [7, 2, 0]),
                (Op::Return, [0, 0, 0]),
            ])
        );
        assert_eq!(read(b""), Ok(vec![]));
    }

    #[test]
    fn unknown_operators_take_up_to_three_operands() {
        assert_eq!(
            read(b"?;?1;?1,2;?1,2,3;;;"),
            Ok(vec![
                (Op::Unknown(b'?'), [0, 0, 0]),
                (Op::Unknown(b'?'), [1, 0, 0]),
                (Op::Unknown(b'?'), [1, 2, 0]),
                (Op::Unknown(b'?'), [1, 2, 3]),
                (Op::Unknown(b';'), [0, 0, 0]),
            ])
        );
        assert_eq!(read(b"?1,2,3,4;"), Err(Error::BrokenSeed(0)));
    }

    #[test]
    fn broken_text_reports_the_instructions_before_it() {
        let broken: [&[u8]; 15] = [
            b"n1,2;",
            b"n1,2,3,4;",
            b"e1;",
            b"i;",
            b"i4294967296;",
            b"i1",
            b"i",
            b"i1,;",
            b"i,1;",
            b"j1,,2;",
            b"j1 ,2;",
            b"i+1;",
            b"i-1;",
            b" i1;",
            b"\r\n",
        ];
        for text in broken {
            let text = [b"e;\nz;", text].concat();
            assert_eq!(read(&text), Err(Error::BrokenSeed(2)), "{text:?}");
        }
    }
}
