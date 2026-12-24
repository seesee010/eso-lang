// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Random terms of arithmetic, with the value that they have to give.

use std::fmt::Write;

use crate::tower::Random;

/// Writes a random term, and gives its value and its level.
pub fn term(random: &mut Random, depth: u32, text: &mut String) -> i32 {
    if depth == 0 || random.below(4) == 0 {
        let number = random.next() >> random.below(32);
        text.push_str(&number.to_string());
        return number.cast_signed();
    }
    // Always with brackets. The levels have a test of their own.
    let operator = ["-", "~", "+", "-", "&", "><", "|", "!&", "*"][random.below(9)];
    let is_prefix = random.below(4) == 0;
    text.push('(');
    let value = if is_prefix {
        text.push_str(if operator == "-" { "-" } else { "~" });
        let a = term(random, depth - 1, text);
        if operator == "-" {
            a.wrapping_neg()
        } else {
            !a
        }
    } else {
        let operator = if operator == "~" { "+" } else { operator };
        let a = term(random, depth - 1, text);
        write!(text, " {operator} ").expect("a string takes text");
        let b = term(random, depth - 1, text);
        match operator {
            "+" => a.wrapping_add(b),
            "-" => a.wrapping_sub(b),
            "&" => a & b,
            "><" => a ^ b,
            "|" => a | b,
            "*" => a.wrapping_mul(b),
            _ => !(a & b),
        }
    };
    text.push(')');
    value
}
