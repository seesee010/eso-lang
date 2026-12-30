-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7, core words: what `!cc>` can name. Everything else is written in eso.

const NAND = 1
const PRINT = 2
const GIVE = 3
const ASSIGN = 4
const BIT = 5
const COUNT = 6
const TYPE = 7                  -- not for `!cc>`, this is what `<int>` means
const WHEN = 8
const WHILE = 9
const LOCK = 10

cells number_of_word 32
macro core_word name n {
  cells w 32
  know w name
  assign number_of_word n 32
  put_word w CORE_NUMBER number_of_word 32
}
text c_nand "nand";     core_word c_nand NAND
text c_assign "assign"; core_word c_assign ASSIGN
text c_give "give";     core_word c_give GIVE
text c_print "print";   core_word c_print PRINT
text c_bit "bit";       core_word c_bit BIT
text c_count "count";   core_word c_count COUNT
text c_when "when";     core_word c_when WHEN
text c_while "while";   core_word c_while WHILE
text c_lock "lock";     core_word c_lock LOCK

text t_only_bits "a single bit can only be a <bit>"
text t_two_types "a definition can only give one type"
text t_no_place "there is nothing to assign to here"
text t_can_not_change " can not change here"
text t_has_been " has been a"
text t_n "n"
text t_space " "
cells vowels 256
add_range vowels 'a' 'a'
add_range vowels 'e' 'e'
add_range vowels 'i' 'i'
add_range vowels 'o' 'o'
add_range vowels 'u' 'u'
text t_since " since line "
text t_no_give "there is nobody to give this to"
text t_not_known "this has to be a number that is known already"
text t_no_bit "there is no such bit"
text t_no_block "this has to be a block"
text t_no_name "this has to be a name"
text t_too_many_rounds "a loop can only count to 1023 for now"

proc translate_core_word {
  loop {
    cells is
    is_value is core_number NAND 32
    if is { call core_nand; leave one }
    is_value is core_number ASSIGN 32
    if is { call core_assign; leave one }
    is_value is core_number GIVE 32
    if is { call core_give; leave one }
    is_value is core_number PRINT 32
    if is { call core_print; leave one }
    is_value is core_number BIT 32
    if is { call core_bit; leave one }
    is_value is core_number COUNT 32
    if is { call core_count; leave one }
    is_value is core_number WHEN 32
    if is { call core_when; leave one }
    is_value is core_number WHILE 32
    if is { call core_while; leave one }
    is_value is core_number LOCK 32
    if is { get_tree position 32 tree BEGINS_AT; fail t_lock_inside }
    call core_type
    leave one
  }
}

-- `<int>` is an int with all bits 0.
proc core_type {
  get_meaning value_type 32 meaning BODY
  assign value_number 0 32
  set value_is_known
}

proc core_nand {
  cells type 32
  cells at 32
  cells is
  copy argument first_argument 32
  call take_argument
  call settle
  copy type value_type 32
  copy at value_at 32
  step argument 0 32 is
  call take_argument
  call settle
  is_same is type value_type 32
  if is { } else { call does_not_know }
  get_type wanted_cells 32 type TYPE_SIZE
  call allocate
  emit_row NAND_ROW new_cells at value_at wanted_cells
  copy value_at new_cells 32
}

cells is_bit                    -- whether `tree` is a `$x.$i`

-- The type at a place that gets a value has to stay the same.
cells place_type 32
cells place_since 32
proc check_place {
  cells is
  cells name 32
  is_same is place_type value_type 32
  if is { } else {
    call begin_problem
    call say_name
    say t_has_been
    get_type name 32 place_type TYPE_NAME
    get_word name 32 name 1
    load_all kept name 8 3
    is_in is vowels kept
    if is { say t_n }
    say t_space
    say_type place_type
    say t_since
    copy position place_since 32
    call find_line
    call print_number
    call end_problem
  }
}

-- A hole can be the variable of somebody else, and counting has its own plans.
proc refuse_lent {
  cells flag 32
  get_binding flag 32 binding IS_LENT
  if flag {
    call begin_problem
    call say_name
    say t_can_not_change
    call end_problem
  }
}

proc core_assign {
  cells frame 160
  const target = frame
  const type = frame.32
  const at = frame.64
  const number = frame.96
  const is_known = frame.128
  cells kind 32
  cells is
  enter frame 160
  get_tree target 32 tree FIRST
  get_tree tree 32 target SIBLING
  call translate_value
  copy type value_type 32
  copy at value_at 32
  copy number value_number 32
  copy is_known value_is_known 1
  copy tree target 32
  get_tree position 32 target BEGINS_AT
  get_tree kind 32 target KIND
  loop {
    is_value is kind IS_NAME 32
    if is {
      call take_name_of_tree
      call find_binding
      if is_unbound {
        copy new_name wanted_name 32
        get_type wanted_cells 32 type TYPE_SIZE
        call allocate
        copy value_at new_cells 32
        clear value_is_known
        call bind_value
        put_binding binding IS_LENT nought 32
      }
    } else {
      is_value is kind IS_HOLE 32
      if is {
        call take_name_of_tree
        call find_binding
        if is_unbound { call not_defined }
      }
    }
    if is {
      call refuse_lent
      call check_time
      get_binding place_type 32 binding BOUND_TYPE
      get_binding place_since 32 binding BOUND_SINCE
      copy value_type type 32
      call check_place
      get_binding row_to 32 binding BOUND_AT
      leave one
    }
    call look_for_bit
    if is_bit { } else { fail t_no_place }
    get_tree tree 32 target FIRST
    get_tree kind 32 tree KIND
    is_value is kind IS_NAME 32
    is_value is_bit kind IS_HOLE 32
    or is is is_bit
    if is { } else { fail t_no_place }
    call take_name_of_tree
    call find_binding
    if is_unbound { call not_defined }
    call refuse_lent
    call check_time
    copy tree target 32
    call translate_value
    copy place_type value_type 32
    copy row_to value_at 32
    is_same is type place_type 32
    if is { } else { get_tree position 32 target BEGINS_AT; fail t_only_bits }
    leave one
  }
  get_type row_size 32 type TYPE_SIZE
  call save_arguments
  copy value_type type 32
  copy value_at at 32
  copy value_number number 32
  copy value_is_known is_known 1
  copy place_since row_to 32
  call copy_value
  copy value_at place_since 32
  clear value_is_known
  exit frame 160
}
proc look_for_bit {
  cells number 32
  cells pattern_now 32
  cells meaning_now 32
  get_tree number 32 tree KIND
  is_value is_bit number IS_PATTERN 32
  if is_bit {
    get_tree pattern_now 32 tree CONTENT
    first_meaning meaning_now pattern_now
    get_meaning number 32 meaning_now CORE_WORD
    is_value is_bit number BIT 32
  }
}

proc core_give {
  cells is
  is_value is give_way NOWHERE 2
  if is { fail t_no_give }
  copy argument first_argument 32
  call take_argument
  is_value is give_way TO_RESULT 2
  if is {
    is_zero is result_type 32
    if is {
      copy result_type value_type 32
      get_type wanted_cells 32 value_type TYPE_SIZE
      call allocate
      copy result_at new_cells 32
    }
    is_same is result_type value_type 32
    if is { } else { fail t_two_types }
    copy row_to result_at 32
    call copy_value
    emit 'j' unit end_label nought
    assign value_type 0 32
  }
}

-- Numbers in eso have a sign: the highest bit counts -2^31.
cells minus 8 = '-'
proc print_int {
  copy print_me shown 32
  if print_me.31 {
    cells over
    cells none 32
    output minus
    not_all print_me print_me 32
    add_carry print_me print_me none 32 over
  }
  call print_number
  output newline
}
proc print_bit {
  cells digit 8 = '0'
  copy digit shown 1
  output digit
  output newline
}
const PRINT_INT = proc print_int
const PRINT_BIT = proc print_bit
proc core_print {
  cells is
  cells number 32
  copy argument first_argument 32
  call take_argument
  is_same is value_type str_type 32
  if is { call print_text } else {
    assign number PRINT_INT 32
    is_same is value_type int_type 32
    if is { } else {
      assign number PRINT_BIT 32
      is_same is value_type bit_type 32
    }
    if is { } else { call does_not_know }
    assign row_to shown 32
    call copy_value
    emit 'c' number nought nought
    assign value_type 0 32
  }
}

-- One bit of a value. It is the cell itself, so it can also be assigned.
proc core_bit {
  cells frame 96
  const type = frame
  const at = frame.32
  const second = frame.64
  cells is
  cells size 32
  enter frame 96
  get_tree tree 32 tree FIRST
  get_tree second 32 tree SIBLING
  call translate_value
  call settle
  copy type value_type 32
  copy at value_at 32
  copy tree second 32
  call translate_value
  is_same is value_type int_type 32
  and is is value_is_known
  get_tree position 32 second BEGINS_AT
  if is { } else { fail t_not_known }
  get_type size 32 type TYPE_SIZE
  is_less is value_number size 32
  if is { } else { fail t_no_bit }
  add value_at at value_number 32 is
  copy value_type bit_type 32
  clear value_is_known
  exit frame 96
}

-- Counts while compiling: the block is there once for each number.
proc core_count {
  cells frame 160
  const name = frame
  const now = frame.32
  const last = frame.64
  const block = frame.96
  const counter = frame.128
  cells is
  cells kind 32
  enter frame 160
  get_tree name 32 tree FIRST
  get_tree now 32 name SIBLING
  get_tree last 32 now SIBLING
  get_tree block 32 last SIBLING
  copy tree now 32
  call known_number
  copy now value_number 32
  copy tree last 32
  call known_number
  copy last value_number 32
  get_tree position 32 name BEGINS_AT
  get_tree kind 32 name KIND
  is_value is kind IS_NAME 32
  if is { } else { fail t_no_name }
  get_tree kind 32 block KIND
  is_value is kind IS_CODE 32
  if is { } else { get_tree position 32 block BEGINS_AT; fail t_no_block }
  copy tree name 32
  call take_name_of_tree
  copy new_name wanted_name 32
  call bind_value
  copy counter binding 32
  loop {
    is_less is last now 32
    leave is
    put_binding counter KNOWN_NUMBER now 32
    get_tree block_at 32 block BEGINS_AT
    call translate_block
    step now 0 32 is
  }
  -- The name ends with the loop. What the block has made stays.
  copy now counter 32
  step now 0 32 is
  is_same is now next_binding 32
  if is { copy next_binding counter 32 } else {
    assign now 4294967295 32
    put_binding counter BOUND_NAME now 32
  }
  assign value_type 0 32
  exit frame 160
}
proc known_number {
  cells frame 32
  cells is
  cells limit 32 = 1024
  enter frame 32
  copy frame tree 32
  call translate_value
  is_same is value_type int_type 32
  and is is value_is_known
  get_tree position 32 frame BEGINS_AT
  if is { } else { fail t_not_known }
  is_less is value_number limit 32
  if is { } else { fail t_too_many_rounds }
  exit frame 32
}

-- `?>` runs its block if any cell of the value is set. What is known already
-- needs no code: the block is there or not. Otherwise one jump for each cell
-- goes into the block, and if none is taken, a last one goes past it.
-- `@>` with a condition does the same, and jumps back up after the block.
cells is_loop
proc core_when {
  cells frame 160
  const block = frame
  const inside = frame.32
  const after = frame.64
  const top = frame.96
  const looping = frame.128
  cells is
  cells kind 32
  cells cell 32
  cells size 32
  enter frame 160
  get_tree block 32 tree FIRST
  get_tree block 32 block SIBLING
  get_tree kind 32 block KIND
  is_value is kind IS_CODE 32
  if is { } else { get_tree position 32 block BEGINS_AT; fail t_no_block }
  take_down inside next_label
  take_down after next_label
  take_down top next_label
  copy looping is_loop 1
  if looping { emit 'l' top nought nought }
  get_tree tree 32 tree FIRST
  call translate_value
  if value_is_known {
    is_zero is value_number 32
    if is { emit 'j' unit after nought }
  } else {
    get_type size 32 value_type TYPE_SIZE
    copy cell value_at 32
    loop {
      is_zero is size 32
      leave is
      emit 'j' cell inside nought
      step cell 0 32 is
      step_back size 0 32
    }
    emit 'j' unit after nought
  }
  emit 'l' inside nought nought
  get_tree block_at 32 block BEGINS_AT
  call translate_block
  if looping { emit 'j' unit top nought }
  emit 'l' after nought nought
  assign value_type 0 32
  exit frame 160
}
proc core_while {
  set is_loop
  call core_when
  clear is_loop
}

-- A text is 64 bits: where its characters begin, and how many there are. A
-- character has 8 cells and begins at a multiple of 8, so a pointer to its
-- cells only needs its lowest three bits set.
cells text_length 32
cells char_cell 32
cells is_writing
cells eight 8 = 8
cells thirty_two 8 = 32
-- Goes through the characters of the text of `tree`. `\` protects the one
-- after it. With `is_writing` each of them is put at `char_cell`.
proc text_characters {
  cells at 32
  cells c 8
  cells number 32
  cells word 32
  cells is
  cells over
  get_tree word 32 tree CONTENT
  get_word at 32 word 1
  step at 3 32 over
  assign text_length 0 32
  loop {
    load_all c at 8 3
    is_value is c '"' 8
    leave is
    is_value is c '\\' 8
    if is {
      step at 3 32 over
      load_all c at 8 3
    }
    if is_writing {
      assign number 0 32
      copy number c 8
      emit_row NUMBER_ROW char_cell number nought eight
      step char_cell 3 32 over
    }
    step text_length 0 32 over
    step at 3 32 over
  }
}
proc translate_text {
  cells start 32
  cells length_at 32
  cells over
  cells is
  clear is_writing
  call text_characters
  is_zero is next_user 3
  if is { } else {
    assign next_user 0 3
    step next_user 3 32 over
  }
  assign wanted_cells 0 32
  copy wanted_cells.3 text_length 29
  call allocate
  copy char_cell new_cells 32
  copy start new_cells 32
  set is_writing
  call text_characters
  assign wanted_cells 64 32
  call allocate
  copy value_at new_cells 32
  copy length_at value_at 32
  add_value length_at length_at 32 32 over
  emit_row NUMBER_ROW value_at start nought thirty_two
  emit_row NUMBER_ROW length_at text_length nought thirty_two
  copy value_type str_type 32
  clear value_is_known
}

-- Prints a text while the program runs: a character, the pointer 8 cells on,
-- the count 1 down, until it is 0.
proc print_text {
  cells pointer 32
  cells count 32
  cells buffer 32
  cells cell 32
  cells number 32
  cells top 32
  cells body 32
  cells after 32
  cells over
  assign wanted_cells 76 32
  call allocate
  copy pointer new_cells 32
  copy count pointer 32
  add_value count count 32 32 over
  copy buffer count 32
  add_value buffer buffer 32 32 over
  copy frame_temp buffer 32
  add_value frame_temp frame_temp 8 32 over
  emit_row COPY_ROW pointer value_at nought thirty_two
  copy cell value_at 32
  add_value cell cell 32 32 over
  emit_row COPY_ROW count cell nought thirty_two
  take_down top next_label
  take_down body next_label
  take_down after next_label
  emit 'l' top nought nought
  copy cell count 32
  repeat i 32 {
    emit 'j' cell body nought
    step cell 0 32 over
  }
  emit 'j' unit after nought
  emit 'l' body nought nought
  -- The lowest three bits of the pointer count the cells of the character.
  repeat k 8 {
    repeat b 3 {
      copy cell pointer 32
      add_value cell cell b 32 over
      assign number (k >> b & 1) 32
      emit_row NUMBER_ROW cell number nought row_of_one
    }
    copy cell buffer 32
    add_value cell cell k 32 over
    emit 'r' cell pointer nought
  }
  repeat b 3 {
    copy cell pointer 32
    add_value cell cell b 32 over
    assign number 0 32
    emit_row NUMBER_ROW cell number nought row_of_one
  }
  emit 'o' buffer nought nought
  copy count_at pointer 32
  add_value count_at count_at 3 32 over
  assign count_bits 29 32
  clear is_down
  call emit_count
  copy count_at count 32
  assign count_bits 32 32
  set is_down
  call emit_count
  emit 'j' unit top nought
  emit 'l' after nought nought
  assign number '\n' 32
  emit_row NUMBER_ROW buffer number nought eight
  emit 'o' buffer nought nought
  assign value_type 0 32
}
