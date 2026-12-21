// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::HashMap;
use std::mem;
use std::rc::Rc;

use crate::code::{Code, Numbers, ONE, ZERO};
use crate::error::{Error, Place, Problem};
use crate::parser::{Action, Block, Expression, KEYWORDS, Operator, Statement};

/// Blocks inside each other, also through macros. Deeper ones could overflow the
/// stack, and a macro that uses itself would never end.
const MAX_DEPTH: usize = 100;
/// Cells of an instruction that `a` appends: a letter and three operands.
const INSTRUCTION: u32 = 8 + 3 * 32;

/// The instructions of the core that can be used by name, and how many cells
/// they take. Labels, jumps and calls are written with `if`, `loop` and `call`.
const INSTRUCTIONS: [(&str, char, usize); 11] = [
    ("nand", 'n', 3),
    ("load", 'r', 2),
    ("store", 'w', 2),
    ("input", 'i', 1),
    ("output", 'o', 1),
    ("quit", 'q', 1),
    ("open", 'f', 3),
    ("close", 'z', 0),
    ("append", 'a', 1),
    ("define", 'd', 1),
    ("run", 'c', 1),
];

pub(crate) fn compile(program: &[Statement]) -> Result<String, Error> {
    let mut compiler = Compiler::new();
    for statement in program {
        compiler.statement(statement)?;
    }
    compiler.finish(program.last().map(|statement| &statement.place))
}

#[derive(Clone)]
enum Value {
    /// A number, which may also be the address of a cell.
    Number(u32),
    Macro(Rc<[String]>, Block),
}

struct Proc {
    number: u32,
    label: u32,
    is_defined: bool,
    /// Where it was mentioned first.
    place: Place,
}

type Scope = HashMap<String, Value>;

struct Compiler {
    numbers: Numbers,
    /// Gives cells the value they start with.
    start: Code,
    /// Runs from the top to the bottom.
    main: Code,
    /// The bodies of all procs.
    procs: Code,
    in_proc: bool,
    globals: Scope,
    /// One for each open block, the innermost comes last.
    locals: Vec<Scope>,
    proc_names: HashMap<String, Proc>,
    /// Labels behind the open loops, the innermost comes last.
    loops: Vec<u32>,
    /// How many blocks are open, also outside of the current macro.
    depth: usize,
}

impl Compiler {
    fn new() -> Self {
        let numbers = [("zero", ZERO), ("one", ONE)];
        Self {
            numbers: Numbers::new(),
            start: Code::default(),
            main: Code::default(),
            procs: Code::default(),
            in_proc: false,
            globals: numbers
                .map(|(name, number)| (String::from(name), Value::Number(number)))
                .into(),
            locals: Vec::new(),
            proc_names: HashMap::new(),
            loops: Vec::new(),
            depth: 0,
        }
    }

    fn code(&mut self) -> &mut Code {
        if self.in_proc {
            &mut self.procs
        } else {
            &mut self.main
        }
    }

    /// Compiles a block with a scope of its own that starts with `scope`. `place`
    /// is the statement it belongs to.
    fn block(&mut self, block: &Block, scope: Scope, place: &Place) -> Result<(), Error> {
        if self.depth == MAX_DEPTH {
            return Err(Problem::TooDeep.at(place));
        }
        self.depth += 1;
        self.locals.push(scope);
        for statement in block.iter() {
            self.statement(statement)?;
        }
        self.locals.pop();
        self.depth -= 1;
        Ok(())
    }

    fn statement(&mut self, statement: &Statement) -> Result<(), Error> {
        let place = &statement.place;
        let at = |problem: Problem| problem.at(place);
        match &statement.action {
            Action::Const(name, value) => {
                let value = self.number(value).map_err(at)?;
                self.define(name, Value::Number(value)).map_err(at)
            }
            Action::ConstProc(name, proc) => {
                let number = self.proc(proc, place).map_err(at)?.number;
                self.define(name, Value::Number(number)).map_err(at)
            }
            Action::Cells(name, count, value) => {
                self.cells(name, count.as_ref(), value.as_ref()).map_err(at)
            }
            Action::Text(name, bytes) => self.text(name, bytes).map_err(at),
            Action::Macro(name, parameters, body) => {
                self.only_at_the_top("macro").map_err(at)?;
                if is_taken(name) {
                    return Err(at(Problem::AlreadyDefined(name.clone())));
                }
                if let Some(name) = twice(parameters) {
                    return Err(at(Problem::AlreadyDefined(name.clone())));
                }
                let value = Value::Macro(Rc::clone(parameters), Rc::clone(body));
                self.define(name, value).map_err(at)
            }
            Action::Proc(name, body) => self.define_proc(name, body, place),
            Action::Repeat(name, count, body) => {
                for index in 0..self.number(count).map_err(at)? {
                    let scope = Scope::from([(name.clone(), Value::Number(index))]);
                    self.block(body, scope, place)?;
                }
                Ok(())
            }
            Action::If(condition, then, otherwise) => {
                self.branch(condition, then, otherwise.as_ref(), place)
            }
            Action::Loop(body) => {
                let start = self.numbers.label().map_err(at)?;
                let end = self.numbers.label().map_err(at)?;
                self.code().push('l', &[start]).map_err(at)?;
                self.loops.push(end);
                self.block(body, Scope::new(), place)?;
                self.loops.pop();
                self.code().push('j', &[ONE, start]).map_err(at)?;
                self.code().push('l', &[end]).map_err(at)
            }
            Action::Leave(condition) => {
                let condition = self.number(condition).map_err(at)?;
                let end = *self.loops.last().ok_or(at(Problem::LeaveOutsideLoop))?;
                self.code().push('j', &[condition, end]).map_err(at)
            }
            Action::Call(name) => {
                let number = self.proc(name, place).map_err(at)?.number;
                self.code().push('c', &[number]).map_err(at)
            }
            Action::Use(name, arguments) => self.expand(name, arguments, place),
        }
    }

    fn only_at_the_top(&self, what: &'static str) -> Result<(), Problem> {
        if self.locals.is_empty() {
            return Ok(());
        }
        Err(Problem::NotAtTheTop(what))
    }

    fn define(&mut self, name: &str, value: Value) -> Result<(), Problem> {
        let scope = self.locals.last_mut().unwrap_or(&mut self.globals);
        match scope.insert(String::from(name), value) {
            None => Ok(()),
            Some(_) => Err(Problem::AlreadyDefined(String::from(name))),
        }
    }

    fn find(&self, name: &str) -> Result<&Value, Problem> {
        let mut scopes = self.locals.iter().rev().chain([&self.globals]);
        scopes
            .find_map(|scope| scope.get(name))
            .ok_or_else(|| Problem::NotDefined(String::from(name)))
    }

    fn number(&self, expression: &Expression) -> Result<u32, Problem> {
        Ok(match expression {
            Expression::Number(number) => *number,
            Expression::Name(name) => match self.find(name)? {
                Value::Number(number) => *number,
                Value::Macro(..) => return Err(Problem::NotANumber(name.clone())),
            },
            Expression::Binary(left, operator, right) => {
                let (left, right) = (self.number(left)?, self.number(right)?);
                let result = match operator {
                    Operator::Add => left.checked_add(right),
                    Operator::Subtract => left.checked_sub(right),
                    Operator::Multiply => left.checked_mul(right),
                    Operator::Divide => left.checked_div(right),
                    Operator::Remainder => left.checked_rem(right),
                    Operator::ShiftRight => Some(left.checked_shr(right).unwrap_or(0)),
                    Operator::And => Some(left & right),
                };
                result.ok_or(Problem::BadArithmetic)?
            }
        })
    }

    fn cells(
        &mut self,
        name: &str,
        count: Option<&Expression>,
        value: Option<&Expression>,
    ) -> Result<(), Problem> {
        let count = count.map_or(Ok(1), |count| self.number(count))?;
        let value = value.map_or(Ok(0), |value| self.number(value))?;
        if value.checked_shr(count).unwrap_or(0) != 0 {
            return Err(Problem::ValueTooBig);
        }
        let start = self.numbers.cells(count)?;
        self.start.change(start, 0, value)?;
        self.define(name, Value::Number(start))
    }

    fn text(&mut self, name: &str, bytes: &[u8]) -> Result<(), Problem> {
        // One more for the 0 at the end.
        let count = u32::try_from(bytes.len() + 1).ok();
        let count = count.and_then(|count| count.checked_mul(8));
        let start = self.numbers.cells(count.ok_or(Problem::WorldFull)?)?;
        for (cell, byte) in (start..).step_by(8).zip(bytes) {
            self.start.change(cell, 0, u32::from(*byte))?;
        }
        self.define(name, Value::Number(start))
    }

    fn proc(&mut self, name: &str, place: &Place) -> Result<&mut Proc, Problem> {
        if !self.proc_names.contains_key(name) {
            let proc = Proc {
                number: self.numbers.proc()?,
                label: self.numbers.label()?,
                is_defined: false,
                place: place.clone(),
            };
            self.proc_names.insert(String::from(name), proc);
        }
        self.proc_names
            .get_mut(name)
            .ok_or_else(|| Problem::NotDefined(String::from(name)))
    }

    fn define_proc(&mut self, name: &str, body: &Block, place: &Place) -> Result<(), Error> {
        let at = |problem: Problem| problem.at(place);
        self.only_at_the_top("proc").map_err(at)?;
        let proc = self.proc(name, place).map_err(at)?;
        if mem::replace(&mut proc.is_defined, true) {
            return Err(at(Problem::AlreadyDefined(String::from(name))));
        }
        let label = proc.label;
        self.procs.push('l', &[label]).map_err(at)?;
        self.in_proc = true;
        self.block(body, Scope::new(), place)?;
        self.in_proc = false;
        self.procs.push('e', &[]).map_err(at)
    }

    fn branch(
        &mut self,
        condition: &Expression,
        then: &Block,
        otherwise: Option<&Block>,
        place: &Place,
    ) -> Result<(), Error> {
        let at = |problem: Problem| problem.at(place);
        let condition = self.number(condition).map_err(at)?;
        let is_not = self.numbers.cells(1).map_err(at)?;
        let end_of_then = self.numbers.label().map_err(at)?;
        self.code()
            .push('n', &[is_not, condition, condition])
            .map_err(at)?;
        self.code().push('j', &[is_not, end_of_then]).map_err(at)?;
        self.block(then, Scope::new(), place)?;
        let Some(otherwise) = otherwise else {
            return self.code().push('l', &[end_of_then]).map_err(at);
        };
        let end = self.numbers.label().map_err(at)?;
        self.code().push('j', &[ONE, end]).map_err(at)?;
        self.code().push('l', &[end_of_then]).map_err(at)?;
        self.block(otherwise, Scope::new(), place)?;
        self.code().push('l', &[end]).map_err(at)
    }

    /// An instruction of the core or a macro.
    fn expand(&mut self, name: &str, arguments: &[Expression], place: &Place) -> Result<(), Error> {
        let at = |problem: Problem| problem.at(place);
        let numbers: Result<Vec<u32>, Problem> = arguments
            .iter()
            .map(|argument| self.number(argument))
            .collect();
        let numbers = numbers.map_err(at)?;
        let check_count = |wanted: usize| {
            if wanted == numbers.len() {
                return Ok(());
            }
            Err(at(Problem::ArgumentCount {
                name: String::from(name),
                wanted,
                found: numbers.len(),
            }))
        };
        if let Some((_, operator, count)) = INSTRUCTIONS.iter().find(|(known, ..)| *known == name) {
            check_count(*count)?;
            return self.code().push(*operator, &numbers).map_err(at);
        }
        let Value::Macro(parameters, body) = self.find(name).map_err(at)?.clone() else {
            return Err(at(Problem::NotAMacro(String::from(name))));
        };
        check_count(parameters.len())?;
        // A macro sees its parameters and what is global, but nothing of the
        // place that uses it.
        let locals = mem::take(&mut self.locals);
        let loops = mem::take(&mut self.loops);
        let values = numbers.into_iter().map(Value::Number);
        let scope = parameters.iter().cloned().zip(values).collect();
        self.block(&body, scope, place)?;
        self.locals = locals;
        self.loops = loops;
        Ok(())
    }

    /// Puts the parts together. `last` is the place for problems that belong to
    /// no line.
    fn finish(mut self, last: Option<&Place>) -> Result<String, Error> {
        let mut procs: Vec<(String, Proc)> = mem::take(&mut self.proc_names).into_iter().collect();
        procs.sort_by_key(|(_, proc)| proc.number);
        if let Some((name, proc)) = procs.iter().find(|(_, proc)| !proc.is_defined) {
            return Err(Problem::NotDefined(name.clone()).at(&proc.place));
        }
        let mut code = Code::default();
        let mut join = || {
            code.push('n', &[ONE, ZERO, ZERO])?;
            code.extend(&self.start)?;
            Self::register(&mut code, &mut self.numbers, &procs)?;
            code.extend(&self.main)?;
            // Without a caller this ends the program.
            code.push('e', &[])?;
            code.extend(&self.procs)
        };
        match (join(), last) {
            (Err(problem), Some(last)) => Err(problem.at(last)),
            _ => Ok(code.into_text()),
        }
    }

    /// Makes the procs known to the core. `d` only takes code that is appended
    /// while the seed runs, so each of them gets a single jump to its label.
    fn register(
        code: &mut Code,
        numbers: &mut Numbers,
        procs: &[(String, Proc)],
    ) -> Result<(), Problem> {
        if procs.is_empty() {
            return Ok(());
        }
        let pointer = numbers.cells(32)?;
        let instruction = numbers.cells(INSTRUCTION)?;
        code.change(pointer, 0, instruction)?;
        code.change(instruction, 0, u32::from(b'j'))?;
        code.change(instruction + 8, 0, ONE)?;
        let mut before = 0;
        for (_, proc) in procs {
            code.change(instruction + 40, before, proc.label)?;
            before = proc.label;
            code.push('d', &[proc.number])?;
            code.push('a', &[pointer])?;
        }
        Ok(())
    }
}

/// Whether a macro with this name could never be used.
fn is_taken(name: &str) -> bool {
    KEYWORDS.contains(&name) || INSTRUCTIONS.iter().any(|(taken, ..)| *taken == name)
}

/// The first name that stands there a second time.
fn twice(names: &[String]) -> Option<&String> {
    let is_second = |&(index, name): &(usize, &String)| names[..index].contains(name);
    names
        .iter()
        .enumerate()
        .find(is_second)
        .map(|(_, name)| name)
}
