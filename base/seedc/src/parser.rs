// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::rc::Rc;
use std::vec;

use crate::Source;
use crate::error::{Error, Place, Problem};
use crate::lexer::{self, Token};

/// Blocks and brackets inside each other. Deeper ones could overflow the stack.
const MAX_DEPTH: usize = 100;

/// Names that begin a statement of their own, see `Parser::action`.
pub(crate) const KEYWORDS: [&str; 10] = [
    "const", "cells", "text", "macro", "proc", "repeat", "if", "loop", "leave", "call",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    ShiftRight,
    And,
}

#[derive(Debug)]
pub(crate) enum Expression {
    Number(u32),
    Name(String),
    Binary(Box<Expression>, Operator, Box<Expression>),
}

pub(crate) type Block = Rc<[Statement]>;

#[derive(Debug)]
pub(crate) enum Action {
    Const(String, Expression),
    /// A name for the number that `run` needs for a proc.
    ConstProc(String, String),
    /// Name, how many, and the value they have when the seed starts.
    Cells(String, Option<Expression>, Option<Expression>),
    Text(String, Vec<u8>),
    Macro(String, Rc<[String]>, Block),
    Proc(String, Block),
    Repeat(String, Expression, Block),
    If(Expression, Block, Option<Block>),
    Loop(Block),
    Leave(Expression),
    Call(String),
    /// An instruction of the core or a macro.
    Use(String, Vec<Expression>),
}

#[derive(Debug)]
pub(crate) struct Statement {
    pub(crate) action: Action,
    pub(crate) place: Place,
}

pub(crate) fn parse(source: &Source) -> Result<Vec<Statement>, Error> {
    let tokens = lexer::tokens(source)?;
    // Something has to be there for a message, even if the file is empty.
    let last = Place {
        file: Rc::from(source.name),
        line: source.text.lines().count().max(1),
    };
    let mut parser = Parser {
        tokens: tokens.into_iter().peekable(),
        place: last,
        depth: 0,
    };
    let mut statements = Vec::new();
    while parser.more() {
        statements.push(parser.statement()?);
    }
    Ok(statements)
}

struct Parser {
    tokens: std::iter::Peekable<vec::IntoIter<(Token, Place)>>,
    /// The place of the last token that was taken.
    place: Place,
    depth: usize,
}

impl Parser {
    fn peek(&mut self) -> Option<&Token> {
        self.tokens.peek().map(|(token, _)| token)
    }

    fn next(&mut self) -> Option<Token> {
        let (token, place) = self.tokens.next()?;
        self.place = place;
        Some(token)
    }

    fn eat(&mut self, symbol: &'static str) -> bool {
        let found = self.peek() == Some(&Token::Symbol(symbol));
        if found {
            self.next();
        }
        found
    }

    /// Skips empty lines and tells whether anything comes after them.
    fn more(&mut self) -> bool {
        while self.peek() == Some(&Token::End) {
            self.next();
        }
        self.peek().is_some()
    }

    fn expected(&self, wanted: &'static str, found: Option<Token>) -> Error {
        let found = match found {
            None => String::from("the end of the file"),
            Some(Token::End) => String::from("the end of the line"),
            Some(Token::Name(name)) => format!("'{name}'"),
            Some(Token::Number(number)) => number.to_string(),
            Some(Token::Text(_)) => String::from("a text"),
            Some(Token::Symbol(symbol)) => format!("'{symbol}'"),
        };
        Problem::Expected { wanted, found }.at(&self.place)
    }

    fn name(&mut self) -> Result<String, Error> {
        match self.next() {
            Some(Token::Name(name)) => Ok(name),
            other => Err(self.expected("a name", other)),
        }
    }

    fn deeper(&mut self) -> Result<(), Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Problem::TooDeep.at(&self.place));
        }
        Ok(())
    }

    fn block(&mut self) -> Result<Block, Error> {
        match self.next() {
            Some(Token::Symbol("{")) => {}
            other => return Err(self.expected("'{'", other)),
        }
        let start = self.place.clone();
        self.deeper()?;
        let mut statements = Vec::new();
        loop {
            if !self.more() {
                return Err(Problem::BlockWithoutEnd.at(&start));
            }
            if self.eat("}") {
                self.depth -= 1;
                return Ok(Rc::from(statements));
            }
            statements.push(self.statement()?);
        }
    }

    fn statement(&mut self) -> Result<Statement, Error> {
        let name = self.name()?;
        let place = self.place.clone();
        let action = self.action(name)?;
        match self.peek() {
            None | Some(Token::End | Token::Symbol("}")) => Ok(Statement { action, place }),
            Some(_) => {
                let found = self.next();
                Err(self.expected("the end of the line", found))
            }
        }
    }

    fn action(&mut self, name: String) -> Result<Action, Error> {
        Ok(match name.as_str() {
            "const" => {
                let name = self.name()?;
                if !self.eat("=") {
                    let found = self.next();
                    return Err(self.expected("'='", found));
                }
                if self.peek() == Some(&Token::Name(String::from("proc"))) {
                    self.next();
                    return Ok(Action::ConstProc(name, self.name()?));
                }
                Action::Const(name, self.expression()?)
            }
            "cells" => {
                let name = self.name()?;
                let count = self.starts_expression().then(|| self.expression());
                let value = self.eat("=").then(|| self.expression());
                Action::Cells(name, count.transpose()?, value.transpose()?)
            }
            "text" => {
                let name = self.name()?;
                match self.next() {
                    Some(Token::Text(bytes)) => Action::Text(name, bytes),
                    other => return Err(self.expected("a text", other)),
                }
            }
            "macro" => {
                let name = self.name()?;
                let mut parameters = Vec::new();
                while let Some(Token::Name(_)) = self.peek() {
                    parameters.push(self.name()?);
                }
                Action::Macro(name, Rc::from(parameters), self.block()?)
            }
            "proc" => Action::Proc(self.name()?, self.block()?),
            "repeat" => Action::Repeat(self.name()?, self.expression()?, self.block()?),
            "if" => {
                let condition = self.expression()?;
                let then = self.block()?;
                let has_else = self.peek() == Some(&Token::Name(String::from("else")));
                let otherwise = if has_else {
                    self.next();
                    Some(self.block()?)
                } else {
                    None
                };
                Action::If(condition, then, otherwise)
            }
            "loop" => Action::Loop(self.block()?),
            "leave" => Action::Leave(self.expression()?),
            "call" => Action::Call(self.name()?),
            _ => {
                let mut arguments = Vec::new();
                while self.starts_expression() {
                    arguments.push(self.expression()?);
                }
                Action::Use(name, arguments)
            }
        })
    }

    fn starts_expression(&mut self) -> bool {
        matches!(
            self.peek(),
            Some(Token::Name(_) | Token::Number(_) | Token::Symbol("("))
        )
    }

    fn expression(&mut self) -> Result<Expression, Error> {
        self.binary(0)
    }

    /// Everything that binds at least as strong as `level`.
    fn binary(&mut self, level: u8) -> Result<Expression, Error> {
        let depth = self.depth;
        let mut left = self.operand()?;
        while let Some(Token::Symbol(symbol)) = self.peek()
            && let Some((operator, strength)) = operator(symbol)
            && strength >= level
        {
            self.next();
            self.deeper()?;
            let right = self.binary(strength + 1)?;
            left = Expression::Binary(Box::new(left), operator, Box::new(right));
        }
        self.depth = depth;
        Ok(left)
    }

    fn operand(&mut self) -> Result<Expression, Error> {
        match self.next() {
            Some(Token::Number(number)) => Ok(Expression::Number(number)),
            Some(Token::Name(name)) => Ok(Expression::Name(name)),
            Some(Token::Symbol("(")) => {
                self.deeper()?;
                let inside = self.expression()?;
                self.depth -= 1;
                if self.eat(")") {
                    return Ok(inside);
                }
                let found = self.next();
                Err(self.expected("')'", found))
            }
            other => Err(self.expected("a number or a cell", other)),
        }
    }
}

/// An operator and how strong it binds.
fn operator(symbol: &str) -> Option<(Operator, u8)> {
    Some(match symbol {
        "&" => (Operator::And, 0),
        ">>" => (Operator::ShiftRight, 1),
        // `word.3` is the cell 3 after `word`, so this is a plus as well.
        "+" | "." => (Operator::Add, 2),
        "-" => (Operator::Subtract, 2),
        "*" => (Operator::Multiply, 3),
        "/" => (Operator::Divide, 3),
        "%" => (Operator::Remainder, 3),
        _ => return None,
    })
}
