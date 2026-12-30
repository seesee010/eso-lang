-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7, files: goes through a file from the top to the bottom. Definitions are
-- remembered, what has a `#` runs at once, and the rest is kept for level 9.

text t_no_end "'}' closes nothing"
text t_no_core "the core does not know this word"
text t_only_base "only base can use '!cc>'"
text t_no_type "a type is written like '<name>' and has a size from 1 to 64"
text t_type_in_type "a type can not be inside of a type"
text t_only_definitions "only definitions can be inside of a type"
text t_no_other_hole "only base can use '$&' and '$*' for now"
text t_not_for_types "this can not mean something else for a type"
text t_other_size "this type has another size already"
text t_too_many_types "too many types"

cells is_c                      -- C begins here, see 9-c-blocks
cells lock_symbol 32            -- `=!=`, as soon as base.eso has defined it

text t_int "int"; cells w_int 32; know w_int t_int
text t_bit "bit"; cells w_bit 32; know w_bit t_bit
text t_str "str"; cells w_str 32; know w_str t_str

-- The statement at the current token, which is a definition. Afterwards the
-- current token is the end of it.
proc define_code {
  cells is
  cells flag 32
  call read_left_side
  call find_pattern
  call look_for_c
  if is_c { call refuse_known }
  call next_token
  copy flag token_at 32
  is_zero is owner 32
  if is { } else {
    -- `x <~ 3` can not ask for the type of x before it knows what to do.
    first_meaning meaning pattern
    get_meaning core_number 32 meaning CORE_WORD
    call look_for_values
    if takes_values { } else { fail t_not_for_types }
  }
  call add_meaning
  put_meaning meaning DEFINED_AT flag 32
  put_meaning meaning BODY flag 32
  is_token is w_core
  if is { call define_core_word } else { call define_meaning }
}
proc define_meaning {
  cells is
  cells flag 32
  call refuse_other_holes
  if is_c { call define_c } else {
    if token_end { fail_here t_line_end }
    is_token is w_begin
    assign flag 0 32
    copy flag is 1
    put_meaning meaning IS_BLOCK flag 32
    if is {
      call skip_block
      call next_token
    } else { call skip_statement }
  }
  call look_for_end
  if at_end { } else { call no_sense }
  call share_meaning
}
-- A type of the program can be used by base.eso, and then its own definitions
-- count. So they are added there too. What a program adds to `<int>` is not, because
-- base.eso has its own idea of that. Finished code of base.eso stays good, because
-- its only definition with a block is for `<int>`.
cells next_program_type 32      -- all types before it are from base.eso
macro copy_field field from {
  cells old 32
  get_meaning old 32 from field
  put_meaning meaning field old 32
}
proc share_meaning {
  cells from 32
  cells to 32
  cells older 32
  cells is
  copy from meaning 32
  -- Only the oldest one can be from base.eso.
  copy older pattern 32
  loop {
    is_zero is older 32
    leave is
    copy to older 32
    get_pattern older 32 older PARENT
  }
  get_pattern older 32 to BORN
  is_zero is older 32
  if is { } else { assign to 0 32 }
  is_less is owner next_program_type 32
  if is { assign to 0 32 }
  is_zero is to 32
  if is { } else {
    copy pattern to 32
    call add_meaning
    copy_field BODY from
    copy_field IS_BLOCK from
    copy_field DEFINED_AT from
  }
}
proc define_core_word {
  cells is
  cells flag 32
  is_less is position main_start 32
  if is { } else { fail t_only_base }
  call next_token
  get_word flag 32 token_word CORE_NUMBER
  is_zero is flag 32
  if is { fail t_no_core }
  put_meaning meaning CORE_WORD flag 32
  is_value is flag LOCK 32
  if is { copy lock_symbol new_parts WORD_BITS }
  call next_token
}
proc refuse_other_holes {
  repeat i 15 {
    cells is
    cells kind 3
    copy kind new_parts.(16 * i + 13) 3
    -- The same with `..` is 3 more.
    is_value is kind PLACE 3
    if is { fail t_no_other_hole }
    is_value is kind CODE 3
    if is { fail t_no_other_hole }
    is_value is kind (PLACE + REST) 3
    if is { fail t_no_other_hole }
    is_value is kind (CODE + REST) 3
    if is { fail t_no_other_hole }
  }
}

-- `<int> :=> [32] { ... }`, where `[` is the current token.
proc define_type {
  cells is
  cells begin 32
  cells word 32
  cells sizes 32
  cells above 32 = 65
  cells flag 32
  cells type 32
  is_value is part_count 3 32
  if is { } else { fail t_no_type }
  copy word new_parts.16 WORD_BITS
  call next_token
  is_value is token NUMBER 3
  copy sizes number 32
  is_less flag sizes above 32
  and is is flag
  is_zero flag sizes 32
  not flag flag
  and is is flag
  if is { } else { fail t_no_type }
  call next_token
  is_token is w_size_end
  if is { } else { fail t_no_type }
  call next_token
  is_token is w_begin
  if is { } else { fail t_no_type }
  -- A type that exists gets more definitions, for example `<int>`.
  assign type 1 32
  loop {
    cells other 32
    is_same is type next_type 32
    if is {
      take_entry type next_type TYPE_BITS t_too_many_types
      put_type type TYPE_NAME word 32
      put_type type TYPE_SIZE sizes 32
    }
    leave is
    get_type other 32 type TYPE_NAME
    is_same is other word 32
    if is {
      get_type other 32 type TYPE_SIZE
      is_same flag other sizes 32
      if flag { } else { fail_here t_other_size }
    }
    leave is
    step type 0 32 is
  }
  is_same is word w_int WORD_BITS
  if is { copy int_type type 32 }
  is_same is word w_bit WORD_BITS
  if is { copy bit_type type 32 }
  is_same is word w_str WORD_BITS
  if is { copy str_type type 32 }
  if is_base { copy next_program_type next_type 32 }
  call add_meaning
  put_meaning meaning BODY type 32
  assign flag TYPE 32
  put_meaning meaning CORE_WORD flag 32
  copy owner type 32
  copy begin token_at 32
  call next_token
  loop {
    is_token is w_end
    leave is
    is_value is token END_OF_FILE 3
    if is { copy position begin 32; fail no_block_end }
    if token_end { call next_token } else {
      call look_for_definition
      if is_definition { } else { fail t_only_definitions }
      call define_code
    }
  }
  assign owner 0 32
  call next_token
}

-- Whether the right side of the definition at the current token begins with `[`.
cells is_type
proc look_for_type {
  cells begin 32
  copy begin token_at 32
  set is_left_side
  return_to begin
  loop {
    is_token is_type w_define
    leave is_type
    is_token is_type w_define_all
    leave is_type
    call next_token
  }
  call next_token
  is_token is_type w_size
  clear is_left_side
  return_to begin
}

proc run_statement {
  cells after 32
  set now
  call next_token
  assign give_way NOWHERE 2
  assign uses 0 USE_BITS
  call parse_statement
  copy after token_at 32
  call translate
  emit 'e' nought nought nought
  call run_code
  assign next_tree 1 32
  call make_room
  return_to after
}

-- Whether the current token is `=!=`. What follows is the text of patterns and no
-- expression, so base has to know the line before it reads the rest.
proc look_for_lock {
  cells number 32
  get_word number 32 token_word STARTS
  get_pattern number 32 number MEANINGS
  get_meaning number 32 number CORE_WORD
  is_value is_lock number LOCK 32
}

-- Any line outside of blocks, which begins at `statement_at`.
proc run_line {
  cells is
  -- Definitions work the same with a `#`.
  is_token is w_now
  if is { call next_token }
  call look_for_definition
  if is_definition { } else { return_to statement_at }
  if is_definition {
    call look_for_type
    if is_type {
      call read_left_side
      call find_pattern
      call next_token
      call define_type
    } else { call define_code }
  } else {
    is_token is w_now
    if is { call next_token }
    call look_for_lock
    if is_lock { call lock_line } else {
      return_to statement_at
      is_token is w_now
      if is { call run_statement } else { call program_statement }
    }
  }
}

proc run_file {
  cells is
  call next_token
  loop {
    is_value is token END_OF_FILE 3
    leave is
    if token_end { call next_token } else {
      copy statement_at token_at 32
      is_token is w_end
      if is { copy position token_at 32; fail t_no_end }
      call look_for_header
      if is_c { call include_header } else { call run_line }
      call look_for_end
      if at_end { } else { call no_sense }
    }
  }
}
