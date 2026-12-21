//! Black-box tests of the eso core, written against README.md.
//!
//! | File          | Part of the contract                                       |
//! |---------------|------------------------------------------------------------|
//! | `core.rs`     | "Instructions" one by one, "Failing", the command line     |
//! | `seed.rs`     | "Seed text": good and broken seeds, unknown operators      |
//! | `limits.rs`   | "World" and all numbers in "Failing", at and past the edge |
//! | `layers.rs`   | "Layers": boot phase, stamps, owners, locks, the border    |
//! | `attacks.rs`  | "Layers" again, from the view of a hostile library         |
//! | `adder.rs`    | everything together: 32-bit addition made of NANDs         |
//! | `common/`     | runs the binary in a temporary folder, writes seeds        |

#[allow(dead_code, reason = "every test file uses another part of it")]
mod common;

use common::{
    A, B, BORDER, C, FREE, ONE, Seed, World, ZERO, finish, run, run_text, stderr_and_code,
};
use std::process::Stdio;

// n

#[test]
fn n_is_nand() {
    let mut seed = Seed::new();
    for (a, b) in [(ZERO, ZERO), (ZERO, ONE), (ONE, ZERO), (ONE, ONE)] {
        let cell = seed.fresh(1);
        seed.run(format!("n{cell},{a},{b};")).show(cell);
    }
    run(&seed).prints("1110");
}

#[test]
fn n_overwrites_and_reads_before_it_writes() {
    let mut seed = Seed::new();
    for _ in 0..3 {
        seed.run(format!("n{FREE},{FREE},{FREE};")).show(FREE);
    }
    run(&seed).prints("101");
}

// j and l

#[test]
fn j_jumps_only_if_the_cell_is_set() {
    let mut seed = Seed::new();
    seed.run(format!("j{ZERO},1;o{A};l1;o{B};j{ONE},2;o{C};l2;o{A};"));
    run(&seed).prints("ABA");
}

#[test]
fn j_goes_back_and_ends_a_loop() {
    let mut seed = Seed::new();
    // Two cells: the first run sets one, the second run the other.
    let (first, second) = (FREE, FREE + 1);
    seed.run(format!(
        "l0;o{A};j{second},1;n{second},{first},{first};n{second},{second},{second};\
         n{first},0,0;j{ONE},0;l1;o{B};"
    ));
    run(&seed).prints("AAAB");
}

#[test]
fn j_to_an_unknown_label_fails_only_when_taken() {
    let mut seed = Seed::new();
    seed.run(format!("j{ZERO},9;o{A};j{ONE},9;o{B};"));
    run(&seed).prints_and_fails("A", "no such label (9)");
}

#[test]
fn j_works_between_seed_and_appended_code() {
    let mut seed = Seed::new();
    seed.append(format!("l5;o{A};j{ONE},6;"))
        .run(format!("j{ONE},5;o{C};l6;o{B};e;"));
    run(&seed).prints("AB");
}

#[test]
fn j_reaches_a_label_that_was_appended_later() {
    let mut seed = Seed::new();
    seed.define(1, format!("j{ONE},5;o{C};"))
        .append(format!("l5;o{A};e;"))
        .run("c1;e;");
    run(&seed).prints("A");
}

#[test]
fn l_twice_in_the_seed_fails() {
    run_text("l7;e;l7;").fails("label already exists (7)");
}

#[test]
fn l_twice_by_append_fails() {
    let mut seed = Seed::new();
    seed.append("l7;")
        .run(format!("o{A};"))
        .append("l7;")
        .run("e;");
    run(&seed).prints_and_fails("A", "label already exists (7)");
}

#[test]
fn l_appended_after_the_same_label_in_the_seed_fails() {
    let mut seed = Seed::new();
    seed.append("l7;").run("e;l7;");
    run(&seed).fails("label already exists (7)");
}

// r and w

#[test]
fn r_reads_through_a_pointer() {
    let mut seed = Seed::new();
    for source in [ONE, ZERO] {
        let pointer = seed.pointer(source);
        seed.run(format!("r{FREE},{pointer};")).show(FREE);
    }
    run(&seed).prints("10");
}

#[test]
fn w_writes_through_a_pointer() {
    let mut seed = Seed::new();
    let pointer = seed.pointer(FREE);
    for source in [ONE, ZERO] {
        seed.run(format!("w{pointer},{source};")).show(FREE);
    }
    run(&seed).prints("10");
}

// i

#[test]
fn i_reads_bytes_and_reports_the_end_again_and_again() {
    let mut seed = Seed::new();
    for _ in 0..5 {
        seed.run(format!("i{FREE};o{FREE};")).show(FREE + 8);
    }
    let world = World::new();
    world
        .run_main(&seed, &[0, 255])
        .prints([0, b'0', 255, b'0', 0, b'1', 0, b'1', 0, b'1']);
}

#[test]
fn i_of_an_empty_file_has_ended_at_once() {
    let mut seed = Seed::new();
    seed.run(format!("i{FREE};o{FREE};")).show(FREE + 8);
    run(&seed).prints(b"\x001");
}

#[test]
fn i_keeps_every_byte_value() {
    let all: Vec<u8> = (0..=255).collect();
    let mut seed = Seed::new();
    seed.run(format!("l1;i{FREE};j{},2;o{FREE};j{ONE},1;l2;e;", FREE + 8));
    World::new().run_main(&seed, &all).prints(&all);
}

#[test]
fn i_reads_the_top_file_and_goes_on_below_after_z() {
    let world = World::new();
    world.file("data", "xy");
    let mut seed = Seed::new();
    let read = format!("i{FREE};o{FREE};");
    seed.run(&read);
    seed.open_data("data");
    seed.run(&read).run("z;").run(&read);
    world.run_main(&seed, b"12").prints("1x2");
}

#[test]
fn i_does_not_fall_through_to_the_file_below() {
    let world = World::new();
    world.file("empty", "");
    let mut seed = Seed::new();
    seed.open_data("empty");
    seed.run(format!("i{FREE};o{FREE};")).show(FREE + 8);
    world.run_main(&seed, b"12").prints(b"\x001");
}

#[test]
fn i_without_an_open_file_counts_as_ended() {
    let mut seed = Seed::new();
    seed.run(format!("i{FREE};z;"));
    for _ in 0..2 {
        seed.run(format!("i{FREE};o{FREE};")).show(FREE + 8);
    }
    World::new().run_main(&seed, b"zz").prints(b"\x001\x001");
}

#[test]
fn i_fails_when_the_file_can_not_be_read() {
    let Some(name) = common::unreadable() else {
        return;
    };
    let mut seed = Seed::new();
    seed.open_data(name);
    seed.run(format!("i{FREE};e;"));
    run(&seed).fails("can not read a file (0)");

    let mut seed = Seed::after_boot();
    seed.open_code(name);
    seed.run(format!("i{FREE};e;"));
    run(&seed).fails("can not read a file (2)");

    let world = World::new();
    world.file("base.seed", format!("i{FREE};"));
    world
        .run_arguments(&["base.seed", name])
        .fails("can not read a file (1)");
}

// o

#[test]
fn o_writes_every_byte_value() {
    let mut seed = Seed::new();
    let mut all = Vec::new();
    for byte in 0..=255_u8 {
        let at = seed.fresh(8);
        seed.number(at, u32::from(byte), 8).run(format!("o{at};"));
        all.push(byte);
    }
    run(&seed).prints(all);
}

#[test]
fn o_output_comes_out_before_the_error() {
    let mut seed = Seed::new();
    seed.run(format!("o{A};o{B};c3;"));
    run(&seed).prints_and_fails("AB", "is not defined (3)");
}

#[test]
fn o_fails_when_the_reader_is_gone() {
    let world = World::new();
    let mut seed = Seed::new();
    seed.run(format!("l1;o{A};j{ONE},1;"));
    world.file("base.seed", seed.text()).file("main.eso", "");
    let mut child = world
        .command()
        .args(["base.seed", "main.eso"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    assert_eq!(
        stderr_and_code(&mut child),
        ("error: can not write (0)\n".into(), Some(1))
    );
}

/// The output is so small that only the last flush can notice the problem.
#[cfg(target_os = "linux")]
#[test]
fn o_fails_when_the_last_flush_fails() {
    let mut zero = Seed::new();
    zero.run(format!("o{A};q{FREE};"));
    let mut end = Seed::new();
    end.run(format!("o{A};e;"));
    for seed in [zero, end] {
        let world = World::new();
        world.file("base.seed", seed.text()).file("main.eso", "");
        let full = std::fs::File::options()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let mut child = world
            .command()
            .args(["base.seed", "main.eso"])
            .stdout(full)
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        assert_eq!(
            stderr_and_code(&mut child),
            ("error: can not write (0)\n".into(), Some(1))
        );
    }
}
