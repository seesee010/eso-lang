// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt::Write;

use crate::error::Problem;

/// Limits of the core, see `core/README.md`.
const MAX_CODE: usize = 1_048_576;
const MAX_LABELS: u32 = 65_536;
const MAX_PROCS: u32 = 65_536;
const CELLS: u32 = 16_777_216;

/// Holds 0 forever, nothing writes it.
pub(crate) const ZERO: u32 = 0;
/// Holds 1 from the first instruction on.
pub(crate) const ONE: u32 = 1;

/// Seed text that is being written.
#[derive(Default)]
pub(crate) struct Code {
    text: String,
    count: usize,
}

impl Code {
    pub(crate) fn push(&mut self, operator: char, operands: &[u32]) -> Result<(), Problem> {
        self.count += 1;
        if self.count > MAX_CODE {
            return Err(Problem::TooMuchCode);
        }
        self.text.push(operator);
        for (index, operand) in operands.iter().enumerate() {
            let comma = if index == 0 { "" } else { "," };
            write!(self.text, "{comma}{operand}").expect("a String takes everything");
        }
        self.text.push_str(";\n");
        Ok(())
    }

    /// Turns the number `before` that starts at `cell` into `after`. Only the
    /// cells that differ need an instruction.
    pub(crate) fn change(&mut self, cell: u32, before: u32, after: u32) -> Result<(), Problem> {
        for bit in (0..32).filter(|bit| (before ^ after) >> bit & 1 == 1) {
            let input = if after >> bit & 1 == 1 { ZERO } else { ONE };
            self.push('n', &[cell + bit, input, input])?;
        }
        Ok(())
    }

    pub(crate) fn extend(&mut self, other: &Self) -> Result<(), Problem> {
        self.count += other.count;
        if self.count > MAX_CODE {
            return Err(Problem::TooMuchCode);
        }
        self.text.push_str(&other.text);
        Ok(())
    }

    pub(crate) fn into_text(self) -> String {
        self.text
    }
}

/// Hands out cells, labels and numbers for procs, each of them once.
pub(crate) struct Numbers {
    /// Cells that nobody has yet, as rows with their first cell and their end.
    free_cells: Vec<(u32, u32)>,
    // The next free one of each.
    label: u32,
    proc: u32,
}

impl Numbers {
    pub(crate) fn new() -> Self {
        Self {
            free_cells: vec![(ONE + 1, CELLS)],
            label: 0,
            proc: 0,
        }
    }

    /// Reserves cells in a row. They start at a multiple of their count, rounded
    /// up to a power of two, so the low bits of a pointer into them can be set
    /// without an addition. What is left out for that goes to later, smaller
    /// ones.
    pub(crate) fn cells(&mut self, count: u32) -> Result<u32, Problem> {
        if count == 0 {
            return Err(Problem::NoCells);
        }
        let step = count
            .checked_next_power_of_two()
            .ok_or(Problem::WorldFull)?;
        let fits = |(index, &(first, last)): (usize, &(u32, u32))| {
            let start = first.checked_next_multiple_of(step)?;
            let end = start.checked_add(count)?;
            (end <= last).then_some((index, start, end))
        };
        let mut rows = self.free_cells.iter().enumerate();
        let (index, start, end) = rows.find_map(fits).ok_or(Problem::WorldFull)?;
        let (first, last) = self.free_cells[index];
        let left = [(first, start), (end, last)].into_iter();
        let left = left.filter(|(first, last)| first < last);
        self.free_cells.splice(index..=index, left);
        Ok(start)
    }

    pub(crate) fn label(&mut self) -> Result<u32, Problem> {
        next(&mut self.label, MAX_LABELS).ok_or(Problem::TooManyLabels)
    }

    pub(crate) fn proc(&mut self) -> Result<u32, Problem> {
        next(&mut self.proc, MAX_PROCS).ok_or(Problem::TooManyProcs)
    }
}

fn next(counter: &mut u32, limit: u32) -> Option<u32> {
    let number = *counter;
    *counter += 1;
    (number < limit).then_some(number)
}
