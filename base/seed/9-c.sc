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
-- More letters for entries. The first three mark where a piece of code begins.
const DEFINITION_ROW = 'D'      -- the code of the definition in the first operand
const PROGRAM_ROW = 'P'         -- the code of a statement of the program
const C_ROW = 'X'               -- a definition in C
const HEADER_ROW = 'H'          -- a header for C, no code belongs to it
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
cells has_c
proc keep_c {
  set has_c
  assign keep_entry C_ROW 8
  copy keep_entry.8 definition 32
  call keep_code
}

-- `!c< "fcntl.h"`, where `!c<` is the current token. The text already has the
-- quotes that C wants.
proc include_header {
  cells is
  cells is_empty
  call next_token
  is_value is token TEXT 3
  is_token is_empty w_no_header
  not is_empty is_empty
  and is is is_empty
  if is { } else { fail_here t_c_header }
  assign keep_entry HEADER_ROW 8
  copy keep_entry.8 token_word 32
  call keep_one
  call next_token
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
text out_first "#include \"eso_rt.h\"\n"
text out_include "#include "
text out_head "\nvoid show_int(uint32_t at) {\n  (void)printf(\"%ld\\n\", (long)eso_get_int(at));\n}\n\nvoid show_bit(uint32_t at) {\n  (void)printf(\"%u\\n\", eso_get_bit(at));\n}\n\nvoid too_deep(void) {\n  (void)fflush(stdout);\n  (void)fputs(\"error: this calls itself too deeply\\n\", stderr);\n  exit(1);\n}\n\n"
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

-- Definitions in C. Each one is two functions: one with the C from eso, which also
-- keeps the result, and one that gets the values for it and looks like that of a
-- block in eso. The first ones come last, because `#line` counts for all that
-- follows, so they are declared before.
const SHAPE = 'S'
const BODY_OF_C = 'B'
const FREE_CELLS = user + USER_SIZE
text out_c_types "typedef unsigned c_bit;\ntypedef eso_str c_str;\n\n"
text out_c_texts "  eso_next_text = "
text out_c_static "static int eso_c"
text out_c_const "const "
text out_c_int "int32_t "
text out_c_bit "c_bit "
text out_c_str "c_str "
text out_c_comma ", "
text out_c_none_at_all "void"
text out_c_shape_end ");\n"
text out_c_open ") {\n"
text out_c_use "  (void)eso_h"
text out_c_line "#line "
text out_c_program " \"program.eso\"\n"
text out_c_return "  return 0;\n}\n"
text out_c_value "  "
text out_c_get_int " = eso_get_int("
text out_c_get_bit " = eso_get_bit("
text out_c_get_str " = eso_get_str("
text out_c_new_int "  int32_t eso_r = 0;\n"
text out_c_new_bit "  c_bit eso_r = 0;\n"
text out_c_new_str "  c_str eso_r = {\"\", 0};\n"
text out_c_if "  if (eso_c"
text out_c_drop "  (void)eso_c"
text out_c_with "("
text out_c_else ")) eso_nothing("
text out_c_set_int "  eso_set_int("
text out_c_set_bit "  eso_set_bit("
text out_c_set_str "  eso_set_str("
text out_c_set_end ", eso_r);\n"
text out_c_free "  eso_free_str(eso_h"

-- Goes to the next hole of the function that begins at `c_row`. Behind the last one,
-- `out_entry` is the C_CALL of the function.
cells c_row 32
cells c_index 32
cells gives_value
macro next_hole is_end {
  cells at 32
  cells over
  step c_index 0 32 over
  field_at at kept_code 7 KEEP_BITS c_index 0
  load_all out_entry at 128 7
  is_value is_end out_entry C_CALL 8
}
-- Says one of three texts, for an <int>, a <bit> or a <str>.
macro say_for_type type for_int for_bit for_str {
  cells is
  is_same is type int_type 32
  if is { say for_int }
  is_same is type bit_type 32
  if is { say for_bit }
  is_same is type str_type 32
  if is { say for_str }
}

proc write_c_shape {
  cells any
  say out_c_static
  say_number out_entry.8
  say out_c_with
  copy c_index c_row 32
  clear any
  loop {
    cells is_end
    next_hole is_end
    leave is_end
    if any { say out_c_comma }
    set any
    say out_c_const
    say_for_type out_entry.72 out_c_int out_c_bit out_c_str
    say out_c_hole
    say_number out_entry.8
  }
  if any { } else { say out_c_none_at_all }
}

proc write_c_body {
  cells names_at 32
  output newline
  call write_c_shape
  say out_c_open
  copy c_index c_row 32
  loop {
    cells is_end
    next_hole is_end
    leave is_end
    say out_c_use
    say_number out_entry.8
    say out_number_end
  }
  say_for_type out_entry.72 out_c_new_int out_c_new_bit out_c_new_str
  get_meaning c_begin 32 out_entry.8 BODY
  field_at names_at meanings 9 MEANING_BITS out_entry.8 8
  load_all c_names names_at 256 8
  say out_c_line
  copy position c_begin 32
  call find_line
  call print_number
  say out_c_program
  set c_is_written
  call pass_block
  output newline
  call look_for_value
  if gives_value {
    say_for_type out_entry.72 out_c_set_int out_c_set_bit out_c_set_str
    say_number out_entry.40
    say out_c_set_end
  }
  say out_c_return
}
proc look_for_value {
  is_zero gives_value out_entry.72 32
  not gives_value gives_value
}

proc write_c_call {
  cells number 32
  cells any
  copy number out_entry.8 32
  say out_function
  say_number number
  say out_open
  copy c_index c_row 32
  loop {
    cells is_end
    next_hole is_end
    leave is_end
    say out_c_value
    say_for_type out_entry.72 out_c_int out_c_bit out_c_str
    say out_c_hole
    say_number out_entry.8
    say_for_type out_entry.72 out_c_get_int out_c_get_bit out_c_get_str
    say_number out_entry.40
    say out_show_end
  }
  call look_for_value
  if gives_value { say out_c_if } else { say out_c_drop }
  say_number number
  say out_c_with
  copy c_index c_row 32
  clear any
  loop {
    cells is_end
    next_hole is_end
    leave is_end
    if any { say out_c_comma }
    set any
    say out_c_hole
    say_number out_entry.8
  }
  if gives_value {
    say out_c_else
    get_meaning position 32 out_entry.8 BODY
    call find_line
    call print_number
  }
  say out_show_end
  copy c_index c_row 32
  loop {
    cells is
    cells is_end
    next_hole is_end
    leave is_end
    is_same is out_entry.72 str_type 32
    if is {
      say out_c_free
      say_number out_entry.8
      say out_show_end
    }
  }
  say out_close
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
        -- `write_entry` knows no letter of what follows, so it writes nothing of it.
        is_value is out_entry C_ROW 8
        if is {
          copy c_row index 32
          is_value is out_wanted DEFINITION_ROW 8
          if is { call write_c_call }
          is_value is out_wanted SHAPE 8
          if is { call write_c_shape; say out_c_shape_end }
          is_value is out_wanted BODY_OF_C 8
          if is { call write_c_body }
        }
        is_value is out_entry HEADER_ROW 8
        if is {
          is_value is out_wanted HEADER_ROW 8
          if is {
            say out_include
            say_word out_entry.8
            output newline
          }
        }
        if is_in { call write_entry }
      }
    }
    step index 0 32 stop
  }
}

proc write_c {
  if has_program {
    say out_first
    assign out_wanted HEADER_ROW 8
    call write_kept
    say out_head
    call find_used_labels
    if has_c {
      say out_c_types
      assign out_wanted SHAPE 8
      call write_kept
      output newline
    }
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
    if has_c {
      cells texts_at 32 = FREE_CELLS
      say out_c_texts
      say_number texts_at
      say out_number_end
    }
    assign out_wanted PROGRAM_ROW 8
    call write_kept
    say out_end
    if has_c {
      assign out_wanted BODY_OF_C 8
      call write_kept
    }
  }
}
