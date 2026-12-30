-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7, locks: `=!=` makes a pattern final. Nobody can change it, and what it
-- uses stays for it the way it is now, see `view` in 7-2.
--
-- A lock belongs to the fixed text of a pattern, so nobody can put another one
-- with the same text in front of it. Types are no exception: a meaning that only
-- counts for a new type can still change the level, or have no holes at all.

text t_locked " can not change"
cells blank 8 = ' '

-- Two names need a blank between them, everything else is easier to read without.
proc say_fixed {
  cells was_name
  clear was_name
  say t_quote
  repeat i 15 {
    cells is
    is_zero is fixed.(16 * i) 16
    if is { } else {
      cells name 32
      cells first 8
      cells is_word
      assign name 0 32
      copy name fixed.(16 * i) WORD_BITS
      get_word print_at 32 name 1
      load_all first print_at 8 3
      is_in is_word names first
      and was_name was_name is_word
      if was_name { output blank }
      copy was_name is_word 1
      call print
    }
  }
  say t_quote
}

-- With more text a pattern could win against the lock itself, and a longer symbol
-- could take its place. So `=!=` can not be a part of any other pattern, and no
-- other symbol can begin with it.
cells new_word 32
proc refuse_lock_symbol {
  cells at 32
  cells other_at 32
  get_word at 32 lock_symbol 1
  get_word other_at 32 new_word 1
  loop {
    cells letter 8
    cells other 8
    cells is
    load_all letter at 8 3
    load_all other other_at 8 3
    is_zero is letter 8
    if is {
      problem_at token_at
      say_quoted lock_symbol
      say t_locked
      call end_problem
    }
    is_same is letter other 8
    not is is
    leave is
    step at 3 32 is
    step other_at 3 32 is
  }
}

-- Fails if the pattern in `new_parts` can not be defined.
proc refuse_locked {
  cells wanted_text 256
  cells has_locks
  is_zero has_locks lock_symbol 32
  not has_locks has_locks
  if has_locks {
    repeat i 15 {
      cells is
      is_value is new_parts.(16 * i + 13) FIXED 3
      if is {
        assign new_word 0 32
        copy new_word new_parts.(16 * i) WORD_BITS
        call refuse_lock_symbol
      }
    }
  }
  copy parts_now new_parts 256
  call take_fixed
  copy wanted_text fixed 256
  assign first_word 0 32
  copy first_word fixed WORD_BITS
  first_with_word
  loop {
    cells is
    cells is_free
    cells locked 32
    is_zero is other_pattern 32
    leave is
    get_pattern locked 32 other_pattern LOCKED
    is_zero is_free locked 32
    take_fixed_of other_pattern
    is_same is fixed wanted_text 256
    if is_free { clear is }
    if is {
      problem_at token_at
      call say_fixed
      say t_locked
      call end_problem
    }
    call next_with_word
  }
}

cells ends_at_blank
-- `=!= +` or `=!= { + - }`, where `=!=` is the current token.
proc lock_line {
  cells is
  cells any
  cells begin 32
  copy begin token_at 32
  call next_token
  is_token is w_begin
  copy ends_at_blank is 1
  clear any
  if is {
    call next_token
    loop {
      is_value is token END_OF_FILE 3
      if is { copy position begin 32; fail no_block_end }
      is_token is w_end
      leave is
      if token_end { call next_token } else { call lock_item; set any }
    }
    if any { } else { call no_sense }
    call next_token
  } else {
    if token_end { fail_here t_line_end }
    call lock_item
  }
}

-- Locks all patterns with the name that begins here. The name of a pattern is its
-- text up to the next hole: `+` for `$a + $b`, and `if` for `if $a else $b`. In
-- `{ }` it ends at a blank, otherwise with the line.
proc lock_item {
  cells item 256
  cells count 4
  cells is
  cells found
  copy item nothing_fixed 256
  assign count 0 4
  assign first_word 0 32
  copy first_word token_word WORD_BITS
  loop {
    cells part 16
    cells at 32
    is_value is count MAX_PARTS 4
    if is { fail_here pattern_too_long }
    copy part token_word WORD_BITS
    assign part.13 FIXED 3
    part_at at item count
    store_all at part 16 4
    step count 0 4 is
    call next_token
    call look_for_end
    not is token_glued
    and is is ends_at_blank
    or is is at_end
    leave is
  }
  clear found
  first_with_word
  loop {
    cells locked 32
    is_zero is other_pattern 32
    leave is
    call take_lock_name
    is_same is fixed item 256
    if is {
      set found
      get_pattern locked 32 other_pattern LOCKED
      is_zero is locked 32
      if is { put_pattern other_pattern LOCKED next_meaning 32 }
    }
    call next_with_word
  }
  if found { } else {
    problem_at token_at
    copy fixed item 256
    call say_fixed
    say t_not_defined
    call end_problem
  }
  copy last_lock next_meaning 32
}

-- Sets `fixed` to the name of `other_pattern`.
proc take_lock_name {
  cells at 32
  cells is_over
  field_at at patterns 9 PATTERN_BITS other_pattern 8
  load_all parts_now at 256 8
  clear is_over
  -- The first part can be a hole.
  repeat i 14 {
    cells is
    is_value is parts_now.(16 * i + 29) FIXED 3
    not is is
    or is_over is_over is
    if is_over { assign parts_now.(16 * i + 29) NOTHING 3 }
  }
  call take_fixed
}
