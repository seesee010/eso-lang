// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Every limit of README.md, exactly at the edge and one step past it. The
//! overview is in `core.rs`.

#[allow(dead_code, reason = "every test file uses another part of it")]
mod common;

use common::{A, B, C, CELLS, FREE, FileKind, LAST, ONE, Seed, World, ZERO};

/// Addresses close to 2^32, where a sum of 32 bits would wrap around to 0.
const HUGE: [u32; 4] = [u32::MAX, u32::MAX - 3, u32::MAX - 7, u32::MAX - 31];

#[track_caller]
fn is_outside(seed: &Seed, at: u32) {
    common::run(seed).fails(&format!("address outside of the world ({at})"));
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
    common::run(&seed).prints("100");
}

#[test]
fn n_outside_fails() {
    let outside = [CELLS, CELLS + 1].into_iter().chain(HUGE);
    for at in outside {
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
    common::run(&seed).prints("A");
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
    common::run(&seed).prints("1");

    let mut seed = Seed::new();
    seed.number(pointer, FREE, 32)
        .run(format!("w{pointer},{ONE};"))
        .show(FREE);
    common::run(&seed).prints("1");

    let mut seed = Seed::new();
    let code = seed.fresh(104);
    seed.store(code, &format!("o{A};"))
        .number(pointer, code, 32)
        .run(format!("a{pointer};"));
    common::run(&seed).prints("A");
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
    common::run(&seed).prints("110");
}

#[test]
fn r_and_w_outside_fail() {
    let outside = [CELLS, CELLS + 1].into_iter().chain(HUGE);
    for at in outside {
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
    common::run(&seed).exits(200, [200], "");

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
    let outside = [CELLS].into_iter().chain(HUGE);
    for at in outside {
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
    common::run(&seed).prints("A");

    for at in [CELLS - 103, CELLS - 1, CELLS] {
        let mut seed = Seed::new();
        let pointer = seed.pointer(at);
        seed.run(format!("a{pointer};"));
        is_outside(&seed, CELLS);
    }
    let outside = HUGE.into_iter().chain([u32::MAX - 103]);
    for at in outside {
        let mut seed = Seed::new();
        let pointer = seed.pointer(at);
        seed.run(format!("a{pointer};"));
        is_outside(&seed, at);
    }
}

// Instructions, labels, definitions

const MOST_CODE: usize = 1_048_576;

#[test]
fn a_seed_of_1048576_instructions_is_fine_and_one_more_is_not() {
    let mut seed = "e;".repeat(MOST_CODE);
    common::run_text(&seed).prints("");
    seed.push_str("e;");
    common::run_text(&seed).fails("too much code (1048576)");
}

#[test]
fn a_fills_up_the_code_and_then_fails() {
    let mut seed = Seed::new();
    let nothing = seed.stored("e;");
    seed.run(format!("a{nothing};o{A};a{nothing};o{B};e;"));
    let missing = MOST_CODE - 1 - seed.count();
    seed.run("e;".repeat(missing));
    common::run(&seed).prints_and_fails("A", "too much code (1048576)");
}

#[test]
fn labels_go_up_to_65535() {
    let mut seed = Seed::new();
    seed.run(format!("j{ONE},65535;o{B};l65535;o{A};"));
    common::run(&seed).prints("A");
    common::run_text("l65536;").fails("too many labels (65536)");
    common::run_text("l4294967295;").fails("too many labels (4294967295)");
}

#[test]
fn appended_labels_go_up_to_65535() {
    let mut seed = Seed::new();
    seed.append(format!("l65535;o{A};e;"))
        .run(format!("j{ONE},65535;"));
    common::run(&seed).prints("A");
    for label in [65536, u32::MAX] {
        let mut seed = Seed::new();
        seed.append(format!("l{label};"));
        common::run(&seed).fails(&format!("too many labels ({label})"));
    }
}

#[test]
fn j_past_the_last_label_is_an_unknown_label() {
    for label in [65535, 65536, u32::MAX] {
        let mut seed = Seed::new();
        seed.run(format!("j{ZERO},{label};j{ONE},{label};"));
        common::run(&seed).fails(&format!("no such label ({label})"));
    }
}

#[test]
fn definitions_go_up_to_65535() {
    let mut seed = Seed::new();
    seed.define(65535, format!("o{A};e;"))
        .run("c65535;x65535;d65535;");
    common::run(&seed).prints_and_fails("A", "can not change (65535)");
    common::run_text("d65536;").fails("too many definitions (65536)");
    common::run_text("d4294967295;").fails("too many definitions (4294967295)");
}

#[test]
fn definitions_past_the_last_one_count_as_unused() {
    for k in [65535, 65536, u32::MAX] {
        common::run_text(format!("c{k};")).fails(&format!("is not defined ({k})"));
        common::run_text(format!("x{k};")).fails(&format!("nothing to lock ({k})"));
    }
}

// Calls

/// `count` definitions that call each other, the last one prints.
fn chain(count: u32) -> Seed {
    let mut seed = Seed::new();
    for k in 1..count {
        seed.define(k, format!("c{};e;", k + 1));
    }
    seed.define(count, format!("o{A};e;"))
        .run(format!("c1;o{B};e;"));
    seed
}

#[test]
fn calls_nest_4096_deep_and_come_back() {
    common::run(&chain(4096)).prints("AB");
}

#[test]
fn calls_do_not_nest_4097_deep() {
    common::run(&chain(4097)).fails("too deep (4096)");
}

#[test]
fn endless_recursion_fails() {
    let mut seed = Seed::new();
    seed.define(1, "c1;e;").run(format!("o{C};c1;e;"));
    common::run(&seed).prints_and_fails("C", "too deep (4096)");
}

#[test]
fn calls_one_after_the_other_have_no_limit() {
    let mut seed = Seed::new();
    seed.define(1, "e;")
        .run("c1;".repeat(5000))
        .run(format!("o{A};e;"));
    common::run(&seed).prints("A");
}

// Files

/// Opens `count` files on top of each other and shows the last answer.
fn open_files(count: usize, kind: FileKind) -> Seed {
    let mut seed = Seed::new();
    let worked = seed.open("file", kind);
    let again = seed.text().lines().last().unwrap().to_owned();
    for _ in 1..count {
        seed.run(format!("n{worked},{ONE},{ONE};")).run(&again);
    }
    seed.show(worked);
    seed
}

#[test]
fn files_go_up_to_64_with_main() {
    let world = World::new();
    world.file("file", "");
    for kind in [FileKind::Data, FileKind::Code] {
        world.run(&open_files(63, kind)).prints("1");
        world
            .run(&open_files(64, kind))
            .fails("too many files (64)");
    }
}

#[test]
fn closed_files_do_not_count() {
    let world = World::new();
    world.file("file", "x");
    let mut seed = Seed::new();
    seed.run("z;"); // main counts too, so now there is room for 64
    for _ in 0..200 {
        seed.open_data("file");
        seed.run("z;");
    }
    let mut last = 0;
    for _ in 0..64 {
        last = seed.open_data("file");
    }
    seed.show(last).run(format!("i{FREE};o{FREE};"));
    seed.open_data("file");
    world
        .run(&seed)
        .prints_and_fails("1x", "too many files (64)");
}

// Layers

/// Opens and closes `count` code files after boot. The last one stays open.
fn open_layers(count: usize) -> Seed {
    let mut seed = Seed::after_boot();
    seed.open_code("file");
    let again = seed.text().lines().last().unwrap().to_owned();
    for _ in 1..count {
        seed.run("z;").run(&again);
    }
    seed
}

#[test]
fn layers_go_from_2_to_255() {
    let world = World::new();
    world.file("file", "");
    for (count, layer) in [(1, 2), (2, 3), (253, 254), (254, 255)] {
        let mut seed = open_layers(count);
        seed.define(1, "z;").run("c1;");
        world.run(&seed).fails(&format!(
            "layer {layer} tried to close a file, only base may"
        ));
    }
}

#[test]
fn a_code_file_after_layer_255_fails() {
    let world = World::new();
    world.file("file", "");
    world.run(&open_layers(255)).fails("too many layers (255)");
}

#[test]
fn a_data_file_after_layer_255_is_fine() {
    let world = World::new();
    world.file("file", "").file("data", "x");
    let mut seed = open_layers(254);
    seed.open_data("data");
    seed.run(format!("i{FREE};o{FREE};"));
    world.run(&seed).prints("x");
}

// Names

#[test]
fn names_of_255_bytes_open_and_256_do_not() {
    use std::fmt::Write;

    let world = World::new();
    let folder = "f".repeat(100);
    world.folder(&folder);
    let mut seed = Seed::new();
    let mut shown = Vec::new();
    for length in [254, 255, 256] {
        let mut name = format!("{folder}/");
        while name.len() < length {
            write!(name, "{}", length % 10).unwrap();
        }
        // The file is there, only its name is too long for `f`.
        world.file(&name, "");
        shown.push(seed.open_data(&name));
    }
    for worked in shown {
        seed.show(worked);
    }
    world.run(&seed).prints("110");
}

#[test]
fn much_longer_names_give_0_too() {
    let world = World::new();
    let mut seed = Seed::new();
    for length in [257, 511, 512, 5000] {
        let worked = seed.open_data("f".repeat(length));
        seed.show(worked);
    }
    // The first 255 bytes alone would be a good name.
    world.file("g".repeat(255), "");
    let worked = seed.open_data("g".repeat(256));
    seed.show(worked);
    world.run(&seed).prints("00000");
}
