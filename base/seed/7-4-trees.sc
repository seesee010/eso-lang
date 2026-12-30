-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7, trees: which patterns a statement is made of.
--
-- `parse` begins at the current token and stops at the first one that does not
-- belong to it. `tree` is the result, or 0 if nothing fits.

-- Fields of a tree.
const TREE_BITS = 13
const STATEMENT_BITS = 12       -- the trees behind these are kept, see 7-7
const KEPT_TREES = 4096
const MOST_KEPT = 2048
const KIND = 0
const CONTENT = 1               -- a number, word or pattern, depending on the kind
const FIRST = 2                 -- the first child
const SIBLING = 3               -- the next child of the same tree
const BEGINS_AT = 4             -- its first token
cells trees (256 * (KEPT_TREES + MOST_KEPT))
cells next_tree 32 = 1
cells tree 32
macro get_tree d n tree field { get d n trees 8 TREE_BITS tree field }
macro put_tree tree field a n { put trees 8 TREE_BITS tree field a n }

-- Kinds of trees. They are numbers from 1 to 5.
const IS_NUMBER = 1
const IS_NAME = 2
const IS_HOLE = 3
const IS_CODE = 4               -- a block, which is not read yet
const IS_PATTERN = 5
const IS_TEXT = 6

-- What names stand for right now. A name of a hole has cell 16 set, so `$a` and
-- `a` are different.
const BINDING_BITS = 10
const BOUND_NAME = 0
const BOUND_TYPE = 1
const BOUND_AT = 2              -- its first cell
const IS_KNOWN = 3              -- the value is known now and needs no cells
const KNOWN_NUMBER = 4
const BOUND_SINCE = 5           -- where it was made
const IS_LENT = 6               -- it belongs to somebody else
const MADE_NOW = 7              -- it lives while compiling, not in the program
cells bindings (256 * 1024)
cells now                       -- the statement has a `#` in front
cells next_binding 32 = 1
cells first_binding 32 = 1      -- older ones can not be seen from here
macro get_binding d n binding field { get d n bindings 8 BINDING_BITS binding field }
macro put_binding binding field a n { put bindings 8 BINDING_BITS binding field a n }

cells wanted_name 32
cells binding 32
cells is_unbound
proc find_binding {
  copy binding next_binding 32
  loop {
    cells name 32
    cells is
    is_same is_unbound binding first_binding 32
    leave is_unbound
    step_back binding 0 32
    get_binding name 32 binding BOUND_NAME
    is_same is name wanted_name 32
    leave is
  }
}

text statement_too_long "this statement is too long"

-- Makes `tree`. Its cells may still hold an older one.
cells new_kind 32
cells new_content 32
cells new_first 32
cells new_begin 32
proc add_tree {
  cells none 32
  take_entry tree next_tree STATEMENT_BITS statement_too_long
  put_tree tree KIND new_kind 32
  put_tree tree CONTENT new_content 32
  put_tree tree FIRST new_first 32
  put_tree tree SIBLING none 32
  put_tree tree BEGINS_AT new_begin 32
}

-- A tree can be part of several patterns until one of them fits. Each has siblings
-- of its own, so each needs a copy.
proc copy_tree {
  cells row 160                 -- the fields above
  cells at 32
  field_at at trees 8 TREE_BITS tree 0
  load_all row at 160 8
  assign row.96 0 32
  take_entry tree next_tree STATEMENT_BITS statement_too_long
  field_at at trees 8 TREE_BITS tree 0
  store_all at row 160 8
}

-- A hole ends where the next fixed text of its pattern begins. The field STOP of
-- that word holds how many brackets were open then, plus one, because the text
-- does not count inside of other brackets.
const STOP = 6
cells bracket_level 32 = 1
cells stop_word 32

-- Whether a hole that is being filled ends at the current token.
cells is_stop
proc look_for_stop {
  cells stop_level 32
  set is_stop
  if token_end { } else {
    get_word stop_level 32 token_word STOP
    is_same is_stop stop_level bracket_level 32
  }
}

-- The token that fitted nowhere, as far behind as possible.
cells stuck_at 32
proc note_stuck {
  cells is_further
  is_less is_further stuck_at token_at 32
  if is_further { copy stuck_at token_at 32 }
  assign tree 0 32
}

-- base.eso does not see the patterns of the program. Others do not see what is too
-- new for their view, and what has been replaced. That could have another level.
macro look_for_hidden d pattern {
  cells other 32
  cells is
  get_pattern other 32 pattern BORN
  if is_base { is_zero d other 32 } else {
    is_less d other view 32
    get_pattern other 32 pattern CHILD
    is_zero is other 32
    if is { } else {
      get_pattern other 32 other BORN
      is_less is other view 32
      if is { clear d }
    }
  }
  not d d
}

cells match_pattern 32
cells match_left 32

-- A place can be read many times, once for each pattern that might fit around it.
-- So `parse` notes what it found. What it finds depends on `wanted`, on the brackets
-- and on the words that end a hole. Each set of these words has a number.
const SET_BITS = 10
const SMALLER_SET = 0
const ADDED_WORD = 1
const ADDED_LEVEL = 2
cells wanted 32
cells sets (128 * 1024)
cells next_set 32 = 1
cells stop_set 32
proc add_stop_word {
  cells row 128                 -- the fields above
  cells is
  copy row stop_set 32
  copy row.32 stop_word 32
  copy row.64 bracket_level 32
  assign stop_set 1 32
  loop {
    cells other 128
    cells at 32
    field_at at sets 7 SET_BITS stop_set 0
    is_same is stop_set next_set 32
    if is {
      take_entry stop_set next_set SET_BITS statement_too_long
      store_all at row 128 7
    }
    leave is
    load_all other at 128 7
    is_same is other row 128
    leave is
    step stop_set 0 32 is
  }
}

const NOTE_BITS = 10
const NOTED_TREE = 5
const NOTED_END = 6             -- the token after it
cells notes (256 * 1024)
cells statement_number 32       -- a note is only good for the same statement
cells noted 160                 -- what all depends on, the fields before NOTED_TREE
cells note 32
proc find_note {
  copy noted token_at 32
  copy noted.32 wanted 32
  copy noted.64 stop_set 32
  copy noted.96 bracket_level 32
  copy noted.128 statement_number 32
  assign note 0 32
  -- The lower bits of the set are the ones that differ.
  repeat i NOTE_BITS {
    xor note.i token_at.3.i wanted.i
    xor note.i note.i stop_set.(NOTE_BITS - 1 - i)
  }
}

-- What binds at least as strong as `wanted`, or 0 for everything.
const UNIT = 100
proc parse {
  cells old 160
  cells at 32
  cells is
  call find_note
  field_at at notes 8 NOTE_BITS note 0
  load_all old at 160 8
  is_same is old noted 160
  if is {
    cells end 32
    get tree 32 notes 8 NOTE_BITS note NOTED_TREE
    get end 32 notes 8 NOTE_BITS note NOTED_END
    return_to end
  } else { call parse_new }
}
proc parse_new {
  cells frame 160
  const start = frame.128
  const least = frame
  const left = frame.32
  const candidate = frame.64
  const begin = frame.96
  cells at 32
  enter frame 160
  copy least wanted 32
  copy start token_at 32
  call parse_unit
  copy left tree 32
  loop {
    cells is
    is_zero is left 32
    leave is
    call look_for_stop
    leave is_stop
    copy begin token_at 32
    get_word candidate 32 token_word CONTINUES
    loop {
      cells level 32
      is_zero is candidate 32
      leave is
      get_pattern level 32 candidate LEVEL
      is_less is level least 32
      cells is_hidden
      look_for_hidden is_hidden candidate
      or is is is_hidden
      if is { } else {
        copy match_left left 32
        copy match_pattern candidate 32
        call match
        is_zero is tree 32
        not is is
        leave is
        return_to begin
      }
      get_pattern candidate 32 candidate NEXT
    }
    is_zero is candidate 32
    leave is
    copy left tree 32
  }
  copy tree left 32
  copy wanted least 32
  copy begin token_at 32
  copy token_at start 32
  call find_note
  copy token_at begin 32
  field_at at notes 8 NOTE_BITS note 0
  store_all at noted 160 8
  put notes 8 NOTE_BITS note NOTED_TREE tree 32
  put notes 8 NOTE_BITS note NOTED_END token_at 32
  exit frame 160
}

-- Something that needs no operator: a number, a name, brackets, a block, or a
-- pattern that begins with text.
proc parse_unit {
  cells frame 64
  const candidate = frame
  const begin = frame.32
  enter frame 64
  copy begin token_at 32
  copy new_begin token_at 32
  assign new_first 0 32
  copy new_content token_word 32
  assign tree 0 32
  loop {
    cells is_number_token
    cells is_hole
    cells is_block
    cells is_open
    cells is_variable
    cells is
    call look_for_stop
    leave is_stop
    is_token is_hole w_hole
    if is_hole {
      call next_token
      is_value is token NAME 3
      and is is token_glued
      if is { } else { copy position token_at 32; fail expected_name }
      copy new_content token_word 32
      assign new_kind IS_HOLE 32
      call add_tree
      call next_token
    }
    leave is_hole
    is_token is_block w_begin
    if is_block {
      call skip_block
      assign new_kind IS_CODE 32
      call add_tree
      call next_token
    }
    leave is_block
    is_token is_open w_open
    if is_open {
      call parse_brackets
      -- The brackets have used this cell too.
      set is_open
    }
    leave is_open
    -- A variable wins against a pattern with the same name.
    copy wanted_name token_word 32
    call find_binding
    not is_variable is_unbound
    if is_variable { call add_name }
    leave is_variable
    get_word candidate 32 token_word STARTS
    loop {
      is_zero is candidate 32
      leave is
      look_for_hidden is candidate
      if is { } else {
        assign match_left 0 32
        copy match_pattern candidate 32
        call match
        is_zero is tree 32
        not is is
        leave is
        return_to begin
      }
      get_pattern candidate 32 candidate NEXT
    }
    is_zero is candidate 32
    not is is
    leave is
    is_value is_number_token token NUMBER 3
    if is_number_token {
      copy new_content number 32
      copy new_begin token_at 32
      assign new_first 0 32
      assign new_kind IS_NUMBER 32
      call add_tree
      call next_token
    }
    leave is_number_token
    is_value is_number_token token TEXT 3
    if is_number_token {
      copy new_content token_word 32
      copy new_begin token_at 32
      assign new_first 0 32
      assign new_kind IS_TEXT 32
      call add_tree
      call next_token
    }
    leave is_number_token
    -- A new name. Whether that is fine depends on what it is used for.
    is_value is token NAME 3
    if is { call add_name } else { call note_stuck }
    leave one
  }
  is_zero is_stop tree 32
  if is_stop { call note_stuck }
  exit frame 64
}

proc add_name {
  copy new_begin token_at 32
  copy new_content token_word 32
  assign new_first 0 32
  assign new_kind IS_NAME 32
  call add_tree
  call next_token
}

-- `(` is the current token.
text no_bracket_end "this bracket does not end"
proc parse_brackets {
  cells frame 32
  cells is
  enter frame 32
  copy frame token_at 32
  step bracket_level 0 32 is
  call next_token
  assign wanted 0 32
  call parse
  is_token is w_close
  if is { call next_token } else {
    if token_end { copy position frame 32; fail no_bracket_end }
    call note_stuck
  }
  step_back bracket_level 0 32
  exit frame 32
}

cells four 3 = 4

-- Fits a pattern to what follows. For a pattern that begins with a hole,
-- `match_left` is what goes in there. Gives the tree, or 0.
proc match {
  cells frame 256
  const pattern_now = frame
  const old_set = frame.207      -- 32 cells
  const stop_now = frame.160
  const first = frame.32
  const last = frame.64
  const begin = frame.96
  const old_stop = frame.128
  const index = frame.192
  const level = frame.196        -- 8 cells
  const has_left = frame.204
  const has_stop = frame.205
  const stays_open = frame.206
  cells at 32
  cells is
  enter frame 256
  copy pattern_now match_pattern 32
  copy old_set stop_set 32
  copy first match_left 32
  copy last match_left 32
  copy begin token_at 32
  is_zero is first 32
  not has_left is
  assign index 0 4
  if has_left {
    copy tree first 32
    call copy_tree
    copy first tree 32
    copy last tree 32
    step index 0 4 is
    get_tree begin 32 first BEGINS_AT
  }
  loop {
    cells part 16
    cells is_end
    cells is_fixed
    field_at at patterns 9 PATTERN_BITS pattern_now 8
    copy at.4 index 4
    load_all part at 16 4
    step index 0 4 is
    is_value is_end part.13 NOTHING 3
    if is_end {
      assign new_kind IS_PATTERN 32
      copy new_content pattern_now 32
      copy new_first first 32
      copy new_begin begin 32
      call add_tree
    }
    leave is_end
    is_value is_fixed part.13 FIXED 3
    if is_fixed {
      is_same is_fixed part token_word WORD_BITS
      not is token_end
      and is_fixed is_fixed is
      if is_fixed { call next_token } else { call note_stuck }
      not is is_fixed
    } else {
      cells following 16
      cells is_rest_hole
      field_at at patterns 9 PATTERN_BITS pattern_now 8
      copy at.4 index 4
      load_all following at 16 4
      -- A hole with `..` takes everything.
      is_less is_rest_hole four part.13 3
      is_value has_stop following.13 FIXED 3
      get_pattern wanted 32 pattern_now LEVEL
      step wanted 0 32 is
      if has_stop { assign wanted 1 32 } else {
        if has_left { } else { assign wanted UNIT 32 }
      }
      if is_rest_hole { assign wanted 0 32 }
      if has_stop {
        assign stop_word 0 32
        copy stop_word following WORD_BITS
        copy stop_now stop_word 32
        get_word old_stop 32 stop_word STOP
        is_same is old_stop bracket_level 32
        if is { } else {
          put_word stop_word STOP bracket_level 32
          call add_stop_word
        }
      }
      call parse
      if has_stop { put_word stop_now STOP old_stop 32 }
      copy stop_set old_set 32
      is_zero is tree 32
      if is { } else {
        call copy_tree
        is_zero is first 32
        if is { copy first tree 32 } else { put_tree last SIBLING tree 32 }
        copy last tree 32
        clear is
      }
    }
    leave is
  }
  exit frame 256
}
