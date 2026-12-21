// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A 32-bit adder out of NANDs, the first thing base has to build itself. The
//! overview is in `core.rs`.

#[allow(dead_code, reason = "every test file uses another part of it")]
mod common;

use common::{ONE, Seed, World};

const LEFT: u32 = 2000;
const RIGHT: u32 = 2100;
const SUM: u32 = 2200;
const CARRY: u32 = 2300;
/// Scratch cells of one bit.
const T: u32 = 2400;

/// Reads pairs of numbers from main until it ends and prints every sum.
fn adder() -> Seed {
    let mut seed = Seed::new();
    seed.run("l1;");
    for number in [LEFT, RIGHT] {
        for byte in 0..4 {
            seed.run(format!("i{};", number + 8 * byte));
            if number == LEFT && byte == 0 {
                seed.run(format!("j{},2;", LEFT + 8));
            }
        }
    }
    seed.run(format!("n{CARRY},{ONE},{ONE};"));
    for bit in 0..32 {
        let (a, b, sum) = (LEFT + bit, RIGHT + bit, SUM + bit);
        for (to, x, y) in [
            (T, a, b),
            (T + 1, a, T),
            (T + 2, b, T),
            (T + 3, T + 1, T + 2), // a xor b
            (T + 4, T + 3, CARRY),
            (T + 5, T + 3, T + 4),
            (T + 6, CARRY, T + 4),
            (sum, T + 5, T + 6),
            (CARRY, T, T + 4),
        ] {
            seed.run(format!("n{to},{x},{y};"));
        }
    }
    for byte in 0..4 {
        seed.run(format!("o{};", SUM + 8 * byte));
    }
    seed.run(format!("j{ONE},1;l2;e;"));
    seed
}

#[test]
fn adds_like_wrapping_add() {
    let min = i32::MIN.cast_unsigned();
    let max = i32::MAX.cast_unsigned();
    let edges = [0, 1, 2, u32::MAX, u32::MAX - 1, min, min + 1, max, max - 1];
    let mut pairs: Vec<(u32, u32)> = edges
        .iter()
        .flat_map(|a| edges.iter().map(|b| (*a, *b)))
        .collect();

    // xorshift32 with a fixed start
    let mut state = 0x2026_0703_u32;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    pairs.extend((0..256).map(|_| (random(), random())));

    let input: Vec<u8> = pairs
        .iter()
        .flat_map(|(a, b)| [a.to_le_bytes(), b.to_le_bytes()].concat())
        .collect();
    let outcome = World::new().run_main(&adder(), &input);
    assert_eq!((outcome.stderr.as_str(), outcome.code), ("", Some(0)));
    assert_eq!(outcome.stdout.len(), 4 * pairs.len());
    let (sums, _) = outcome.stdout.as_chunks();
    for ((a, b), sum) in pairs.iter().zip(sums) {
        let sum = u32::from_le_bytes(*sum);
        assert_eq!(sum, a.wrapping_add(*b), "{a} + {b}");
    }
}
