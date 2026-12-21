// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fs::File;
use std::io::Write;

use crate::files::{FileLayer, Files};
use crate::instruction::{Instruction, Op};
use crate::seed::Seed;
use crate::world::World;
use crate::{Error, Layer};

/// Most instructions, counting the seed and everything appended.
pub(crate) const MAX_CODE: usize = 1_048_576;
/// Labels are numbered below this.
const MAX_LABELS: usize = 65_536;
/// Definitions are numbered below this.
const MAX_DEFINITIONS: usize = 65_536;
/// Most nested calls.
pub(crate) const MAX_CALLS: usize = 4096;

#[derive(Clone, Copy)]
struct Definition {
    start: usize,
    owner: Layer,
    locked: bool,
}

struct Call {
    return_to: usize,
    /// The highest layer of all `c` instructions on the stack up to here.
    /// Kept in every call so that nobody has to walk the stack for it.
    highest_layer: Layer,
    /// How many files were open at the last call by code that is not base, or
    /// 0. Nobody up to here may close those.
    kept_files: usize,
}

/// The whole machine. Output goes to `W`, which should be buffered.
pub struct Machine<W> {
    world: World,
    code: Vec<Instruction>,
    /// Index of the `l` instruction for each label.
    labels: Vec<Option<usize>>,
    definitions: Vec<Option<Definition>>,
    /// The highest layer of whatever would run on into the next appended
    /// instruction: the code before it or a definition that starts there.
    runs_on: Layer,
    calls: Vec<Call>,
    files: Files,
    /// True until the first `g`.
    booting: bool,
    output: W,
}

impl<W: Write> Machine<W> {
    /// Loads the seed text. `program` becomes the bottom of the file stack.
    ///
    /// # Errors
    ///
    /// If the seed is broken, too long, or its labels clash.
    pub fn try_new(seed: &[u8], program: File, output: W) -> Result<Self, Error> {
        let mut machine = Self {
            world: World::new(),
            code: Vec::new(),
            labels: vec![None; MAX_LABELS],
            definitions: vec![None; MAX_DEFINITIONS],
            runs_on: Layer::BASE,
            calls: Vec::new(),
            files: Files::new(program),
            booting: true,
            output,
        };
        for instruction in Seed::new(seed) {
            machine.append(instruction?)?;
        }
        Ok(machine)
    }

    /// Runs to the end and gives the exit code. The output is flushed in any
    /// case.
    ///
    /// # Errors
    ///
    /// The first thing that went wrong.
    pub fn run(mut self) -> Result<u8, Error> {
        let result = self.execute();
        let flushed = self.output.flush().map_err(|_| Error::CannotWrite);
        // If both failed, the earlier error is the one worth telling.
        result.and_then(|code| flushed.map(|()| code))
    }

    #[inline(never)]
    fn execute(&mut self) -> Result<u8, Error> {
        let mut position = 0;
        while let Some(&instruction) = self.code.get(position) {
            let Instruction {
                op,
                layer: own,
                operands: [a, b, c],
            } = instruction;
            position += 1;
            match op {
                Op::Nand => {
                    let bit = 1 ^ (self.world.bit(b)? & self.world.bit(c)?);
                    self.world.set_bit(own, a, bit)?;
                }
                Op::Jump => {
                    if self.world.bit(a)? == 1 {
                        position = self.jump_target(own, b)?;
                    }
                }
                Op::Label => {}
                Op::ReadPointer => {
                    let bit = self.world.bit(self.world.number(b)?)?;
                    self.world.set_bit(own, a, bit)?;
                }
                Op::WritePointer => {
                    let at = self.world.number(a)?;
                    let bit = self.world.bit(b)?;
                    self.world.set_bit(own, at, bit)?;
                }
                Op::Input => self.input(own, a)?,
                Op::Output => {
                    let byte = self.world.byte(a)?;
                    self.output
                        .write_all(&[byte])
                        .map_err(|_| Error::CannotWrite)?;
                }
                Op::Open => self.open(own, a, b, c)?,
                Op::Close => self.close(own)?,
                Op::Quit => return self.world.byte(a),
                Op::Append => self.append_from_cells(own, a)?,
                Op::Define => self.define(own, a)?,
                Op::Call => {
                    let definition = entry(&self.definitions, a).ok_or(Error::NotDefined(a))?;
                    self.push_call(own, position)?;
                    position = definition.start;
                }
                Op::Return => match self.calls.pop() {
                    Some(call) => position = call.return_to,
                    None => return Ok(0),
                },
                Op::Lock => self.lock(own, a)?,
                Op::Border => self.move_border(own, a)?,
                Op::Unknown(byte) => return Err(Error::UnknownOperator(byte)),
            }
        }
        Ok(0)
    }

    /// The layer that `a`, `d`, `x` and `f` act with: the highest of the running
    /// instruction's own, the top file's and those of all callers.
    /// Base works on behalf of whoever wrote the code it reads or was called
    /// by, so it must not lend them its own rights. The same goes for main.
    ///
    /// While booting this is always base, although the main program is already
    /// open with layer 1: base defines itself before it reads that file.
    fn acting_layer(&self, own: Layer) -> Layer {
        if self.booting {
            return Layer::BASE;
        }
        let file = self.files.top_layer().unwrap_or(Layer::BASE);
        own.max(file).max(self.highest_caller())
    }

    fn highest_caller(&self) -> Layer {
        self.calls
            .last()
            .map_or(Layer::BASE, |call| call.highest_layer)
    }

    fn kept_files(&self) -> usize {
        self.calls.last().map_or(0, |call| call.kept_files)
    }

    /// Closing a code file ends its layer, and whoever is below it counts
    /// again. So even through base, others only close what was opened for them.
    #[inline(never)]
    fn close(&mut self, own: Layer) -> Result<(), Error> {
        let kept = self.kept_files();
        if own != Layer::BASE || (kept > 0 && self.files.count() <= kept) {
            return Err(Error::CloseNotAllowed(own.max(self.highest_caller())));
        }
        self.files.close()
    }

    #[inline(never)]
    fn move_border(&mut self, own: Layer, border: u32) -> Result<(), Error> {
        let layer = own.max(self.highest_caller());
        if layer != Layer::BASE {
            return Err(Error::BorderNotAllowed(layer));
        }
        self.world.set_border(border);
        self.booting = false;
        Ok(())
    }

    /// Where label `k` is, if code with the layer `own` may go there. A jump
    /// leaves no caller behind, so jumping into code with more rights would
    /// lend them to the jumper unseen.
    #[inline]
    fn jump_target(&self, own: Layer, k: u32) -> Result<usize, Error> {
        let target = entry(&self.labels, k).ok_or(Error::NoSuchLabel(k))?;
        let layer = self.code[target].layer;
        if layer < own {
            return Err(Error::JumpNotAllowed {
                from: own,
                to: layer,
                label: k,
            });
        }
        Ok(target)
    }

    fn push_call(&mut self, own: Layer, return_to: usize) -> Result<(), Error> {
        if self.calls.len() >= MAX_CALLS {
            return Err(Error::TooDeep);
        }
        let highest_layer = own.max(self.highest_caller());
        let kept_files = if own == Layer::BASE {
            self.kept_files()
        } else {
            self.files.count()
        };
        self.calls.push(Call {
            return_to,
            highest_layer,
            kept_files,
        });
        Ok(())
    }

    #[inline(never)]
    fn input(&mut self, own: Layer, at: u32) -> Result<(), Error> {
        let cells = self.world.writable::<9>(own, at)?;
        let byte = self.files.next_byte()?;
        let [bits @ .., ended] = cells;
        for (index, bit) in bits.iter_mut().enumerate() {
            *bit = byte.unwrap_or(0) >> index & 1;
        }
        *ended = u8::from(byte.is_none());
        Ok(())
    }

    /// Code files get a layer of their own, except while booting, when all of
    /// them belong to base. Data gets the layer that opens it, or a library
    /// could have its data read with the rights of whoever comes next on the
    /// stack.
    #[inline(never)]
    fn open(&mut self, own: Layer, name: u32, result: u32, kind: u32) -> Result<(), Error> {
        let name = self.world.name(name)?;
        let is_code = self.world.bit(kind)? == 1;
        let layer = if is_code && !self.booting {
            FileLayer::New
        } else {
            FileLayer::Given(self.acting_layer(own))
        };
        let [result] = self.world.writable(own, result)?;
        let opened = match name {
            Some(name) => self.files.open(&name, layer)?,
            None => false,
        };
        *result = u8::from(opened);
        Ok(())
    }

    #[inline(never)]
    fn append_from_cells(&mut self, own: Layer, pointer: u32) -> Result<(), Error> {
        // The additions can not overflow: each read before them showed that
        // `at` is in the world.
        let at = self.world.number(pointer)?;
        let op = Op::from(self.world.byte(at)?);
        let operands = [
            self.world.number(at + 8)?,
            self.world.number(at + 40)?,
            self.world.number(at + 72)?,
        ];
        self.append(Instruction {
            op,
            layer: self.acting_layer(own),
            operands,
        })
    }

    /// The only way into `code`, for the seed and for `a`, so labels are
    /// always known before anything can jump to them.
    ///
    /// Running on into code with more rights would lend them unseen, like a
    /// jump. It is refused here, where it costs nothing at run time.
    fn append(&mut self, instruction: Instruction) -> Result<(), Error> {
        if self.code.len() >= MAX_CODE {
            return Err(Error::TooMuchCode);
        }
        if instruction.layer < self.runs_on {
            return Err(Error::RunsOn {
                from: self.runs_on,
                to: instruction.layer,
            });
        }
        if instruction.op == Op::Label {
            let [k, ..] = instruction.operands;
            let label = self
                .labels
                .get_mut(k as usize)
                .ok_or(Error::TooManyLabels(k))?;
            if label.is_some() {
                return Err(Error::LabelExists(k));
            }
            *label = Some(self.code.len());
        }
        self.runs_on = match instruction.op {
            Op::Return | Op::Quit => Layer::BASE,
            _ => instruction.layer,
        };
        self.code.push(instruction);
        Ok(())
    }

    #[inline(never)]
    fn define(&mut self, own: Layer, k: u32) -> Result<(), Error> {
        let acting = self.acting_layer(own);
        let slot = self
            .definitions
            .get_mut(k as usize)
            .ok_or(Error::TooManyDefinitions(k))?;
        let owner = match slot {
            Some(old) if old.locked => return Err(Error::CannotChange(k)),
            Some(old) => old.owner,
            None => acting,
        };
        *slot = Some(Definition {
            start: self.code.len(),
            owner,
            locked: false,
        });
        self.runs_on = self.runs_on.max(acting);
        Ok(())
    }

    #[inline(never)]
    fn lock(&mut self, own: Layer, k: u32) -> Result<(), Error> {
        let acting = self.acting_layer(own);
        let definition = self
            .definitions
            .get_mut(k as usize)
            .and_then(Option::as_mut)
            .ok_or(Error::NothingToLock(k))?;
        if acting > Layer::MAIN && acting != definition.owner {
            return Err(Error::NotYoursToLock(k));
        }
        definition.locked = true;
        Ok(())
    }
}

/// Entry `k` of a table. Numbers past its end count as unused.
#[inline]
fn entry<T: Copy>(table: &[Option<T>], k: u32) -> Option<T> {
    table.get(k as usize).copied().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(seed: &[u8]) -> Machine<Vec<u8>> {
        let program = File::open("/dev/null").expect("/dev/null opens");
        Machine::try_new(seed, program, Vec::new()).expect("the seed is fine")
    }

    #[test]
    fn booting_acts_as_base_even_with_main_open() {
        let machine = machine(b"");
        assert_eq!(machine.files.top_layer(), Some(Layer::MAIN));
        assert_eq!(machine.acting_layer(Layer::BASE), Layer::BASE);
    }

    #[test]
    fn after_boot_the_highest_layer_counts() {
        let mut machine = machine(b"");
        machine
            .files
            .open(b"/dev/null", FileLayer::Given(Layer::BASE))
            .unwrap();
        machine.booting = false;
        // The file from the boot phase stays base and hides main below it.
        assert_eq!(machine.acting_layer(Layer::BASE), Layer::BASE);
        machine.files.close().unwrap();
        assert_eq!(machine.acting_layer(Layer::BASE), Layer::MAIN);

        machine.files.open(b"/dev/null", FileLayer::New).unwrap();
        machine
            .files
            .open(b"/dev/null", FileLayer::Given(Layer(2)))
            .unwrap();
        assert_eq!(machine.acting_layer(Layer::BASE), Layer(2));
        assert_eq!(machine.acting_layer(Layer(7)), Layer(7));

        // Base in between does not hide the library that called it.
        machine.push_call(Layer(5), 0).unwrap();
        machine.push_call(Layer::BASE, 0).unwrap();
        assert_eq!(machine.acting_layer(Layer::BASE), Layer(5));
        // Neither does a caller with more rights.
        machine.push_call(Layer(3), 0).unwrap();
        assert_eq!(machine.acting_layer(Layer::BASE), Layer(5));
    }

    #[test]
    fn nothing_open_and_nobody_calling_leaves_the_own_layer() {
        let mut machine = machine(b"");
        machine.booting = false;
        machine.files.close().unwrap();
        assert_eq!(machine.acting_layer(Layer::BASE), Layer::BASE);
        assert_eq!(machine.acting_layer(Layer(3)), Layer(3));
    }

    #[test]
    fn an_instruction_stays_small() {
        assert_eq!(size_of::<Instruction>(), 16);
    }
}
