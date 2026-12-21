// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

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

use common::{A, B, BORDER, C, FREE, ONE, Seed, World, ZERO};
use std::process::Stdio;

// n

#[test]
fn n_is_nand() {
    let mut seed = Seed::new();
    for (a, b) in [(ZERO, ZERO), (ZERO, ONE), (ONE, ZERO), (ONE, ONE)] {
        let cell = seed.fresh(1);
        seed.run(format!("n{cell},{a},{b};")).show(cell);
    }
    common::run(&seed).prints("1110");
}

#[test]
fn n_overwrites_and_reads_before_it_writes() {
    let mut seed = Seed::new();
    for _ in 0..3 {
        seed.run(format!("n{FREE},{FREE},{FREE};")).show(FREE);
    }
    common::run(&seed).prints("101");
}

// j and l

#[test]
fn j_jumps_only_if_the_cell_is_set() {
    let mut seed = Seed::new();
    seed.run(format!("j{ZERO},1;o{A};l1;o{B};j{ONE},2;o{C};l2;o{A};"));
    common::run(&seed).prints("ABA");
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
    common::run(&seed).prints("AAAB");
}

#[test]
fn j_to_an_unknown_label_fails_only_when_taken() {
    let mut seed = Seed::new();
    seed.run(format!("j{ZERO},9;o{A};j{ONE},9;o{B};"));
    common::run(&seed).prints_and_fails("A", "no such label (9)");
}

#[test]
fn j_works_between_seed_and_appended_code() {
    let mut seed = Seed::new();
    seed.append(format!("l5;o{A};j{ONE},6;"))
        .run(format!("j{ONE},5;o{C};l6;o{B};e;"));
    common::run(&seed).prints("AB");
}

#[test]
fn j_reaches_a_label_that_was_appended_later() {
    let mut seed = Seed::new();
    seed.define(1, format!("j{ONE},5;o{C};"))
        .append(format!("l5;o{A};e;"))
        .run("c1;e;");
    common::run(&seed).prints("A");
}

#[test]
fn l_twice_in_the_seed_fails() {
    common::run_text("l7;e;l7;").fails("label already exists (7)");
}

#[test]
fn l_twice_by_append_fails() {
    let mut seed = Seed::new();
    seed.append("l7;")
        .run(format!("o{A};"))
        .append("l7;")
        .run("e;");
    common::run(&seed).prints_and_fails("A", "label already exists (7)");
}

#[test]
fn l_appended_after_the_same_label_in_the_seed_fails() {
    let mut seed = Seed::new();
    seed.append("l7;").run("e;l7;");
    common::run(&seed).fails("label already exists (7)");
}

// r and w

#[test]
fn r_reads_through_a_pointer() {
    let mut seed = Seed::new();
    for source in [ONE, ZERO] {
        let pointer = seed.pointer(source);
        seed.run(format!("r{FREE},{pointer};")).show(FREE);
    }
    common::run(&seed).prints("10");
}

#[test]
fn w_writes_through_a_pointer() {
    let mut seed = Seed::new();
    let pointer = seed.pointer(FREE);
    for source in [ONE, ZERO] {
        seed.run(format!("w{pointer},{source};")).show(FREE);
    }
    common::run(&seed).prints("10");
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
    common::run(&seed).prints(b"\x001");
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
    common::run(&seed).fails("can not read a file (0)");

    let mut seed = Seed::after_boot();
    seed.open_code(name);
    seed.run(format!("i{FREE};e;"));
    common::run(&seed).fails("can not read a file (2)");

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
    common::run(&seed).prints(all);
}

#[test]
fn o_output_comes_out_before_the_error() {
    let mut seed = Seed::new();
    seed.run(format!("o{A};o{B};c3;"));
    common::run(&seed).prints_and_fails("AB", "is not defined (3)");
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
        common::stderr_and_code(&mut child),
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
    // Two errors: the one that stopped the program counts.
    let mut both = Seed::new();
    both.run(format!("o{A};c3;"));
    for (seed, message) in [
        (zero, "can not write (0)"),
        (end, "can not write (0)"),
        (both, "is not defined (3)"),
    ] {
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
            common::stderr_and_code(&mut child),
            (format!("error: {message}\n"), Some(1))
        );
    }
}

// f and z

#[test]
fn f_opens_a_file_and_says_so() {
    let world = World::new();
    world.file("some file.txt", "hello");
    let mut seed = Seed::new();
    let worked = seed.open_data("some file.txt");
    seed.show(worked).run(format!("i{FREE};o{FREE};"));
    world.run(&seed).prints("1h");
}

#[test]
fn f_gives_0_for_what_it_can_not_open_and_leaves_the_files_alone() {
    let world = World::new();
    world.folder("folder").file("file", "");
    let mut seed = Seed::new();
    for name in ["missing", "folder", "", "file/below", "missing/below", "."] {
        for is_code in [false, true] {
            // The answer has to be written, not just left at 0.
            let answer = seed.fresh(1);
            let at = seed.fresh(800);
            seed.bytes(at, name.as_bytes()).run(format!(
                "n{answer},0,0;f{at},{answer},{};",
                u32::from(is_code)
            ));
            seed.show(answer);
        }
    }
    seed.run(format!("i{FREE};o{FREE};"));
    world.run_main(&seed, b"M").prints("000000000000M");
}

#[cfg(unix)]
#[test]
fn f_gives_0_without_permission() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::new();
    world.file("secret", "x");
    let path = world.path().join("secret");
    std::fs::set_permissions(&path, PermissionsExt::from_mode(0o000)).unwrap();
    if std::fs::File::open(&path).is_ok() {
        return; // root may read everything
    }
    let mut seed = Seed::new();
    let worked = seed.open_data("secret");
    seed.show(worked);
    world.run(&seed).prints("0");
}

/// Not every file system takes such a name, so the test asks first.
#[cfg(unix)]
#[test]
fn f_takes_names_as_raw_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let name = b"\xff\xfe \x01";
    let world = World::new();
    let path = world.path().join(std::ffi::OsStr::from_bytes(name));
    if std::fs::write(path, "r").is_err() {
        return;
    }
    let mut seed = Seed::new();
    seed.open_data(name);
    seed.run(format!("i{FREE};o{FREE};"));
    world.run(&seed).prints("r");
}

#[test]
fn f_looks_in_the_working_directory_and_not_next_to_the_seed() {
    let world = World::new();
    let mut seed = Seed::new();
    seed.open_data("data");
    seed.run(format!("i{FREE};o{FREE};"));
    world.folder("other").folder("work");
    world.file("other/base.seed", seed.text());
    world.file("other/main.eso", "").file("other/data", "wrong");
    world.file("work/data", "right");
    let mut command = world.command();
    command
        .current_dir(world.path().join("work"))
        .args(["../other/base.seed", "../other/main.eso"]);
    common::finish(&mut command).prints("r");
}

#[test]
fn f_opens_the_same_file_twice_from_the_start() {
    let world = World::new();
    world.file("data", "12");
    let mut seed = Seed::new();
    let read = format!("i{FREE};o{FREE};");
    seed.open_data("data");
    seed.run(&read);
    seed.open_data("data");
    seed.run(&read).run("z;").run(&read);
    world.run(&seed).prints("112");
}

/// If `m[d]` was written first, the 1 for "worked" would turn data into code.
#[test]
fn f_reads_s_before_it_writes_d_when_both_are_the_same_cell() {
    let world = World::new();
    world.file("file", "");
    for (before, layer) in [("", 1), ("n2000,0,0;", 2)] {
        let mut seed = Seed::after_boot();
        let name = seed.fresh(40);
        seed.bytes(name, b"file")
            .run(before)
            .run(format!("f{name},{FREE},{FREE};"))
            .show(FREE)
            .define(1, "z;")
            .run("c1;e;");
        world.run(&seed).prints_and_fails(
            "1",
            &format!("layer {layer} tried to close a file, only base may"),
        );
    }
}

#[test]
fn z_closes_main_too_and_then_has_nothing_to_close() {
    let mut seed = Seed::new();
    seed.run(format!("z;o{A};z;"));
    common::run(&seed).prints_and_fails("A", "there is no file to close");
}

// q and e

#[test]
fn q_exits_with_the_code_and_writes_the_output_first() {
    for code in [0, 1, 2, 128, 255] {
        let mut seed = Seed::new();
        seed.number(FREE, code, 8)
            .run(format!("o{A};q{FREE};o{B};"));
        common::run(&seed).exits(i32::try_from(code).unwrap(), "A", "");
    }
}

#[test]
fn q_uses_8_cells_only() {
    let mut seed = Seed::new();
    seed.number(FREE, 0x107, 9).run(format!("q{FREE};"));
    common::run(&seed).exits(7, "", "");
}

#[test]
fn q_works_inside_a_call() {
    let mut seed = Seed::new();
    seed.number(FREE, 3, 8)
        .define(1, format!("q{FREE};e;"))
        .run(format!("c1;o{A};e;"));
    common::run(&seed).exits(3, "", "");
}

#[test]
fn e_without_a_caller_is_done() {
    let mut seed = Seed::new();
    seed.run(format!("o{A};e;o{B};"));
    common::run(&seed).prints("A");
}

#[test]
fn e_returns_behind_the_call() {
    let mut seed = Seed::new();
    seed.define(1, format!("o{A};c2;o{A};e;"))
        .define(2, format!("o{B};e;"))
        .run(format!("c1;o{C};c2;e;"));
    common::run(&seed).prints("ABACB");
}

#[test]
fn running_past_the_last_instruction_is_done() {
    let mut seed = Seed::new();
    seed.run(format!("o{A};"));
    common::run(&seed).prints("A");
}

#[test]
fn running_past_the_last_instruction_inside_a_call_is_done_too() {
    let mut seed = Seed::new();
    seed.define(1, format!("o{A};")).run(format!("c1;o{B};e;"));
    common::run(&seed).prints("A");
}

// a, d and c

#[test]
fn a_puts_code_behind_the_seed() {
    let mut seed = Seed::new();
    seed.append(format!("o{B};")).run(format!("o{A};"));
    common::run(&seed).prints("AB");
}

#[test]
fn a_copies_the_instruction() {
    let mut seed = Seed::new();
    let at = seed.fresh(104);
    let pointer = seed.store(at, &format!("o{A};")).pointer(at);
    // Afterwards the cells turn into something else.
    seed.run(format!("a{pointer};n{at},{at},{at};n{},0,0;", at + 40));
    common::run(&seed).prints("A");
}

#[test]
fn a_ignores_operands_that_the_instruction_does_not_have() {
    let mut seed = Seed::new();
    seed.append(format!("o{A},4294967295,4294967295;"))
        .append("e4294967295,1,2;");
    common::run(&seed).prints("A");
}

#[test]
fn a_takes_operands_up_to_32_bits() {
    let mut seed = Seed::new();
    seed.append("c4294967295;");
    common::run(&seed).fails("is not defined (4294967295)");
}

#[test]
fn a_and_d_work_from_appended_code() {
    let mut seed = Seed::new();
    let print = seed.stored(&format!("o{A};"));
    let end = seed.stored("e;");
    seed.define(1, format!("d2;a{print};a{end};e;"))
        .run("c1;c2;c2;e;");
    common::run(&seed).prints("AA");
}

#[test]
fn every_instruction_works_when_appended() {
    let world = World::new();
    world.file("data", "x");
    let mut seed = Seed::new();
    let name = seed.fresh(40);
    seed.bytes(name, b"data").number(FREE + 50, 9, 8);
    let to = seed.pointer(FREE + 30);
    let print = seed.stored(&format!("o{B};"));
    let end = seed.stored("e;");
    let (byte, copy) = (FREE + 10, FREE + 40);
    seed.define(1, format!("n{FREE},0,0;j{FREE},1;o{C};l1;"))
        .append(format!("w{to},{FREE};r{copy},{to};j{copy},2;o{C};l2;"))
        .append(format!("f{name},{FREE},0;i{byte};o{byte};z;"))
        .append(format!("d2;a{print};a{end};x2;g{BORDER};c2;e;"))
        .run(format!("c1;i{byte};o{byte};"))
        .define(3, format!("q{};", FREE + 50))
        .run("c3;e;");
    world.run_main(&seed, b"m").exits(9, "xBm", "");
}

#[test]
fn d_without_code_behind_it_is_an_empty_definition() {
    let mut seed = Seed::new();
    seed.run(format!("d1;c1;o{A};"));
    common::run(&seed).prints("");
}

#[test]
fn d_can_give_two_names_to_the_same_code() {
    let mut seed = Seed::new();
    seed.run("d1;")
        .define(2, format!("o{A};e;"))
        .run("c1;c2;e;");
    common::run(&seed).prints("AA");
}

#[test]
fn d_again_replaces_an_unlocked_definition() {
    let mut seed = Seed::new();
    seed.define(1, format!("o{A};e;"))
        .define(2, "c1;e;")
        .run("c2;")
        .define(1, format!("o{B};e;"))
        .run("c2;c1;e;");
    common::run(&seed).prints("ABB");
}

#[test]
fn c_of_an_unused_definition_fails() {
    common::run_text("c5;").fails("is not defined (5)");
}

// x

#[test]
fn x_locks_a_definition_that_can_still_be_called() {
    let mut seed = Seed::new();
    seed.define(1, format!("o{A};e;")).run("x1;c1;d1;");
    common::run(&seed).prints_and_fails("A", "can not change (1)");
}

#[test]
fn x_twice_is_no_error() {
    let mut seed = Seed::new();
    seed.define(1, format!("o{A};e;")).run("x1;x1;c1;e;");
    common::run(&seed).prints("A");
}

#[test]
fn x_locks_only_the_definition_it_names() {
    let mut seed = Seed::new();
    seed.run("d1;d2;d3;x2;d1;d3;d2;");
    common::run(&seed).fails("can not change (2)");
}

#[test]
fn x_of_an_unused_definition_fails() {
    common::run_text("x5;").fails("nothing to lock (5)");
}

// The command line

#[test]
fn wrong_number_of_arguments_shows_the_usage() {
    let world = World::new();
    world.file("a", "").file("b", "").file("c", "");
    for arguments in [&[][..], &["a"], &["a", "b", "c"]] {
        world
            .run_arguments(arguments)
            .exits(2, "", "usage: eso-core base.seed main.eso\n");
    }
}

#[test]
fn a_missing_base_or_program_is_named() {
    let world = World::new();
    world.file("base.seed", "").file("main.eso", "");
    world
        .run_arguments(&["no/base", "main.eso"])
        .fails("can not open base (no/base)");
    world
        .run_arguments(&["base.seed", "no main"])
        .fails("can not open program (no main)");
}

#[test]
fn a_folder_is_no_base_and_no_program() {
    let world = World::new();
    world.file("base.seed", "").file("main.eso", "").folder("x");
    world
        .run_arguments(&["x", "main.eso"])
        .fails("can not open base (x)");
    world
        .run_arguments(&["base.seed", "x"])
        .fails("can not open program (x)");
}
