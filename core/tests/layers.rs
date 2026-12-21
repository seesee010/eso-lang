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
fn data_and_missing_files_get_no_layer() {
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
fn without_a_code_file_only_the_instruction_counts() {
    // Main is closed. An open data file changes nothing.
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
fn j_into_a_lower_layer_matters_only_when_taken() {
    let mut seed = Seed::new();
    seed.define(1, format!("l5;o{B};e;"))
        .run(format!("g{BORDER};"));
    library(&mut seed, &[(9, format!("j0,5;o{A};e;").as_str())]);
    seed.run("c9;e;");
    run(&seed).prints("A");
}
