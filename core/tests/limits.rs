//! Every limit of README.md, exactly at the edge and one step past it. The
//! overview is in `core.rs`.

#[allow(dead_code, reason = "every test file uses another part of it")]
mod common;

use common::{A, B, C, CELLS, FREE, LAST, ONE, Seed, World, ZERO, run, run_text};
use std::fmt::Write as _;

/// Addresses close to 2^32, where a sum of 32 bits would wrap around to 0.
const HUGE: [u32; 4] = [u32::MAX, u32::MAX - 3, u32::MAX - 7, u32::MAX - 31];

#[track_caller]
fn is_outside(seed: &Seed, at: u32) {
    run(seed).fails(&format!("address outside of the world ({at})"));
}

/// Runs one instruction that must fail with the address `at`.
#[track_caller]
fn fails_outside(instruction: &str, at: u32) {
    let mut seed = Seed::new();
    seed.run(instruction);
    is_outside(&seed, at);
}

// The last cell of every access

#[test]
fn n_reaches_the_last_cell() {
    let mut seed = Seed::new();
    let cell = seed.fresh(2);
    seed.run(format!("n{LAST},0,0;"))
        .show(LAST)
        .run(format!("n{cell},{LAST},{ONE};n{},{ONE},{LAST};", cell + 1));
    seed.show(cell).show(cell + 1);
    run(&seed).prints("100");
}

#[test]
fn n_outside_fails() {
    for at in [CELLS, CELLS + 1].into_iter().chain(HUGE) {
        fails_outside(&format!("n{at},0,0;"), at);
        fails_outside(&format!("n{FREE},{at},0;"), at);
        fails_outside(&format!("n{FREE},0,{at};"), at);
        fails_outside(&format!("n{FREE},{ONE},{at};"), at);
    }
}

#[test]
fn j_reaches_the_last_cell_and_fails_outside() {
    let mut seed = Seed::new();
    seed.run(format!("n{LAST},0,0;j{LAST},1;o{B};l1;o{A};"));
    run(&seed).prints("A");
    for at in [CELLS, u32::MAX] {
        fails_outside(&format!("l1;j{at},1;"), at);
    }
}

/// `r`, `w`, `f` and `a` all follow a pointer or a start address.
#[test]
fn pointers_fit_into_the_last_32_cells() {
    let pointer = CELLS - 32;
    let mut seed = Seed::new();
    seed.number(pointer, ONE, 32)
        .run(format!("r{FREE},{pointer};"))
        .show(FREE);
    run(&seed).prints("1");

    let mut seed = Seed::new();
    seed.number(pointer, FREE, 32)
        .run(format!("w{pointer},{ONE};"))
        .show(FREE);
    run(&seed).prints("1");

    let mut seed = Seed::new();
    let code = seed.fresh(104);
    seed.store(code, &format!("o{A};"))
        .number(pointer, code, 32)
        .run(format!("a{pointer};"));
    run(&seed).prints("A");
}

#[test]
fn pointers_past_the_last_32_cells_fail() {
    for pointer in [CELLS - 31, CELLS - 1, CELLS] {
        fails_outside(&format!("r{FREE},{pointer};"), CELLS);
        fails_outside(&format!("w{pointer},0;"), CELLS);
        fails_outside(&format!("a{pointer};"), CELLS);
    }
    for pointer in HUGE {
        fails_outside(&format!("r{FREE},{pointer};"), pointer);
        fails_outside(&format!("w{pointer},0;"), pointer);
        fails_outside(&format!("a{pointer};"), pointer);
    }
}

#[test]
fn r_and_w_reach_the_last_cell() {
    let mut seed = Seed::new();
    let last = seed.pointer(LAST);
    let one = seed.pointer(ONE);
    seed.run(format!("w{last},{ONE};r{FREE},{last};"))
        .show(FREE)
        .run(format!("n{LAST},{ONE},{ONE};r{LAST},{one};"))
        .show(LAST)
        .run(format!("n{FREE},{ONE},{ONE};"))
        .run(format!("w{last},{FREE};"))
        .show(LAST);
    run(&seed).prints("110");
}

#[test]
fn r_and_w_outside_fail() {
    for at in [CELLS, CELLS + 1].into_iter().chain(HUGE) {
        let mut seed = Seed::new();
        let pointer = seed.pointer(at);
        seed.run(format!("r{FREE},{pointer};"));
        is_outside(&seed, at);

        let mut seed = Seed::new();
        let pointer = seed.pointer(at);
        seed.run(format!("w{pointer},0;"));
        is_outside(&seed, at);

        let mut seed = Seed::new();
        let pointer = seed.pointer(ONE);
        seed.run(format!("r{at},{pointer};"));
        is_outside(&seed, at);

        let mut seed = Seed::new();
        let pointer = seed.pointer(FREE);
        seed.run(format!("w{pointer},{at};"));
        is_outside(&seed, at);
    }
}

#[test]
fn i_needs_9_cells() {
    let at = CELLS - 9;
    let mut seed = Seed::new();
    seed.run(format!("i{at};o{at};"))
        .show(LAST)
        .run(format!("i{at};"))
        .show(LAST);
    World::new().run_main(&seed, b"x").prints("x01");

    for at in [CELLS - 8, CELLS - 1, CELLS] {
        fails_outside(&format!("i{at};"), CELLS);
    }
    for at in HUGE {
        fails_outside(&format!("i{at};"), at);
    }
}

#[test]
fn o_and_q_need_8_cells() {
    let at = CELLS - 8;
    let mut seed = Seed::new();
    seed.number(at, 200, 8).run(format!("o{at};q{at};"));
    run(&seed).exits(200, [200], "");

    for operator in ['o', 'q'] {
        for at in [CELLS - 7, CELLS - 1, CELLS] {
            fails_outside(&format!("{operator}{at};"), CELLS);
        }
        for at in HUGE {
            fails_outside(&format!("{operator}{at};"), at);
        }
    }
}

#[test]
fn f_names_end_in_the_last_cell() {
    let world = World::new();
    world.file("ab", "x");
    let name = CELLS - 24;
    let mut seed = Seed::new();
    seed.bytes(name, b"ab")
        .run(format!("f{name},{FREE},0;"))
        .show(FREE);
    world.run(&seed).prints("1");
}

#[test]
fn f_names_that_run_out_of_the_world_fail() {
    // Without the 0 byte, and with a byte that is not complete.
    for (name, bytes) in [(CELLS - 16, &b"ab"[..]), (CELLS - 7, b"")] {
        let mut seed = Seed::new();
        seed.bytes(name, bytes).run(format!("f{name},{FREE},0;"));
        is_outside(&seed, CELLS);
    }
    for at in [CELLS].into_iter().chain(HUGE) {
        fails_outside(&format!("f{at},{FREE},0;"), at);
    }
}

#[test]
fn f_answer_and_kind_reach_the_last_cell() {
    let world = World::new();
    world.file("ab", "x");
    let mut seed = Seed::new();
    let name = seed.fresh(24);
    seed.bytes(name, b"ab")
        .run(format!("f{name},{LAST},{LAST};"))
        .show(LAST);
    world.run(&seed).prints("1");

    for at in [CELLS, u32::MAX] {
        for operands in [format!("{at},0"), format!("{FREE},{at}")] {
            let mut seed = Seed::new();
            let name = seed.fresh(24);
            seed.bytes(name, b"ab").run(format!("f{name},{operands};"));
            world
                .run(&seed)
                .fails(&format!("address outside of the world ({at})"));
        }
    }
}

#[test]
fn a_needs_104_cells() {
    let mut seed = Seed::new();
    let at = CELLS - 104;
    let pointer = seed.store(at, &format!("o{A};")).pointer(at);
    seed.run(format!("a{pointer};"));
    run(&seed).prints("A");

    for at in [CELLS - 103, CELLS - 1, CELLS] {
        let mut seed = Seed::new();
        let pointer = seed.pointer(at);
        seed.run(format!("a{pointer};"));
        is_outside(&seed, CELLS);
    }
    for at in HUGE.into_iter().chain([u32::MAX - 103]) {
        let mut seed = Seed::new();
        let pointer = seed.pointer(at);
        seed.run(format!("a{pointer};"));
        is_outside(&seed, at);
    }
}
