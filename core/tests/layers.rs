// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The part "Layers" of README.md: who gets which layer, who owns what, who may
//! lock and who may write below the border. Attacks are in `attacks.rs`, the
//! overview is in `core.rs`.
//!
//! Most tests find out a layer with an appended `z`: it fails with a message
//! that names the layer it was stamped with.

#[allow(dead_code, reason = "every test file uses another part of it")]
mod common;

use common::{A, B, BORDER, C, CELLS, D, FREE, LAST, ONE, Outcome, Seed, World};

/// A world with the code files `lib` and `other` and the data file `data`.
fn world() -> World {
    let world = World::new();
    world.file("lib", "L").file("other", "O").file("data", "D");
    world
}

fn run(seed: &Seed) -> Outcome {
    world().run(seed)
}

/// Appends a `z`, runs it and expects this layer in the message.
#[track_caller]
fn stamps(seed: &mut Seed, layer: u32) {
    seed.define(99, "z;").run("c99;e;");
    is_layer(seed, layer);
}

#[track_caller]
fn is_layer(seed: &Seed, layer: u32) {
    run(seed).fails(&format!(
        "layer {layer} tried to close a file, only base may"
    ));
}

/// Definitions of one library, which is closed again afterwards. The first call
/// after boot is layer 2, the second one layer 3.
fn library(seed: &mut Seed, definitions: &[(u32, &str)]) {
    seed.open_code("lib");
    for (k, code) in definitions {
        seed.define(*k, code);
    }
    seed.run("z;");
}

// The boot phase

#[test]
fn in_boot_everything_appended_belongs_to_base() {
    let mut seed = Seed::new();
    // Main is open the whole time and has layer 1, but that does not count yet.
    seed.define(1, format!("n500,0,0;g{FREE};z;e;"))
        .run(format!("g{BORDER};c1;"))
        .show(500)
        .run("e;");
    run(&seed).prints("1");
}

#[test]
fn a_file_opened_in_boot_keeps_layer_0() {
    let mut seed = Seed::new();
    seed.open_code("lib");
    seed.run(format!("g{BORDER};"))
        .define(1, "n500,0,0;e;")
        .run("c1;")
        .show(500)
        .run("e;");
    run(&seed).prints("1");
}

#[test]
fn main_counts_again_when_the_boot_file_is_closed() {
    let mut seed = Seed::new();
    seed.open_code("lib");
    seed.run(format!("g{BORDER};z;"));
    stamps(&mut seed, 1);
}

#[test]
fn boot_files_do_not_use_up_layers() {
    let mut seed = Seed::new();
    for _ in 0..3 {
        seed.open_code("lib");
    }
    seed.run(format!("g{BORDER};"));
    seed.open_code("other");
    stamps(&mut seed, 2);
}

#[test]
fn definitions_from_boot_belong_to_base() {
    let mut seed = Seed::new();
    seed.define(1, "e;").run(format!("g{BORDER};"));
    library(&mut seed, &[(2, "x1;e;")]);
    seed.run("c2;");
    run(&seed).fails("not yours to lock (1)");
}

#[test]
fn a_border_of_0_ends_the_boot_phase_too() {
    let mut seed = Seed::new();
    seed.run("g0;");
    stamps(&mut seed, 1);
}

#[test]
fn g_in_appended_code_ends_the_boot_phase_at_once() {
    let mut seed = Seed::new();
    let close = seed.stored("z;");
    seed.define(1, format!("g{BORDER};d2;a{close};e;"))
        .run("c1;c2;");
    is_layer(&seed, 1);
}

// Layers of files

#[test]
fn main_is_layer_1_after_boot() {
    stamps(&mut Seed::after_boot(), 1);
}

#[test]
fn code_files_get_2_3_and_so_on_and_closing_gives_nothing_back() {
    let mut seed = Seed::after_boot();
    seed.open_code("lib");
    stamps(&mut seed, 2);

    let mut seed = Seed::after_boot();
    seed.open_code("lib");
    seed.open_code("lib");
    stamps(&mut seed, 3);

    let mut seed = Seed::after_boot();
    seed.open_code("lib");
    seed.run("z;");
    seed.open_code("lib");
    seed.run("z;");
    seed.open_code("other");
    stamps(&mut seed, 4);
}

#[test]
fn data_and_missing_files_use_up_no_layer() {
    let mut seed = Seed::after_boot();
    for _ in 0..3 {
        seed.open_data("data");
        seed.run("z;");
        seed.open_code("missing");
        seed.open_code("");
    }
    seed.open_code("lib");
    stamps(&mut seed, 2);
}

#[test]
fn a_data_file_has_the_layer_that_opened_it() {
    // Main stays below it, so anything lower than 2 would show as 1.
    let mut seed = Seed::after_boot();
    let name = seed.fresh(40);
    seed.bytes(name, b"data");
    library(&mut seed, &[(9, &format!("f{name},{FREE},0;e;"))]);
    let start = seed.clone();
    seed.run("c9;");
    stamps(&mut seed, 2);
    // Closed again, main counts.
    let mut seed = start;
    seed.run("c9;z;");
    stamps(&mut seed, 1);
}

#[test]
fn a_second_border_does_not_start_the_layers_again() {
    let mut seed = Seed::after_boot();
    seed.open_code("lib");
    seed.run("z;g500;");
    seed.open_code("lib");
    stamps(&mut seed, 3);
}

#[test]
fn closing_a_file_brings_back_the_layer_below() {
    let mut seed = Seed::after_boot();
    seed.open_code("lib");
    seed.open_code("other");
    seed.run("z;");
    stamps(&mut seed, 2);

    let mut seed = Seed::after_boot();
    seed.open_code("lib");
    seed.run("z;");
    stamps(&mut seed, 1);
}

#[test]
fn a_file_keeps_its_layer_at_its_end() {
    let mut seed = Seed::after_boot();
    seed.open_code("lib");
    seed.run(format!("i{FREE};i{FREE};i{FREE};"));
    stamps(&mut seed, 2);
}

#[test]
fn a_library_may_open_files_that_get_the_next_layer() {
    let mut seed = Seed::after_boot();
    let name = seed.fresh(48);
    seed.bytes(name, b"other");
    library(&mut seed, &[(1, &format!("f{name},{FREE},{ONE};e;"))]);
    seed.run("c1;");
    stamps(&mut seed, 3);
}

#[test]
fn without_main_only_the_instruction_counts() {
    // Main is closed. A data file that base opens then belongs to base.
    for data in [false, true] {
        let mut seed = Seed::after_boot();
        seed.run("z;");
        if data {
            seed.open_data("data");
        }
        seed.define(1, "n500,0,0;e;").run("c1;").show(500).run("e;");
        run(&seed).prints("1");
    }
}

// The acting layer is the highest of three

#[test]
fn a_counts_the_layer_of_the_running_instruction() {
    let mut seed = Seed::after_boot();
    let close = seed.stored("z;");
    library(&mut seed, &[(1, &format!("a{close};e;"))]);
    seed.run("d2;c1;c2;");
    is_layer(&seed, 2);
}

#[test]
fn a_counts_the_layer_of_the_top_code_file() {
    // Main's code runs while the library is open.
    let mut seed = Seed::after_boot();
    let close = seed.stored("z;");
    seed.define(1, format!("a{close};e;"));
    seed.open_code("lib");
    seed.run("d2;c1;c2;");
    is_layer(&seed, 2);
}

#[test]
fn a_counts_the_layer_of_the_caller() {
    // Base does the work, once for the library and once for main.
    for (caller, layer) in [(2, 2), (3, 1)] {
        let mut seed = Seed::new();
        let close = seed.stored("z;");
        seed.define(1, format!("a{close};e;"))
            .run(format!("g{BORDER};"));
        library(&mut seed, &[(2, "c1;e;")]);
        seed.define(3, "c1;e;").run(format!("d4;c{caller};c4;"));
        is_layer(&seed, layer);
    }
}

#[test]
fn a_does_not_count_callers_that_have_returned() {
    let mut seed = Seed::after_boot();
    library(&mut seed, &[(1, "e;")]);
    seed.run("c1;");
    stamps(&mut seed, 1);
}

#[test]
fn d_makes_the_acting_layer_the_owner() {
    // Base runs the `d`, once for the library and once for main. Then the
    // library locks, which works only if it is the owner.
    let seed = |caller: u32| {
        let mut seed = Seed::new();
        seed.define(1, "d9;e;").run(format!("g{BORDER};"));
        library(&mut seed, &[(2, "c1;e;"), (5, "x9;e;")]);
        seed.define(3, "c1;e;").run(format!("c{caller};c5;o{A};e;"));
        seed
    };
    run(&seed(2)).prints("A");
    run(&seed(3)).fails("not yours to lock (9)");
}

#[test]
fn d_counts_the_layer_of_the_top_code_file() {
    let mut seed = Seed::after_boot();
    seed.define(1, "d9;e;");
    seed.open_code("lib");
    seed.run("c1;")
        .define(2, "x9;e;")
        .run(format!("z;c2;o{A};e;"));
    run(&seed).prints("A");
}

#[test]
fn x_counts_the_layer_of_the_top_code_file() {
    // Not even main's own code may lock main's definition while a library is
    // open: the acting layer is the highest one.
    let mut seed = Seed::after_boot();
    seed.define(1, "e;").define(2, "x1;e;");
    seed.open_code("lib");
    seed.run("c2;");
    run(&seed).fails("not yours to lock (1)");
}

#[test]
fn x_counts_the_highest_of_all_callers() {
    // Layer 3 uses a routine of layer 2, and that one lets base lock something
    // that belongs to layer 2.
    let mut seed = Seed::new();
    seed.define(1, "x9;e;").run(format!("g{BORDER};"));
    library(&mut seed, &[(9, "e;"), (2, "c1;e;")]);
    library(&mut seed, &[(3, "c2;e;")]);
    let start = seed.text().to_owned();
    seed.run("c3;");
    run(&seed).fails("not yours to lock (9)");
    // Without layer 3 the routine works.
    world()
        .run_bytes(format!("{start}c2;o{A};d9;").as_bytes(), b"")
        .prints_and_fails("A", "can not change (9)");
}

#[test]
fn a_routine_of_main_does_not_lend_its_rights() {
    // A library calls main. It must not matter whether main then locks with its
    // own hands or through base.
    let mut seed = Seed::new();
    seed.define(1, "x9;e;").run(format!("g{BORDER};"));
    seed.define(9, "e;").define(4, "c1;e;").define(5, "x9;e;");
    library(&mut seed, &[(2, "c4;e;"), (3, "c5;e;")]);
    let start = seed.text().to_owned();
    for call in ["c2;", "c3;"] {
        world()
            .run_bytes(format!("{start}{call}").as_bytes(), b"")
            .fails("not yours to lock (9)");
    }
    for call in ["c4;", "c5;"] {
        world()
            .run_bytes(format!("{start}{call}o{A};d9;").as_bytes(), b"")
            .prints_and_fails("A", "can not change (9)");
    }
}

#[test]
fn j_reaches_the_same_or_a_higher_layer() {
    // Main and base jump into a library, the library jumps within itself.
    let mut seed = Seed::after_boot();
    library(
        &mut seed,
        &[(9, format!("j{ONE},7;q{ONE};l7;o{A};e;").as_str())],
    );
    seed.define(10, format!("j{ONE},7;"));
    seed.run(format!("c9;c10;j{ONE},7;"));
    run(&seed).prints("AAA");
}

#[test]
fn j_of_main_does_not_reach_base() {
    let mut seed = Seed::new();
    seed.define(1, "l5;z;e;").run(format!("g{BORDER};"));
    seed.define(2, format!("j{ONE},5;e;")).run("c2;");
    run(&seed).fails("layer 1 tried to jump into layer 0 (5)");
}

#[test]
fn j_goes_from_one_library_to_a_higher_one_only() {
    for (from, to) in [(2, 3), (3, 2)] {
        let mut seed = Seed::after_boot();
        for layer in [2, 3] {
            let code = if layer == to {
                format!("l5;o{A};e;")
            } else {
                String::from("e;")
            };
            let jump = format!("j{ONE},5;e;");
            library(&mut seed, &[(layer, &code), (layer + 2, &jump)]);
        }
        seed.run(format!("c{};e;", from + 2));
        let outcome = run(&seed);
        if from < to {
            outcome.prints("A");
        } else {
            outcome.fails("layer 3 tried to jump into layer 2 (5)");
        }
    }
}

#[test]
fn j_into_a_lower_layer_matters_only_when_taken() {
    let mut seed = Seed::new();
    seed.define(1, format!("l5;o{B};e;"))
        .run(format!("g{BORDER};"));
    library(&mut seed, &[(9, format!("j0,5;o{A};e;").as_str())]);
    seed.run("c9;e;");
    run(&seed).prints("A");
}

#[test]
fn code_runs_on_into_the_same_or_a_higher_layer() {
    let mut seed = Seed::after_boot();
    seed.define(1, format!("o{A};"));
    seed.open_code("lib");
    seed.append(format!("o{B};")).append(format!("o{C};e;"));
    seed.run("c1;e;");
    run(&seed).prints("ABC");
}

#[test]
fn code_runs_on_into_a_lower_layer_only_behind_an_end() {
    for (end, works) in [
        ("e;", true),
        ("q0;", true),
        ("c1;", false),
        ("j0,1;", false),
    ] {
        let mut seed = Seed::after_boot();
        library(&mut seed, &[(1, end)]);
        seed.define(2, format!("o{A};e;")).run("c2;e;");
        let outcome = run(&seed);
        if works {
            outcome.prints("A");
        } else {
            outcome.fails("layer 2 would run on into layer 1, there is no 'e' between");
        }
    }
}

// Owners and locks

#[test]
fn main_locks_everything() {
    for k in [1, 2, 3] {
        let mut seed = Seed::new();
        seed.define(1, "e;").run(format!("g{BORDER};"));
        library(&mut seed, &[(2, "e;")]);
        seed.define(3, "e;")
            .define(4, "x1;x2;x3;e;")
            .run(format!("c4;o{A};d{k};"));
        run(&seed).prints_and_fails("A", &format!("can not change ({k})"));
    }
}

#[test]
fn base_locks_everything_while_no_library_is_involved() {
    for k in [1, 2, 3] {
        let mut seed = Seed::new();
        seed.define(1, "e;").run(format!("g{BORDER};"));
        library(&mut seed, &[(2, "e;")]);
        seed.define(3, "e;").run(format!("x1;x2;x3;o{A};d{k};"));
        run(&seed).prints_and_fails("A", &format!("can not change ({k})"));
    }
}

#[test]
fn a_library_locks_its_own() {
    let mut seed = Seed::after_boot();
    seed.open_code("lib");
    seed.define(1, "e;")
        .define(2, "x1;x1;e;")
        .run(format!("c2;o{A};d1;"));
    run(&seed).prints_and_fails("A", "can not change (1)");
}

#[test]
fn a_library_does_not_lock_what_belongs_to_others() {
    // 1 is base's, 2 main's, 3 layer 2's, 4 its own, 7 layer 4's.
    let seed = |k: u32| {
        let mut seed = Seed::new();
        seed.define(1, "e;").run(format!("g{BORDER};"));
        seed.define(2, "e;");
        library(&mut seed, &[(3, "e;")]);
        library(&mut seed, &[(4, "e;"), (5, &format!("x{k};e;"))]);
        library(&mut seed, &[(7, "e;")]);
        seed.run(format!("c5;o{A};e;"));
        seed
    };
    for k in [1, 2, 3, 7] {
        run(&seed(k)).fails(&format!("not yours to lock ({k})"));
    }
    run(&seed(4)).prints("A");
    run(&seed(6)).fails("nothing to lock (6)");
}

#[test]
fn a_locked_definition_is_locked_for_everybody() {
    // Locked by main, changed by base in the seed, by main and by a library.
    let seed = |change: &str| {
        let mut seed = Seed::after_boot();
        seed.define(1, "e;").define(2, "x1;e;").define(3, "d1;e;");
        library(&mut seed, &[(4, "d1;e;")]);
        seed.run(format!("c2;o{A};{change}"));
        seed
    };
    for change in ["d1;", "c3;", "c4;"] {
        run(&seed(change)).prints_and_fails("A", "can not change (1)");
    }
}

#[test]
fn anyone_redefines_what_is_not_locked() {
    // 1 is base's, 2 main's, 3 layer 2's. Layer 3 replaces all of them.
    let mut seed = Seed::new();
    seed.define(1, format!("o{A};e;"))
        .run(format!("g{BORDER};"))
        .define(2, format!("o{B};e;"));
    library(&mut seed, &[(3, &format!("o{C};e;"))]);
    let replaced = format!("o{D};e;");
    let all = "c1;c2;c3;";
    seed.run(all);
    library(&mut seed, &[(1, &replaced), (2, &replaced), (3, &replaced)]);
    seed.run(all).run("e;");
    run(&seed).prints("ABCDDD");
}

#[test]
fn the_owner_stays_when_somebody_else_redefines() {
    // Main's definition, replaced by a library that then tries to lock it.
    let mut seed = Seed::after_boot();
    seed.define(1, "e;");
    library(&mut seed, &[(1, "e;"), (2, "x1;e;")]);
    seed.run("c2;");
    run(&seed).fails("not yours to lock (1)");

    // The library's definition, replaced by main and by another library.
    let mut seed = Seed::after_boot();
    library(&mut seed, &[(1, "e;"), (2, "x1;e;")]);
    seed.define(1, "e;");
    library(&mut seed, &[(1, "e;"), (3, "x1;e;")]);
    let start = seed.text().to_owned();
    seed.run(format!("c2;o{A};e;"));
    run(&seed).prints("A");
    world()
        .run_bytes(format!("{start}c3;").as_bytes(), b"")
        .fails("not yours to lock (1)");
}

// The border

/// Code that writes cell `at`, once with each instruction that can write.
fn writes(seed: &mut Seed, at: u32) -> [String; 5] {
    let one = seed.pointer(ONE);
    let to = seed.pointer(at);
    let name = seed.fresh(40);
    seed.bytes(name, b"data");
    [
        format!("n{at},0,0;e;"),
        format!("r{at},{one};e;"),
        format!("w{to},{ONE};e;"),
        format!("i{at};e;"),
        format!("f{name},{at},0;e;"),
    ]
}

#[test]
fn main_and_libraries_write_from_the_border_on() {
    for index in 0..5 {
        for main in [true, false] {
            let mut seed = Seed::after_boot();
            let code = &writes(&mut seed, BORDER)[index];
            if main {
                seed.define(1, code);
            } else {
                library(&mut seed, &[(1, code)]);
            }
            seed.run(format!("c1;o{A};e;"));
            run(&seed).prints("A");
        }
    }
}

#[test]
fn main_does_not_write_below_the_border() {
    for at in [BORDER - 1, 0] {
        for index in 0..5 {
            let mut seed = Seed::after_boot();
            let code = &writes(&mut seed, at)[index];
            seed.define(1, code).run("c1;");
            run(&seed).fails(&format!("this memory belongs to base ({at})"));
        }
    }
}

#[test]
fn everyone_reads_below_the_border() {
    // Pointers, a name, an instruction and a letter, all of them base's.
    let mut seed = Seed::new();
    let (name, target, letter, code, source) = (300, 400, 440, 480, 600);
    seed.bytes(name, b"data")
        .number(target, FREE, 32)
        .number(letter, u32::from('X'), 8)
        .store(700, &format!("o{A};"))
        .number(code, 700, 32)
        .number(source, ONE, 32)
        .run(format!("g{BORDER};"));
    let (bit, byte) = (FREE + 1, FREE + 10);
    library(
        &mut seed,
        &[(
            1,
            &format!(
                "n{bit},{ONE},0;r{bit},{source};w{target},{ONE};j{ONE},1;l1;\
                 f{name},{bit},0;i{byte};o{byte};o{letter};a{code};e;"
            ),
        )],
    );
    seed.run("c1;").show(FREE).run("e;");
    run(&seed).prints("DX1");
}

#[test]
fn base_writes_below_the_border_while_it_works_for_others() {
    // Called by a library, and with a library open on top.
    let mut seed = Seed::new();
    let codes = writes(&mut seed, 500);
    for (k, code) in (10..).zip(&codes) {
        seed.define(k, code);
    }
    seed.run(format!("g{BORDER};"));
    library(&mut seed, &[(1, "c10;c11;c12;c13;c14;e;")]);
    seed.open_code("lib");
    seed.run(format!("c1;o{A};"));
    run(&seed).prints("A");
}

#[test]
fn base_moves_the_border_up_and_down_again() {
    let seed = |border: u32, at: u32| {
        let mut seed = Seed::after_boot();
        library(&mut seed, &[(1, &format!("n{at},0,0;e;"))]);
        seed.run(format!("g{border};c1;o{A};e;"));
        seed
    };
    run(&seed(5000, 5000)).prints("A");
    run(&seed(5000, 4999)).fails("this memory belongs to base (4999)");
    run(&seed(500, 500)).prints("A");
    run(&seed(500, 499)).fails("this memory belongs to base (499)");
    run(&seed(0, 0)).prints("A");
    run(&seed(CELLS, LAST)).fails(&format!("this memory belongs to base ({LAST})"));
}

#[test]
fn nobody_but_base_closes_files_or_moves_the_border() {
    for (code, what) in [("z;", "close a file"), ("g0;", "move the border")] {
        let mut seed = Seed::after_boot();
        seed.define(1, code).run("c1;");
        run(&seed).fails(&format!("layer 1 tried to {what}, only base may"));
    }
}

#[test]
fn base_closes_for_others_what_they_had_opened() {
    // Like reading a whole file: base opens it, reads and closes.
    let mut seed = Seed::new();
    let name = seed.fresh(40);
    seed.bytes(name, b"data");
    seed.define(1, format!("f{name},{FREE},0;i{FREE};o{FREE};z;e;"))
        .run(format!("g{BORDER};"));
    library(&mut seed, &[(2, "c1;c1;e;")]);
    seed.define(3, "c2;c1;e;");
    seed.open_code("other");
    // For main, for a library, and for a library that main calls.
    seed.run(format!("c2;c3;z;i{FREE};o{FREE};e;"));
    let world = world();
    world.file("data", "D");
    world.run_main(&seed, b"M").prints("DDDDDM");
}

#[test]
fn base_imports_a_file_for_a_caller() {
    // Code of main lets base open a library, use its word and close it.
    let mut seed = Seed::new();
    let name = seed.fresh(32);
    seed.bytes(name, b"lib");
    let routine = format!("f{name},{FREE},{ONE};c9;z;e;");
    seed.define(1, routine)
        .define(9, format!("o{A};e;"))
        .run(format!("g{BORDER};"));
    seed.define(2, "c1;e;")
        .run(format!("c2;i{FREE};o{FREE};e;"));
    world().run_main(&seed, b"M").prints("AM");
}

#[test]
fn base_does_not_close_what_was_open_before_the_call() {
    for (caller, layer) in [("main", 1), ("lib", 2)] {
        let mut seed = Seed::new();
        // Through a second base routine, so that base is the nearest caller.
        seed.define(1, "z;e;")
            .define(3, "c1;e;")
            .run(format!("g{BORDER};"));
        if caller == "lib" {
            seed.open_code("lib");
        }
        seed.define(2, "c3;e;").run("c2;");
        is_layer(&seed, layer);
    }
}

#[test]
fn base_does_not_move_the_border_for_others() {
    let mut seed = Seed::new();
    seed.define(1, "g500;e;").run(format!("g{BORDER};c1;"));
    library(&mut seed, &[(2, "c1;e;")]);
    seed.run("c2;");
    run(&seed).fails("layer 2 tried to move the border, only base may");
}
