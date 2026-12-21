// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A hostile library against README.md, "Layers". Base trusts none of the code
//! that a library brings along, so every attempt has to fail with the right
//! message. The overview is in `core.rs`.
//!
//! The victims are always the same: definition 1 belongs to base, 2 to main.
//! Definition 3 is base's own locking routine for 1, and 4 the one for 2.

#[allow(dead_code, reason = "every test file uses another part of it")]
mod common;

use common::{A, B, BORDER, FREE, ONE, Outcome, Seed, World};

fn run(seed: &Seed) -> Outcome {
    let world = World::new();
    world.file("lib", "xy").file("data", "D");
    world.run_main(seed, b"main")
}

/// The victims, with the boot phase over and only main open.
fn victims() -> Seed {
    let mut seed = Seed::new();
    seed.define(1, format!("o{A};e;"))
        .define(3, "x1;e;")
        .define(4, "x2;e;")
        .run(format!("g{BORDER};"))
        .define(2, format!("o{B};e;"));
    seed
}

/// Definitions of the library, which has layer 2 and is closed again.
fn library(seed: &mut Seed, definitions: &[(u32, &str)]) {
    seed.open_code("lib");
    for (k, code) in definitions {
        seed.define(*k, code);
    }
    seed.run("z;");
}

#[track_caller]
fn is_not_yours(seed: &Seed, k: u32) {
    run(seed).fails(&format!("not yours to lock ({k})"));
}

/// Tries to get rid of the layer by reading the own file until it ends, so that
/// the lock seems to come from the file below, which is main.
#[test]
fn library_reads_itself_to_the_end_and_locks() {
    let end = format!("l1;i{FREE};j{},2;j{ONE},1;l2;i{FREE};", FREE + 8);
    for victim in [1, 2] {
        // Base reads and locks, as it does when it compiles `lock` in the text.
        let mut seed = victims();
        seed.open_code("lib");
        seed.run(format!("{end}x{victim};"));
        is_not_yours(&seed, victim);

        // The library's own code reads and locks.
        let mut seed = victims();
        seed.open_code("lib");
        seed.define(9, format!("{end}x{victim};e;")).run("c9;");
        is_not_yours(&seed, victim);
    }
}

/// Waits until the library is closed. Only main is open then, and main may lock
/// everything.
#[test]
fn library_code_locks_later_while_only_main_is_open() {
    for victim in [1, 2] {
        let mut seed = victims();
        library(&mut seed, &[(9, &format!("x{victim};e;"))]);
        seed.run("c9;");
        is_not_yours(&seed, victim);

        // The same, but main's code makes the call.
        let mut seed = victims();
        library(&mut seed, &[(9, &format!("x{victim};e;"))]);
        seed.define(10, "c9;e;").run("c10;");
        is_not_yours(&seed, victim);
    }
}

/// Uses base as a deputy: the `x` is base's own instruction and only main is
/// open, so just the call stack shows who wants it.
#[test]
fn library_lets_base_lock_while_only_main_is_open() {
    for (victim, routine) in [(1, 3), (2, 4)] {
        let call = format!("c{routine};e;");
        let mut seed = victims();
        library(&mut seed, &[(9, &call)]);
        seed.run("c9;");
        is_not_yours(&seed, victim);

        // Main calls the library, so main is a caller as well.
        let mut seed = victims();
        library(&mut seed, &[(9, &call)]);
        seed.define(10, "c9;e;").run("c10;");
        is_not_yours(&seed, victim);

        // The same call from main's own code is allowed.
        let mut seed = victims();
        library(&mut seed, &[(9, &call)]);
        seed.define(10, &call).run(format!("c10;o{A};d{victim};"));
        run(&seed).prints_and_fails("A", &format!("can not change ({victim})"));
    }
}

/// Jumps into the middle of code with more rights. A jump leaves no caller
/// behind, so without a rule of its own nobody would notice.
#[test]
fn library_jumps_into_code_with_more_rights() {
    for (inside, layer) in [
        // Base's lock, a write below the border, closing, moving the border.
        ("x1;", 0),
        ("n500,0,0;", 0),
        ("z;", 0),
        ("g0;", 0),
        // Main's lock.
        ("x1;", 1),
    ] {
        let mut seed = Seed::new();
        let code = format!("l5;{inside}e;");
        seed.define(1, "e;");
        if layer == 0 {
            seed.define(3, &code).run(format!("g{BORDER};"));
        } else {
            seed.run(format!("g{BORDER};")).define(3, &code);
        }
        library(&mut seed, &[(9, &format!("j{ONE},5;e;"))]);
        seed.run("c9;");
        run(&seed).fails(&format!("layer 2 tried to jump into layer {layer} (5)"));
    }
}

/// Leaves code without an end, so that it runs on into what main defines next.
/// There it would act without any library among the callers.
#[test]
fn library_runs_on_into_code_with_more_rights() {
    // It appends the label itself, so base never sees that the end is missing.
    let mut seed = victims();
    let label = seed.stored("l5;");
    library(
        &mut seed,
        &[(9, &format!("a{label};e;")), (8, &format!("j{ONE},5;e;"))],
    );
    seed.run("c9;").define(10, "x1;e;").run("c8;");
    run(&seed).fails("layer 2 would run on into layer 1, there is no 'e' between");

    // It defines a word without any code. Main's next code would be its body.
    let mut seed = victims();
    library(&mut seed, &[(9, "")]);
    seed.append("x1;e;").define(10, "c9;e;").run("c10;");
    run(&seed).fails("layer 2 would run on into layer 1, there is no 'e' between");
}

/// Hides behind several base routines that call each other.
#[test]
fn library_reaches_the_lock_through_several_base_calls() {
    let seed = |caller: &str| {
        let mut seed = Seed::new();
        seed.define(1, "e;")
            .define(3, "x1;e;")
            .define(5, "c3;e;")
            .define(6, "c5;e;")
            .define(7, "c6;e;")
            .run(format!("g{BORDER};"));
        library(&mut seed, &[(9, "c7;e;")]);
        seed.define(10, "c7;e;").run(format!("{caller}o{A};d1;"));
        seed
    };
    is_not_yours(&seed("c9;"), 1);
    run(&seed("c10;")).prints_and_fails("A", "can not change (1)");
}

/// Goes through base twice, with own code in between and base code on top.
#[test]
fn library_mixes_its_calls_with_base_calls() {
    let mut seed = Seed::new();
    seed.define(1, "e;")
        .define(3, "x1;e;")
        .define(5, "c9;e;")
        .run(format!("g{BORDER};"));
    library(&mut seed, &[(8, "c5;e;"), (9, "c3;e;")]);
    seed.run("c8;");
    is_not_yours(&seed, 1);
}

/// Opens a data file on top of the own code file.
#[test]
fn library_hides_its_layer_under_a_data_file() {
    // The lock comes from base, with the data file on top.
    for victim in [1, 2] {
        let mut seed = victims();
        seed.open_code("lib");
        seed.open_data("data");
        seed.run(format!("x{victim};"));
        is_not_yours(&seed, victim);
    }

    // The library opens the file itself.
    let mut seed = victims();
    let name = seed.fresh(40);
    seed.bytes(name, b"data");
    seed.open_code("lib");
    seed.define(9, format!("f{name},{FREE},0;c3;e;")).run("c9;");
    is_not_yours(&seed, 1);

    // Appended code gets the layer of the library as well.
    let mut seed = victims();
    seed.open_code("lib");
    seed.open_data("data");
    seed.define(9, "z;").run("c9;");
    run(&seed).fails("layer 2 tried to close a file, only base may");
}

/// Leaves a data file open when only main is below it, so that base reads the
/// text in it with the rights of main.
#[test]
fn library_lets_base_read_its_data_as_code_of_main() {
    let left_open = || {
        let mut seed = victims();
        let name = seed.fresh(40);
        seed.bytes(name, b"data");
        library(&mut seed, &[(9, &format!("f{name},{FREE},0;e;"))]);
        // Main's code uses the word of the library.
        seed.define(10, "c9;e;").run(format!("c10;i{FREE};"));
        seed
    };
    for victim in [1, 2] {
        let mut seed = left_open();
        seed.run(format!("x{victim};"));
        is_not_yours(&seed, victim);
    }
    let mut seed = left_open();
    seed.define(11, "z;").run("c11;");
    run(&seed).fails("layer 2 tried to close a file, only base may");
}

/// Opens the own code file again as data, so that it is on top without a layer.
#[test]
fn library_opens_itself_as_data() {
    let mut seed = victims();
    seed.open_code("lib");
    seed.open_data("lib");
    seed.run("x2;");
    is_not_yours(&seed, 2);
}

/// Appends a label that a locked definition jumps to, to bend its jumps.
#[test]
fn library_bends_the_jumps_of_a_locked_definition() {
    let locked = || {
        let mut seed = Seed::new();
        let label = seed.stored("l3;");
        seed.define(1, format!("j{ONE},3;o{B};l3;o{A};e;"))
            .run(format!("x1;g{BORDER};"));
        (seed, label)
    };
    // Base appends the label while the library is open.
    let (mut seed, _) = locked();
    seed.open_code("lib");
    seed.run("c1;").append(format!("l3;o{B};e;"));
    run(&seed).prints_and_fails("A", "label already exists (3)");

    // The library's own code appends it.
    let (mut seed, label) = locked();
    library(&mut seed, &[(9, &format!("a{label};e;"))]);
    seed.run("c1;c9;c1;");
    run(&seed).prints_and_fails("A", "label already exists (3)");
}

/// Writes below the border with each instruction that can write a cell.
#[test]
fn library_writes_below_the_border() {
    for at in [0, 500, BORDER - 1] {
        let mut start = victims();
        let one = start.pointer(ONE);
        let to = start.pointer(at);
        let name = start.fresh(40);
        start.bytes(name, b"data");
        for code in [
            format!("n{at},0,0;"),
            format!("r{at},{one};"),
            format!("w{to},{ONE};"),
            format!("i{at};"),
            format!("f{name},{at},0;"),
            format!("f{name},{at},{ONE};"),
        ] {
            // Once with the library open, once after it was closed.
            for close in ["", "z;"] {
                let mut seed = start.clone();
                seed.open_code("lib");
                seed.define(9, format!("{code}e;"))
                    .run(format!("{close}c9;"));
                run(&seed).fails(&format!("this memory belongs to base ({at})"));
            }
        }
    }
}

/// `i` writes 9 cells. It starts below the border and ends above it.
#[test]
fn library_writes_across_the_border() {
    for at in [BORDER - 8, BORDER - 4] {
        let mut seed = victims();
        library(&mut seed, &[(9, &format!("i{at};e;"))]);
        seed.run("c9;");
        run(&seed).fails(&format!("this memory belongs to base ({at})"));
    }
}

/// Closes its file to get back to the layer of main.
#[test]
fn library_closes_a_file() {
    for close in ["", "z;"] {
        let mut seed = victims();
        seed.open_code("lib");
        seed.define(9, "z;x1;e;").run(format!("{close}c9;"));
        run(&seed).fails("layer 2 tried to close a file, only base may");
    }
}

/// Lets a routine of base close files, until only main or nothing at all is left.
/// The rest of its text would then be compiled with more rights.
#[test]
fn library_lets_base_close_files_for_it() {
    for closes in ["c8;", "c8;c8;"] {
        for open in ["lib", "data", ""] {
            let mut seed = Seed::new();
            let write = seed.stored("n500,0,0;");
            seed.define(8, "z;e;").run(format!("g{BORDER};"));
            seed.open_code("lib");
            seed.define(9, format!("{closes}e;"));
            // While the file is open, with data on top, or after it was closed.
            match open {
                "lib" => {}
                "data" => _ = seed.open_data("data"),
                _ => _ = seed.run("z;"),
            }
            seed.run(format!("c9;d20;a{write};c20;"));
            run(&seed).fails("layer 2 tried to close a file, only base may");
        }
    }
}

/// Library 3 uses a word of library 2 to get rid of its own code file.
#[test]
fn two_libraries_close_a_file_together() {
    let mut seed = Seed::new();
    seed.define(1, "e;")
        .define(8, "z;e;")
        .run(format!("g{BORDER};"));
    library(&mut seed, &[(9, "c8;e;")]);
    seed.open_code("lib");
    seed.define(10, "c9;e;").run("c10;x1;");
    run(&seed).fails("layer 3 tried to close a file, only base may");
}

/// Moves the border down to write below it, or up to take cells from others.
#[test]
fn library_moves_the_border() {
    for border in [0, BORDER, BORDER + 1] {
        for close in ["", "z;"] {
            let mut seed = victims();
            seed.open_code("lib");
            seed.define(9, format!("g{border};n0,0,0;e;"))
                .run(format!("{close}c9;"));
            run(&seed).fails("layer 2 tried to move the border, only base may");
        }
    }
}

/// Lets base's own append routine write code that then runs without the layer.
#[test]
fn library_lets_base_append_code_for_it() {
    let mut seed = Seed::new();
    let write = seed.stored("n500,0,0;");
    seed.define(3, format!("a{write};e;"))
        .run(format!("g{BORDER};"));
    library(&mut seed, &[(9, "c3;e;")]);
    seed.run("d8;c9;c8;");
    run(&seed).fails("this memory belongs to base (500)");
}

/// Replaces a routine that is not locked yet. That is allowed, but the new code
/// has the layer of the library, whoever calls it.
#[test]
fn library_replaces_the_locking_routine() {
    let mut seed = victims();
    library(&mut seed, &[(3, "x1;e;")]);
    seed.define(10, "c3;e;").run("c10;");
    is_not_yours(&seed, 1);
}
