-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7, code: the list of core instructions that a statement becomes. It is
-- given to the core, and level 9 also keeps it to write it as C.

-- Cells for eso programs. Everything base needs for itself lies below them.
const USER_SIZE = 2097152
cells user USER_SIZE
const shown = user              -- what `!>` prints, because base can not be asked
const SPARE = user + 64         -- a copied bit is here for a moment
cells next_user 32 = SPARE + 1
text no_cells "this program needs too many cells"
-- The upper half is a stack for definitions that call themselves: 128 frames
-- of 2^FRAME_BITS cells. A frame starts at a multiple of its size, so going to
-- the next cell in it changes one or two bits of the pointer most of the time.
const STACK_AT = user + USER_SIZE / 2
const FRAME_BITS = 13
const FRAME_SIZE = 8192         -- 2^FRAME_BITS
const STACK_BITS_ABOVE = 7      -- the bits that count frames
cells stack_pointer 32 = STACK_AT

cells wanted_cells 32
cells new_cells 32
proc allocate {
  cells end 32 = STACK_AT + 1
  cells over
  copy new_cells next_user 32
  add next_user next_user wanted_cells 32 over
  is_less over next_user end 32
  if over { } else { fail_here no_cells }
}

-- Labels and definitions count down, the ones of base itself count up.
const RUN = 65535               -- the definition for code that runs right now
cells next_label 32 = 65535
cells next_definition 32 = 65534
text too_many_labels "this program needs too many labels"
macro take_down d next {
  copy d next 32
  step_back next 0 32
  if next.15 { } else { fail_here too_many_labels }
}

const CODE_BITS = 14
cells code (128 * 16384)
cells next_code 32
cells code_begin 32             -- where the code of the current definition begins
text too_much_code "this needs too much code at once"

-- One entry: a letter, three operands and a size. Most letters are those of the
-- core. A row of cells that belong together is one entry only, which becomes one
-- or two instructions for each cell.
const NAND_ROW = 'N'            -- to, a, b
const COPY_ROW = 'C'            -- to, from
const NUMBER_ROW = 'K'          -- to, a number that is known
cells entry 128
cells nought 32
cells unit 32 = 1
macro emit letter a b c {
  assign entry letter 8
  copy entry.8 a 32
  copy entry.40 b 32
  copy entry.72 c 32
  call add_code
}
proc add_code {
  cells index 32
  cells at 32
  take_entry index next_code CODE_BITS too_much_code
  field_at at code 7 CODE_BITS index 0
  store_all at entry 128 7
}
macro emit_row letter to a b size {
  copy entry.104 size 8
  emit letter to a b
}

-- Gives `entry` to the core.
cells instruction 104
cells instruction_at 32 = instruction
cells spare 32 = SPARE
-- The core has room for 2^20 instructions. The seed takes less than the first
-- 300000 of them, and gets a message of its own when the others are used up.
cells appended 20 = 300000
text all_code_used "the lines with '#' need too much code"
proc append_instruction {
  cells over
  append instruction_at
  step appended 0 20 over
  if over { fail_here all_code_used }
}
macro nand_later to a b {
  assign instruction 'n' 8
  copy instruction.8 to 32
  copy instruction.40 a 32
  copy instruction.72 b 32
  call append_instruction
}
proc append_entry {
  cells is_nand
  cells is_copy
  cells is_number_row
  cells is_row
  is_value is_nand entry NAND_ROW 8
  is_value is_copy entry COPY_ROW 8
  is_value is_number_row entry NUMBER_ROW 8
  or is_row is_nand is_copy
  or is_row is_row is_number_row
  if is_row {
    loop {
      cells stop
      is_zero stop entry.104 8
      leave stop
      if is_nand { nand_later entry.8 entry.40 entry.72 }
      if is_copy {
        nand_later spare entry.40 entry.40
        nand_later entry.8 spare spare
      }
      if is_number_row {
        if entry.40 { nand_later entry.8 nought nought } else {
          nand_later entry.8 unit unit
        }
        repeat i 31 { copy entry.(40 + i) entry.(41 + i) 1 }
        clear entry.71
      } else {
        step entry.40 0 32 stop
        step entry.72 0 32 stop
      }
      step entry.8 0 32 stop
      step_back entry.104 0 8
    }
  } else {
    copy instruction entry 104
    call append_instruction
  }
}

-- Gives the code of the current definition to the core.
proc append_code {
  cells index 32
  copy index code_begin 32
  loop {
    cells at 32
    cells stop
    is_same stop index next_code 32
    leave stop
    field_at at code 7 CODE_BITS index 0
    load_all entry at 128 7
    call append_entry
    step index 0 32 stop
  }
  copy next_code code_begin 32
}
proc run_code {
  define RUN
  call append_code
  run RUN
}
-- `d` takes a number that is known while seedc runs. So for others the core first
-- has to run a `d` that is appended.
cells definition 32
proc append_definition {
  call begin_definition
  call keep_definition
  call append_code
}
proc begin_definition {
  define RUN
  assign instruction 'd' 8
  copy instruction.8 definition 32
  call append_instruction
  assign instruction 'e' 8
  call append_instruction
  run RUN
}

-- Types are numbers from 1 on.
const TYPE_BITS = 6
const TYPE_NAME = 0
const TYPE_SIZE = 1
cells types (64 * 64)
cells next_type 32 = 1
macro get_type d n type field { get d n types 6 TYPE_BITS type field }
macro put_type type field a n { put types 6 TYPE_BITS type field a n }
cells int_type 32
cells bit_type 32
cells str_type 32

-- Pieces of messages. They begin with `begin_problem`, which names the line of
-- `position`, and end with `end_problem`.
macro problem_at at { copy position at 32; call begin_problem }
macro say_word word { get_word print_at 32 word 1; call print }
text t_quote "'"
text t_less "<"
text t_greater ">"
macro say_quoted word { say t_quote; say_word word; say t_quote }
macro say_type type {
  cells name 32
  get_type name 32 type TYPE_NAME
  say t_less
  say_word name
  say t_greater
}

-- What a tree is worth. A type of 0 means that it has no value.
cells value_type 32
cells value_at 32
cells value_is_known            -- it is `value_number` and has no cells yet
cells value_number 32

-- Copies the value to the cells at `row_to`, or gives a known value cells.
cells row_to 32
cells row_size 32
proc copy_value {
  get_type row_size 32 value_type TYPE_SIZE
  if value_is_known {
    emit_row NUMBER_ROW row_to value_number nought row_size
  } else {
    emit_row COPY_ROW row_to value_at nought row_size
  }
}
proc settle {
  if value_is_known {
    get_type wanted_cells 32 value_type TYPE_SIZE
    call allocate
    copy row_to new_cells 32
    call copy_value
    copy value_at new_cells 32
    clear value_is_known
  }
}

text too_many_names "too many variables at once"
cells new_name 32
-- Makes a name for the value. It gets no cells of its own.
proc bind_value {
  cells lent 32
  take_entry binding next_binding BINDING_BITS too_many_names
  put_binding binding BOUND_NAME new_name 32
  put_binding binding BOUND_TYPE value_type 32
  put_binding binding BOUND_AT value_at 32
  copy lent value_is_known 1
  put_binding binding IS_KNOWN lent 32
  put_binding binding KNOWN_NUMBER value_number 32
  put_binding binding BOUND_SINCE position 32
  copy lent one 1
  put_binding binding IS_LENT lent 32
  copy lent now 1
  put_binding binding MADE_NOW lent 32
}
macro hole_name d word {
  assign d 0 32
  copy d word WORD_BITS
  set d.16
}
