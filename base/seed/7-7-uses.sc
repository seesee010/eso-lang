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

-- What the code of `meaning` can see right now.
cells world_now 32
proc find_world {
  cells at 32
  cells is
  get_meaning at 32 meaning DEFINED_AT
  is_less is at main_start 32
  if is { copy world_now base_world 32 } else { copy world_now world 32 }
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
const SIGNATURE = 8             -- the types, 8 cells for each
cells instances (512 * 1024)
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
  cells is
  cells older 32
  cells at 32
  cells number 32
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

  take_entry instance next_instance INSTANCE_BITS too_many_instances
  copy instance_now instance 32
  get_meaning older 32 meaning INSTANCES
  put_instance NEXT older 32
  put_meaning meaning INSTANCES instance 32
  put_instance MADE_IN world_now 32
  field_at at instances 9 INSTANCE_BITS instance SIGNATURE
  store_all at signature 128 7

  put_instance PARAMETERS next_user 32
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
  copy block_at body 32
  call translate_block
  emit 'l' end_label nought nought
  emit 'e' nought nought nought
  take_down definition next_definition
  call append_definition

  copy instance instance_now 32
  put_instance GIVES_TYPE result_type 32
  put_instance GIVES_AT result_at 32
  put_instance DEFINITION definition 32
  put_instance IS_READY unit 32
  restore first_binding old_first 16
  restore next_binding old_next 16
  restore next_tree old_tree 16
  restore code_begin old_begin 16
  copy end_label old_label 32
  copy result_type old_type 32
  copy result_at old_at 32
  copy uses old_uses USE_BITS
  copy give_way old_way 2
  exit frame 256
}

proc call_block {
  cells to 32
  cells is
  cells number 32
  call sign
  call find_instance
  is_zero is instance 32
  if is { call make_instance }
  get_instance number 32 IS_READY
  if number { } else {
    call begin_problem
    call say_pattern
    say t_calls_itself
    call end_problem
  }
  get_instance to 32 PARAMETERS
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
  is_zero is value_type 32
  if is { } else {
    get_instance value_at 32 GIVES_AT
    get_type wanted_cells 32 value_type TYPE_SIZE
    call allocate
    copy to new_cells 32
    copy row_to to 32
    call copy_value
    copy value_at to 32
  }
}
