-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7, meaning: turns trees into code and values.

text t_not_defined " is not defined"
text t_no_sense " makes no sense here"
text t_lock_inside "a lock can not be inside of something else"
text t_line_end "this statement is not finished"
text t_no_value "this gives no value"
text t_does_not_know " does not know what to do with "
text t_and " and "
text t_calls_itself " calls itself through another definition, that does not work yet"
text t_gives_late " calls itself before it gives a value"
text t_big_frame " needs too many cells to call itself"

-- Goes to the next meaning of `seen_pattern` that is in the view, or to 0. Behind
-- those of a pattern follow those of the one that it replaces.
cells seen_pattern 32
cells seen_meaning 32
proc see_next {
  loop {
    cells is
    is_zero is seen_meaning 32
    if is {
      is_zero is seen_pattern 32
      leave is
      get_pattern seen_meaning 32 seen_pattern MEANINGS
      get_pattern seen_pattern 32 seen_pattern PARENT
    } else { get_meaning seen_meaning 32 seen_meaning NEXT }
    is_zero is seen_meaning 32
    if is { clear is } else { is_less is seen_meaning view 32 }
    leave is
  }
}
macro first_meaning d pattern {
  copy seen_pattern pattern 32
  assign seen_meaning 0 32
  call see_next
  copy d seen_meaning 32
}

cells block_at 32               -- the `{` or the line that is translated next
cells core_number 32            -- the core word that is used next
cells is_give                   -- whether the last pattern was a `^`
cells give_number 32 = 3        -- GIVE, the last one that only takes values

-- Reads a whole statement into `tree`. What follows a lock can not be read, so that
-- has to be found before.
cells is_lock                   -- see `look_for_lock`
proc parse_statement {
  cells is
  call look_for_lock
  if is_lock { fail_here t_lock_inside }
  is_less is_base token_at main_start 32
  step statement_number 0 32 is
  assign next_set 1 32
  assign stuck_at 0 32
  assign wanted 0 32
  call parse
  call look_for_end
  is_zero is tree 32
  if is {
    return_to stuck_at
    if token_end { fail_here t_line_end }
    call no_sense
  }
  if at_end { } else {
    cells kind 32
    cells name 32
    is_less is token_at stuck_at 32
    if is {
      -- An operator fitted, but not what came after it.
      return_to stuck_at
      if token_end { fail_here t_line_end }
      call no_sense
    }
    get_tree kind 32 tree KIND
    is_value is kind IS_NAME 32
    if is {
      get_tree name 32 tree CONTENT
      copy wanted_name name 32
      call find_binding
      if is_unbound {
        get_tree position 32 tree BEGINS_AT
        call begin_problem
        say_quoted name
        say t_not_defined
        call end_problem
      }
    }
    call no_sense
  }
}
proc no_sense {
  problem_at token_at
  say_quoted token_word
  say t_no_sense
  call end_problem
}

-- Where `^` takes its value.
const NOWHERE = 0
const TO_CALLER = 1             -- the definition is a single line, copied in
const TO_RESULT = 2             -- the definition is code of its own
cells give_way 2
cells result_type 32            -- 0 until the first `^`
cells result_at 32
cells end_label 32

-- Turns `tree` into code. The value is what it gives.
proc translate {
  cells frame 32
  enter frame 32
  copy frame tree 32
  assign value_type 0 32
  assign value_number 0 32
  clear value_is_known
  loop {
    cells kind 32
    cells is
    cells other
    get_tree kind 32 frame KIND
    is_value is kind IS_NUMBER 32
    if is {
      get_tree value_number 32 frame CONTENT
      copy value_type int_type 32
      set value_is_known
      leave one
    }
    is_value is kind IS_NAME 32
    is_value other kind IS_HOLE 32
    or is is other
    if is {
      call translate_name
      leave one
    }
    is_value is kind IS_TEXT 32
    if is {
      call translate_text
      leave one
    }
    is_value is kind IS_CODE 32
    if is {
      get_tree block_at 32 frame BEGINS_AT
      call translate_block
      assign value_type 0 32
      leave one
    }
    call translate_pattern
    leave one
  }
  exit frame 32
}

-- Sets `wanted_name` to the name of a tree that is a name or a hole.
proc take_name_of_tree {
  cells kind 32
  cells is
  get_tree wanted_name 32 tree CONTENT
  get_tree kind 32 tree KIND
  is_value is kind IS_HOLE 32
  if is { set wanted_name.16 }
}
proc say_name {
  cells name 32
  copy name wanted_name 32
  clear name.16
  say t_quote
  if wanted_name.16 { say t_hole }
  say_word name
  say t_quote
}
proc not_defined {
  get_tree position 32 tree BEGINS_AT
  call begin_problem
  call say_name
  say t_not_defined
  call end_problem
}
proc translate_name {
  cells known 32
  call take_name_of_tree
  call find_binding
  if is_unbound { call not_defined }
  get_binding value_type 32 binding BOUND_TYPE
  get_binding value_at 32 binding BOUND_AT
  get_binding value_number 32 binding KNOWN_NUMBER
  get_binding known 32 binding IS_KNOWN
  copy value_is_known known 1
  if value_is_known { } else {
    get_tree position 32 tree BEGINS_AT
    call check_time
  }
}

-- A variable of a line with `#` has its cells in base, the others in the
-- program. Neither can see the cells of the other.
text t_only_now " was made while compiling, the program can not see it"
text t_only_later " only exists when the program runs"
proc check_time {
  cells made 32
  cells is
  get_binding made 32 binding MADE_NOW
  is_same is made now 1
  if is { } else {
    call begin_problem
    call say_name
    if now { say t_only_later } else { say t_only_now }
    call end_problem
  }
}

-- Like `translate`, but there has to be a value.
proc translate_value {
  cells frame 32
  cells is
  enter frame 32
  copy frame tree 32
  call translate
  is_zero is value_type 32
  if is {
    get_tree position 32 frame BEGINS_AT
    fail t_no_value
  }
  exit frame 32
}

-- Runs through the block that begins at `block_at`, statement by statement. Each
-- one is read when it is its turn, because the ones before it may have made new
-- names.
proc translate_block {
  cells frame 64
  const old_tree = frame
  const after = frame.32
  cells is
  enter frame 64
  copy old_tree next_tree 32
  return_to block_at
  loop {
    call next_token
    loop {
      not is token_end
      leave is
      call next_token
    }
    is_token is w_end
    leave is
    call parse_statement
    copy after token_at 32
    call translate
    copy next_tree old_tree 32
    return_to after
    is_token is w_end
    leave is
  }
  exit frame 64
}

-- The types of the values that a pattern got, for a message.
cells problem_pattern 32
proc say_pattern {
  cells part 16
  cells at 32
  cells is
  cells word 32
  field_at at patterns 9 PATTERN_BITS problem_pattern 8
  load_all part at 16 4
  is_value is part.13 FIXED 3
  if is { } else {
    set at.4
    load_all part at 16 4
  }
  copy word part WORD_BITS
  say_quoted word
}

-- Values that wait until all values of a call are there. They look like bindings.
cells arguments (256 * 1024)
cells next_argument 32 = 1
cells first_argument 32 = 1     -- of the call that is being made
cells argument 32
macro get_argument d n field { get d n arguments 8 BINDING_BITS argument field }
proc add_argument {
  cells known 32
  take_entry argument next_argument BINDING_BITS too_many_names
  put arguments 8 BINDING_BITS argument BOUND_TYPE value_type 32
  put arguments 8 BINDING_BITS argument BOUND_AT value_at 32
  copy known value_is_known 1
  put arguments 8 BINDING_BITS argument IS_KNOWN known 32
  put arguments 8 BINDING_BITS argument KNOWN_NUMBER value_number 32
}
proc take_argument {
  cells known 32
  get_argument value_type 32 BOUND_TYPE
  get_argument value_at 32 BOUND_AT
  get_argument value_number 32 KNOWN_NUMBER
  get_argument known 32 IS_KNOWN
  copy value_is_known known 1
}

-- `x + (x <~ 5)` has to use the old x. So before the cells from `row_to` on are
-- changed, all waiting values that lie there get cells of their own.
proc save_arguments {
  cells first 32
  cells end 32
  cells sizes 32
  cells is
  cells is_there
  copy first row_to 32
  copy sizes row_size 32
  add end first sizes 32 is
  assign argument 1 32
  loop {
    cells type 32
    cells argument_end 32
    is_same is argument next_argument 32
    leave is
    call take_argument
    get_type row_size 32 value_type TYPE_SIZE
    add argument_end value_at row_size 32 is
    is_less is value_at end 32
    is_less is_there first argument_end 32
    and is_there is_there is
    not is value_is_known
    and is_there is_there is
    if is_there {
      copy wanted_cells row_size 32
      call allocate
      put arguments 8 BINDING_BITS argument BOUND_AT new_cells 32
      emit_row COPY_ROW new_cells value_at nought row_size
    }
    step argument 0 32 is
  }
  copy row_to first 32
  copy row_size sizes 32
}

proc does_not_know {
  cells is
  copy argument first_argument 32
  call begin_problem
  call say_pattern
  say t_does_not_know
  loop {
    cells type 32
    get_argument type 32 BOUND_TYPE
    say_type type
    step argument 0 32 is
    is_same is argument next_argument 32
    leave is
    say t_and
  }
  call end_problem
}

-- The newest meaning that fits the types. One from a type wants that type in every
-- hole.
proc choose_meaning {
  cells is
  copy seen_pattern problem_pattern 32
  assign seen_meaning 0 32
  loop {
    cells wanted_type 32
    call see_next
    copy meaning seen_meaning 32
    is_zero is meaning 32
    if is { call does_not_know }
    get_meaning wanted_type 32 meaning OWNER
    is_zero is wanted_type 32
    leave is
    copy argument first_argument 32
    loop {
      cells type 32
      is_same is argument next_argument 32
      leave is
      get_argument type 32 BOUND_TYPE
      is_same is type wanted_type 32
      not is is
      leave is
      step argument 0 32 is
    }
    is_same is argument next_argument 32
    leave is
  }
}

-- What a locked pattern uses sees only what was there before the lock. If it is
-- used by another one, the older of the two locks counts.
proc change_view {
  cells locked 32
  cells is
  cells other
  get_pattern locked 32 problem_pattern LOCKED
  is_zero is locked 32
  not is is
  is_less other locked view 32
  and is is other
  if is { copy view locked 32 }
}

-- Some core words need more than the values of their holes, so they are asked
-- before these are known. For the others the types decide who is meant.
cells takes_values
proc look_for_values {
  cells is
  set takes_values
  is_less is give_number core_number 32
  if is { clear takes_values }
}

proc translate_pattern {
  cells frame 192
  const node = frame
  const pattern_now = frame.32
  const child = frame.64
  const old_first = frame.96
  const old_next = frame.128
  const gives = frame.160
  const old_view = frame.161
  cells number 32
  cells is
  enter frame 192
  copy node tree 32
  get_tree pattern_now 32 node CONTENT
  first_meaning meaning pattern_now
  get_meaning core_number 32 meaning CORE_WORD
  clear gives
  call look_for_values
  if takes_values {
    copy old_first first_argument 32
    copy old_next next_argument 32
    get_tree child 32 node FIRST
    loop {
      is_zero is child 32
      leave is
      copy tree child 32
      call translate_value
      call add_argument
      get_tree child 32 child SIBLING
    }
    copy first_argument old_next 32
    copy problem_pattern pattern_now 32
    get_tree position 32 node BEGINS_AT
    call choose_meaning
    get_meaning core_number 32 meaning CORE_WORD
    is_zero is core_number 32
    if is {
      get_meaning number 32 meaning IS_BLOCK
      copy old_view view 11
      call change_view
      if number { call call_block } else { call copy_line }
      copy view old_view 11
    } else {
      is_same gives core_number give_number 32
      call translate_core_word
    }
    copy first_argument old_first 32
    copy next_argument old_next 32
  } else { call translate_core_word }
  copy is_give gives 1
  exit frame 192
}
