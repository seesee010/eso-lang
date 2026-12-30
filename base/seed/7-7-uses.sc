-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7, uses: what happens where a pattern stands that was written in eso.

macro not_all d a n { repeat i n { not d.i a.i } }
-- d = a + b + 1, which is a - c if b is `not_all` of c.
macro add_carry d a b n over {
  set over
  repeat i n { add_bit d.i over a.i b.i }
}

-- Gives the arguments the names of the holes of `meaning`.
proc name_hole {
  -- `argument` minus `first_argument` is the number of the hole.
  cells index 32
  cells other 32
  cells at 32
  cells hole 16
  cells over
  not_all other first_argument 32
  add_carry index argument other 32 over
  field_at at meanings 9 MEANING_BITS meaning 8
  copy at.4 index 4
  load_all hole at 16 4
  hole_name new_name hole
}

-- What the code of `meaning` can see right now. For that of base.eso the view makes no
-- difference: from the program it only sees definitions for new types, and those are
-- used by its lines, which are translated anew each time, and not by its blocks. So
-- one `+` is enough for all locks.
cells world_now 32
proc find_world {
  cells at 32
  cells is
  get_meaning at 32 meaning DEFINED_AT
  is_less is at main_start 32
  if is { copy world_now base_world 32 } else {
    copy world_now world 32
    copy world_now.16 view 11
  }
  -- C sees nothing of eso.
  get_meaning at 32 meaning IS_BLOCK
  if at.OF_C { assign world_now 0 32 }
}

-- `$a & $b` alone is used hundreds of times to add two numbers. So the trees of
-- such a line are kept, behind an entry that says what they are good for. This entry
-- has a tree in CONTENT and these fields:
const KEPT_WORLD = KIND
const KEPT_MEANING = FIRST
const NO_PLACE = BEGINS_AT      -- 0, which it is for no other tree
cells next_kept 32 = KEPT_TREES
-- Between two statements nobody uses a kept tree, so all can go. Within a statement
-- nothing that is kept may change, because somebody could be in the middle of it.
proc make_room {
  cells limit 32 = KEPT_TREES + MOST_KEPT / 2
  cells is
  is_less is next_kept limit 32
  if is { } else { assign next_kept KEPT_TREES 32 }
}

cells row_from 32

-- Sets `tree` to that of the line at `block_at`, which belongs to `meaning`.
proc read_line {
  cells row 160
  cells at 32
  cells is
  cells fits
  cells is_kept
  call find_world
  get_meaning at 32 meaning KEPT
  -- What is behind `next_kept` is from before, and can be overwritten at any time.
  is_less is_kept at next_kept 32
  field_at at trees 8 TREE_BITS at 0
  load_all row at 160 8
  is_same is row.(KEPT_WORLD * 32) world_now 32
  is_same fits row.(KEPT_MEANING * 32) meaning 32
  and is is fits
  is_zero fits row.(NO_PLACE * 32) 32
  and is is fits
  and is is is_kept
  if is {
    copy tree row.(CONTENT * 32) 32
    copy token_at block_at 32
  } else {
    copy row_from next_tree 32
    return_to block_at
    call parse_statement
    call keep_line
  }
}
macro move_link link distance {
  cells is
  is_zero is link 32
  if is { } else { add link link distance 32 is }
}

-- Moves the trees from `row_from` on to the kept ones.
proc keep_line {
  cells row 160
  cells at 32
  cells other 32
  cells distance 32             -- added to the number of each tree
  cells end 32
  cells last 32 = KEPT_TREES + MOST_KEPT
  cells from 32
  cells over
  copy from row_from 32
  not_all other from 32
  add_carry distance next_kept other 32 over
  step distance 0 32 over
  add end next_tree distance 32 over
  is_less over end last 32
  if over {
    copy row.(KEPT_WORLD * 32) world_now 32
    copy row.(KEPT_MEANING * 32) meaning 32
    assign row.(NO_PLACE * 32) 0 32
    add tree tree distance 32 over
    copy row.(CONTENT * 32) tree 32
    put_meaning meaning KEPT next_kept 32
    field_at at trees 8 TREE_BITS next_kept 0
    store_all at row 160 8
    loop {
      is_same over from next_tree 32
      leave over
      field_at at trees 8 TREE_BITS from 0
      load_all row at 160 8
      move_link row.(FIRST * 32) distance
      move_link row.(SIBLING * 32) distance
      add other from distance 32 over
      field_at at trees 8 TREE_BITS other 0
      store_all at row 160 8
      step from 0 32 over
    }
    copy next_kept end 32
  }
}
const USE_BITS = 15
cells uses USE_BITS             -- by the current definition, so that this ends
-- A definition of one line is copied to the place that uses it.
proc copy_line {
  cells over
  step uses 0 USE_BITS over
  if over { fail_here too_much_code }
  cells frame 128
  const old_first = frame
  const old_next = frame.32
  const old_tree = frame.64
  const old_way = frame.96
  cells is
  enter frame 128
  copy old_first first_binding 32
  copy old_next next_binding 32
  copy old_tree next_tree 32
  copy old_way give_way 2
  copy argument first_argument 32
  loop {
    is_same is argument next_argument 32
    leave is
    call name_hole
    call take_argument
    call bind_value
    step argument 0 32 is
  }
  copy first_binding old_next 32
  assign give_way TO_CALLER 2
  get_meaning block_at 32 meaning BODY
  call read_line
  clear is_give
  call translate
  -- Only `^` gives a value.
  if is_give { } else { assign value_type 0 32 }
  copy first_binding old_first 32
  copy next_binding old_next 32
  copy next_tree old_tree 32
  copy give_way old_way 2
  exit frame 128
}

-- A definition with a block becomes code of its own, once for each combination of
-- types and as long as the world it can see stays the same.
const INSTANCE_BITS = 10
const MADE_IN = 1               -- what `world` was then
const PARAMETERS = 2            -- cells for the values of the holes, in a row
const GIVES_TYPE = 3
const GIVES_AT = 4
const DEFINITION = 5            -- its number in the core
const IS_READY = 6
const CELLS_END = 7             -- the cells from PARAMETERS up to here are its own
const SIGNATURE = 8             -- the types, 8 cells for each
cells instances (512 * 1024)
cells current_instance 32          -- the one that is translated now
cells next_instance 32 = 1
cells instance 32
macro get_instance d n field { get d n instances 9 INSTANCE_BITS instance field }
macro put_instance field a n { put instances 9 INSTANCE_BITS instance field a n }
text too_many_instances "too many definitions are in use"

cells signature 128
proc sign {
  cells at 32 = signature
  cells is
  assign signature 0 32
  repeat i 3 { copy signature.(32 * (i + 1)) signature 32 }
  assign at signature 32
  copy argument first_argument 32
  loop {
    cells type 32
    is_same is argument next_argument 32
    leave is
    get_argument type 32 BOUND_TYPE
    store_all at type 8 3
    step at 3 32 is
    step argument 0 32 is
  }
}

proc find_instance {
  call find_world
  get_meaning instance 32 meaning INSTANCES
  loop {
    cells is
    cells old 32
    cells other 128
    cells at 32
    is_zero is instance 32
    leave is
    get_instance old 32 MADE_IN
    is_same is old world_now 32
    field_at at instances 9 INSTANCE_BITS instance SIGNATURE
    load_all other at 128 7
    cells fits
    is_same fits other signature 128
    and is is fits
    leave is
    get_instance instance 32 NEXT
  }
}

macro restore a frame n { assign a 0 32; copy a frame n }

-- Takes the next free instance for `meaning`. Its parameters have to follow.
proc add_instance {
  cells older 32
  cells at 32
  take_entry instance next_instance INSTANCE_BITS too_many_instances
  get_meaning older 32 meaning INSTANCES
  put_instance NEXT older 32
  put_meaning meaning INSTANCES instance 32
  put_instance MADE_IN world_now 32
  field_at at instances 9 INSTANCE_BITS instance SIGNATURE
  store_all at signature 128 7
  put_instance PARAMETERS next_user 32
}

proc make_instance {
  cells frame 256
  const old_first = frame
  const old_next = frame.16
  const old_tree = frame.32
  const old_begin = frame.48
  const old_label = frame.64
  const old_type = frame.96
  const old_at = frame.128
  const body = frame.160
  const instance_now = frame.192
  const old_way = frame.224
  const old_uses = frame.226
  const old_current = frame.241
  cells is
  enter frame 256
  copy old_first first_binding 16
  copy old_next next_binding 16
  copy old_tree next_tree 16
  copy old_begin code_begin 16
  copy old_label end_label 32
  copy old_type result_type 32
  copy old_at result_at 32
  copy old_way give_way 2
  get_meaning body 32 meaning BODY

  call add_instance
  copy instance_now instance 32
  copy old_current current_instance INSTANCE_BITS
  copy current_instance instance 32

  copy argument first_argument 32
  loop {
    is_same is argument next_argument 32
    leave is
    call name_hole
    call take_argument
    get_type wanted_cells 32 value_type TYPE_SIZE
    call allocate
    copy value_at new_cells 32
    clear value_is_known
    call bind_value
    step argument 0 32 is
  }
  restore first_binding old_next 16
  copy code_begin next_code 32
  copy old_uses uses USE_BITS
  assign uses 0 USE_BITS
  assign give_way TO_RESULT 2
  assign result_type 0 32
  take_down end_label next_label
  -- The number comes first, because the block may call it.
  take_down definition next_definition
  put_instance DEFINITION definition 32
  copy block_at body 32
  call translate_block
  emit 'l' end_label nought nought
  emit 'e' nought nought nought
  copy instance instance_now 32
  get_instance definition 32 DEFINITION
  call append_definition

  copy instance instance_now 32
  put_instance GIVES_TYPE result_type 32
  put_instance GIVES_AT result_at 32
  put_instance IS_READY unit 32
  put_instance CELLS_END next_user 32
  restore first_binding old_first 16
  restore next_binding old_next 16
  restore next_tree old_tree 16
  restore code_begin old_begin 16
  copy end_label old_label 32
  copy result_type old_type 32
  copy result_at old_at 32
  copy uses old_uses USE_BITS
  copy give_way old_way 2
  restore current_instance old_current INSTANCE_BITS
  exit frame 256
}

-- For definitions that call themselves, see `push_frame`.
cells frame_at 32
cells frame_end 32
cells frame_temp 32             -- four cells for the carry of the pointer
cells frame_bit 32
cells frame_value 32
cells row_of_one 8 = 1
cells pointer_at 32 = stack_pointer
cells is_load
cells is_down
cells is_counting
cells frame_carry 32
cells count_at 32
cells count_bits 32

proc call_block {
  cells to 32
  cells is
  cells number 32
  cells is_itself
  call sign
  call find_instance
  is_zero is instance 32
  if is {
    get_meaning number 32 meaning IS_BLOCK
    if number.OF_C { call make_c_instance } else { call make_instance }
  }
  clear is_itself
  get_instance number 32 IS_READY
  if number { } else { call check_itself; set is_itself }
  get_instance to 32 PARAMETERS
  if is_itself {
    copy frame_at to 32
    call push_frame
  }
  copy argument first_argument 32
  loop {
    is_same is argument next_argument 32
    leave is
    call take_argument
    copy row_to to 32
    call copy_value
    get_type row_size 32 value_type TYPE_SIZE
    add to to row_size 32 is
    step argument 0 32 is
  }
  get_instance number 32 DEFINITION
  emit 'c' number nought nought
  -- The next call overwrites the result, so keep a copy.
  clear value_is_known
  get_instance value_type 32 GIVES_TYPE
  if is_itself { copy value_type result_type 32 }
  is_zero is value_type 32
  if is { } else {
    get_instance value_at 32 GIVES_AT
    if is_itself { copy value_at result_at 32 }
    get_type wanted_cells 32 value_type TYPE_SIZE
    call allocate
    copy to new_cells 32
    copy row_to to 32
    call copy_value
    copy value_at to 32
  }
  if is_itself { call pop_frame }
}

-- A definition that calls itself. Its cells are those from PARAMETERS up to
-- `next_user`, and the call would overwrite them. So they go onto the stack
-- before the call, and come back after the result is copied.
proc check_itself {
  cells is
  is_same is instance current_instance 32
  if is { } else {
    call begin_problem
    call say_pattern
    say t_calls_itself
    call end_problem
  }
  is_zero is result_type 32
  if is {
    call begin_problem
    call say_pattern
    say t_gives_late
    call end_problem
  }
}

-- Sets bit `frame_bit` of the stack pointer to `frame_value`, while it runs.
proc emit_pointer_bit {
  cells to 32
  cells over
  assign to stack_pointer 32
  add to to frame_bit 32 over
  emit_row NUMBER_ROW to frame_value nought row_of_one
}
-- Goes through the cells of the frame. `is_load` reads them back. Definitions
-- that were first used while this one was translated have their cells in
-- between. They are not running while it calls itself, so they are left out.
proc emit_frame_cells {
  cells index 32
  cells cell 32
  cells other 32
  cells skip_from 32
  cells skip_to 32
  cells saved 32
  cells limit 32 = FRAME_SIZE
  cells over
  cells is
  cells found
  copy saved instance 32
  copy cell frame_at 32
  assign index 0 32
  copy other current_instance 32
  step other 0 32 over
  loop {
    clear found
    loop {
      is_same is other next_instance 32
      leave is
      copy instance other 32
      get_instance skip_from 32 PARAMETERS
      get_instance skip_to 32 CELLS_END
      step other 0 32 over
      -- One inside of a skipped one is skipped already.
      is_less is skip_from cell 32
      not found is
      leave found
    }
    if found { } else {
      copy skip_from frame_end 32
      copy skip_to frame_end 32
    }
    loop {
      is_same over cell skip_from 32
      leave over
      is_same over index limit 32
      if over {
        copy instance saved 32
        call begin_problem
        call say_pattern
        say t_big_frame
        call end_problem
      }
      -- From index - 1 to index, the lowest 1 of index is new, and the bits
      -- below it were 1 and are 0 now.
      is_zero over index 32
      or over over is_counting
      if over { } else {
        loop {
          repeat b FRAME_BITS {
            assign frame_bit b 32
            assign frame_value 0 32
            copy frame_value index.b 1
            call emit_pointer_bit
            leave index.b
          }
          leave one
        }
      }
      if is_counting { } else {
        if is_load { emit 'r' cell pointer_at nought } else { emit 'w' pointer_at cell nought }
      }
      step cell 0 32 over
      step index 0 32 over
    }
    copy cell skip_to 32
    is_same is cell frame_end 32
    leave is
  }
  copy instance saved 32
  -- Back to the start of the frame.
  is_zero is index 32
  or is is is_counting
  if is { } else {
    step_back index 0 32
    assign frame_value 0 32
    repeat b FRAME_BITS {
      if index.b {
        assign frame_bit b 32
        call emit_pointer_bit
      }
    }
  }
}
-- Adds or takes 1 from `count_bits` cells from `count_at` on, while it runs.
-- It needs four cells at `frame_temp`, and the carry ends up in the last one.
-- Both ways have t = x !& c, and x becomes (x !& t) !& (c !& t). Up, the carry
-- is x & c, which is t !& t. Down, it is c & ~x, which is (c !& t) !& (c !& t).
proc emit_count {
  cells t 32
  cells u 32
  cells w 32
  cells x 32
  cells left 32
  cells over
  copy t frame_temp 32
  copy u t 32
  step u 0 32 over
  copy w u 32
  step w 0 32 over
  copy frame_carry w 32
  step frame_carry 0 32 over
  emit_row NUMBER_ROW frame_carry unit nought row_of_one
  copy x count_at 32
  copy left count_bits 32
  loop {
    is_zero over left 32
    leave over
    emit_row NAND_ROW t x frame_carry row_of_one
    emit_row NAND_ROW u x t row_of_one
    emit_row NAND_ROW w frame_carry t row_of_one
    emit_row NAND_ROW x u w row_of_one
    if is_down {
      emit_row NAND_ROW frame_carry w w row_of_one
    } else {
      emit_row NAND_ROW frame_carry t t row_of_one
    }
    step x 0 32 over
    step_back left 0 32
  }
}
proc emit_frame_step {
  assign count_at (stack_pointer + FRAME_BITS) 32
  assign count_bits STACK_BITS_ABOVE 32
  call emit_count
}
text t_too_deep "error: this calls itself too deeply"
proc too_deep {
  cells failure 8 = 1
  say t_too_deep
  output newline
  quit failure
}
const TOO_DEEP = proc too_deep
proc push_frame {
  cells deep 32
  cells after 32
  cells number 32 = TOO_DEEP
  copy frame_end next_user 32
  -- Counting first finds a frame that is too big before it makes any code.
  set is_counting
  call emit_frame_cells
  clear is_counting
  assign wanted_cells 4 32
  call allocate
  copy frame_temp new_cells 32
  clear is_load
  call emit_frame_cells
  clear is_down
  call emit_frame_step
  take_down deep next_label
  take_down after next_label
  -- The carry of the last bit is set when there are no frames left.
  emit 'j' frame_carry deep nought
  emit 'j' unit after nought
  emit 'l' deep nought nought
  emit 'c' number nought nought
  emit 'l' after nought nought
}
proc pop_frame {
  set is_down
  call emit_frame_step
  set is_load
  call emit_frame_cells
}
