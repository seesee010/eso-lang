-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 9, C: what the lines without `#` become. Their code is kept instead of
-- run, and so is the code of every definition with a block. At the end of the
-- program all of it is written as C. The design document puts this level into
-- base.eso, but eso can not make decisions or texts at runtime yet.

const KEEP_BITS = 14
cells kept_code (128 * 16384)
cells next_kept_code 32
text too_much_program "this program needs too much code"
-- Two more letters for entries, which mark where a piece of code begins.
const DEFINITION_ROW = 'D'      -- the code of the definition in the first operand
const PROGRAM_ROW = 'P'         -- the code of a statement of the program
cells has_program

cells keep_entry 128
proc keep_one {
  cells index 32
  cells at 32
  take_entry index next_kept_code KEEP_BITS too_much_program
  field_at at kept_code 7 KEEP_BITS index 0
  store_all at keep_entry 128 7
}

-- Keeps the code from `code_begin` on, behind a mark that is in `keep_entry`.
proc keep_code {
  cells index 32
  call keep_one
  copy index code_begin 32
  loop {
    cells at 32
    cells stop
    is_same stop index next_code 32
    leave stop
    field_at at code 7 CODE_BITS index 0
    load_all keep_entry at 128 7
    call keep_one
    step index 0 32 stop
  }
}
proc keep_definition {
  assign keep_entry DEFINITION_ROW 8
  copy keep_entry.8 definition 32
  call keep_code
}

proc program_statement {
  cells after 32
  clear now
  assign give_way NOWHERE 2
  assign uses 0 USE_BITS
  call parse_statement
  copy after token_at 32
  call translate
  assign keep_entry PROGRAM_ROW 8
  call keep_code
  copy next_code code_begin 32
  set has_program
  assign next_tree 1 32
  call make_room
  return_to after
}

-- Writing. Numbers are printed with `print_number`, which empties `print_me`.
macro say_number n { copy print_me n 32; call print_number }
text out_head "#include \"eso_rt.h\"\n\nvoid show_int(uint32_t at) {\n  (void)printf(\"%ld\\n\", (long)eso_get_int(at));\n}\n\nvoid show_bit(uint32_t at) {\n  (void)printf(\"%u\\n\", eso_get_bit(at));\n}\n\nvoid too_deep(void) {\n  (void)fflush(stdout);\n  (void)fputs(\"error: this calls itself too deeply\\n\", stderr);\n  exit(1);\n}\n\n"
text out_function "void f"
text out_open "(void) {\n"
text out_close "}\n\n"
-- The cell 1 holds 1 in the seed, and jumps that always happen use it.
text out_main "int main(void) {\n  m[1] = 1;\n"
text out_end "  eso_end(0);\n}\n"
text out_cell "  m["
text out_gets "] = "
text out_nand "!(m["
text out_and "] & m["
text out_nand_end "]);\n"
text out_from "m["
text out_from_end "];\n"
text out_number_end ";\n"
text out_jump "  if (m["
text out_goto "]) goto L"
text out_label "L"
text out_label_end ":;\n"
text out_call "  f"
text out_call_end "();\n"
text out_show_int "  show_int("
text out_show_bit "  show_bit("
text out_show_end ");\n"
text out_too_deep "  too_deep();\n"
text out_pointer "m[addr("
text out_store "  m[addr("
text out_paren ")"
text out_putchar "  (void)putchar(byte("
text out_putchar_end "));\n"
text out_pointer_end ")]"
text out_stack "  eso_set("
text out_stack_end ", 32, "
text out_zero "0"
text out_one "1"

cells out_entry 128
cells out_letter 8

-- C warns about labels that no jump uses, so only those are written. Labels
-- have 16 bits.
cells used_labels 65536
macro point_to_label at label { assign at used_labels 32; copy at label 16 }
proc find_used_labels {
  cells index 32
  assign index 0 32
  loop {
    cells at 32
    cells stop
    cells is
    is_same stop index next_kept_code 32
    leave stop
    field_at at kept_code 7 KEEP_BITS index 0
    load_all out_entry at 128 7
    is_value is out_entry 'j' 8
    if is {
      point_to_label at out_entry.40
      store at one
    }
    step index 0 32 stop
  }
}

-- A row of cells is written one cell after the other, like `append_entry` does.
proc write_row {
  cells is_nand
  cells is_copy
  is_value is_nand out_letter NAND_ROW 8
  is_value is_copy out_letter COPY_ROW 8
  loop {
    cells stop
    is_zero stop out_entry.104 8
    leave stop
    say out_cell
    say_number out_entry.8
    say out_gets
    if is_nand {
      say out_nand
      say_number out_entry.40
      say out_and
      say_number out_entry.72
      say out_nand_end
    } else {
      if is_copy {
        say out_from
        say_number out_entry.40
        say out_from_end
      } else {
        if out_entry.40 { say out_one } else { say out_zero }
        say out_number_end
        repeat i 31 { copy out_entry.(40 + i) out_entry.(41 + i) 1 }
        clear out_entry.71
      }
    }
    if is_copy { step out_entry.40 0 32 stop }
    if is_nand {
      step out_entry.40 0 32 stop
      step out_entry.72 0 32 stop
    }
    step out_entry.8 0 32 stop
    step_back out_entry.104 0 8
  }
}

proc write_entry {
  cells is
  cells is_row
  copy out_letter out_entry 8
  is_value is_row out_letter NAND_ROW 8
  is_value is out_letter COPY_ROW 8
  or is_row is_row is
  is_value is out_letter NUMBER_ROW 8
  or is_row is_row is
  if is_row { call write_row }
  is_value is out_letter 'j' 8
  if is {
    say out_jump
    say_number out_entry.8
    say out_goto
    say_number out_entry.40
    say out_number_end
  }
  is_value is out_letter 'l' 8
  if is {
    cells at 32
    point_to_label at out_entry.8
    load is at
  }
  if is {
    say out_label
    say_number out_entry.8
    say out_label_end
  }
  is_value is out_letter 'c' 8
  if is {
    cells shown_at 32 = shown
    cells is_int
    cells is_bit
    cells is_deep
    is_value is_int out_entry.8 PRINT_INT 32
    is_value is_bit out_entry.8 PRINT_BIT 32
    is_value is_deep out_entry.8 TOO_DEEP 32
    if is_int { say out_show_int }
    if is_bit { say out_show_bit }
    if is_deep { say out_too_deep }
    or is is_int is_bit
    if is {
      say_number shown_at
      say out_show_end
    }
    or is is is_deep
    if is { } else {
      say out_call
      say_number out_entry.8
      say out_call_end
    }
  }
  is_value is out_letter 'r' 8
  if is {
    say out_cell
    say_number out_entry.8
    say out_gets
    say out_pointer
    say_number out_entry.40
    say out_pointer_end
    say out_number_end
  }
  is_value is out_letter 'o' 8
  if is {
    say out_putchar
    say_number out_entry.8
    say out_putchar_end
  }
  is_value is out_letter 'w' 8
  if is {
    say out_store
    say_number out_entry.8
    say out_paren
    say out_gets
    say out_from
    say_number out_entry.40
    say out_from_end
  }
  is_value is out_letter 'e' 8
  if is { say out_close }
}

-- Goes through what is kept, and writes the pieces that `out_wanted` marks.
cells out_wanted 8
proc write_kept {
  cells index 32
  cells is_in
  assign index 0 32
  clear is_in
  loop {
    cells at 32
    cells stop
    cells is
    is_same stop index next_kept_code 32
    leave stop
    field_at at kept_code 7 KEEP_BITS index 0
    load_all out_entry at 128 7
    is_value is out_entry DEFINITION_ROW 8
    if is {
      is_value is_in out_wanted DEFINITION_ROW 8
      if is_in {
        say out_function
        say_number out_entry.8
        say out_open
      }
    } else {
      is_value is out_entry PROGRAM_ROW 8
      if is { is_value is_in out_wanted PROGRAM_ROW 8 } else {
        if is_in { call write_entry }
      }
    }
    step index 0 32 stop
  }
}

proc write_c {
  if has_program {
    say out_head
    call find_used_labels
    assign out_wanted DEFINITION_ROW 8
    call write_kept
    cells pointer_at 32 = stack_pointer
    cells stack_at 32 = STACK_AT
    say out_main
    say out_stack
    say_number pointer_at
    say out_stack_end
    say_number stack_at
    say out_show_end
    assign out_wanted PROGRAM_ROW 8
    call write_kept
    say out_end
  }
}
