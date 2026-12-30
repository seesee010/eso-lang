-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 9, blocks of C: the meaning after `!c>`. Base does not understand C. It
-- looks for the holes, `$$` and `$none`, and for the end of the block, which is
-- the reason why it has to know quotes and comments. The rest is copied.

text t_c_header "a header is written like '!c< \"stdio.h\"'"
text t_no_header "\"\"";    cells w_no_header 32; know w_no_header t_no_header
text t_c_block "C stands in a block, like '!c> { }'"
text t_no_comment_end "this comment does not end"
text t_c_none "in C, '$none' is not a hole"
text t_c_is_late "C can not run while compiling yet"
text t_none "none";         cells w_none 32;      know w_none t_none
text t_c_bit "c_bit";       cells w_c_bit 32;     know w_c_bit t_c_bit
text t_c_str "c_str";       cells w_c_str 32;     know w_c_str t_c_str
text t_c_type "C only knows <int>, <bit> and <str> for now"
text t_exists " already exists, and C is only for new patterns"

macro say_number n { copy print_me n 32; call print_number }
text out_c_result "eso_r"
text out_c_none "return 1"
text out_c_hole "eso_h"

cells is_c_type
cells one_and_more 3 = 1        -- NOTHING and FIXED are not above it
cells c_is_written              -- the block goes to the output, or is only read
cells c_begin 32                -- its `{`
cells c_names 256               -- the holes that it can use
cells c_depth 32
cells c_result 32               -- the type of `$$`, 0 without a `$$`
cells c_is_cast                 -- `c_result` is what a cast says

-- `!c>` and `!c<` only have a meaning where C can stand. Everywhere else they are
-- three words, as in `!c<5`.
macro look_for_c_at from last {
  cells at 32
  cells letter 8
  cells is
  copy at from 32
  load_all letter at 8 3
  is_character is_c letter '!'
  step at 3 32 is
  load_all letter at 8 3
  is_character is letter 'c'
  and is_c is_c is
  step at 3 32 is
  load_all letter at 8 3
  is_character is letter last
  and is_c is_c is
}
-- After `:=>`. Goes behind the `!c>`, if there is one.
proc look_for_c {
  call ignore
  look_for_c_at position '>'
  if is_c { repeat i 3 { call advance } }
}
-- At the first token of a line. Goes behind the `!c<`, if there is one.
proc look_for_header {
  look_for_c_at token_at '<'
  if is_c {
    go_to token_at
    repeat i 3 { call advance }
  }
}

-- C is only for what is new. A pattern with `..` in a hole is the same as one
-- without, because it can take the place of the other.
proc refuse_known {
  cells wanted_shape 256
  copy parts_now new_parts 256
  call take_shape
  copy wanted_shape parts_now 256
  call take_fixed
  assign first_word 0 32
  copy first_word fixed WORD_BITS
  first_with_word
  loop {
    cells is
    cells at 32
    cells known 32
    is_zero is other_pattern 32
    leave is
    field_at at patterns 9 PATTERN_BITS other_pattern 8
    load_all parts_now at 256 8
    call take_shape
    is_same is parts_now wanted_shape 256
    get_pattern known 32 other_pattern MEANINGS
    if is { } else { assign known 0 32 }
    loop {
      cells from 32
      cells other
      is_zero is known 32
      leave is
      -- A meaning for all types is one for each of them, and without a hole no type
      -- can tell two meanings apart.
      get_meaning from 32 known OWNER
      is_same is from owner 32
      is_zero other from 32
      or is is other
      is_zero other owner 32
      or is is other
      is_zero other hole_count 32
      or is is other
      if is {
        problem_at token_at
        call say_fixed
        say t_exists
        call end_problem
      }
      get_meaning known 32 known NEXT
    }
    call next_with_word
  }
}
-- Makes all holes of `parts_now` equal.
proc take_shape {
  repeat i 15 {
    cells is
    is_less is one_and_more parts_now.(16 * i + 13) 3
    if is { assign parts_now.(16 * i + 13) VALUE 3 }
  }
}

proc pass {
  if c_is_written { output character }
  call advance
}

-- `\` and what belongs to it. A line end can have two characters.
proc pass_escape {
  cells is
  cells other
  call pass
  is_character is character '\r'
  is_character other ahead '\n'
  and is is other
  if is { call pass }
}

-- From one quote to the next. A line end is only fine behind a `\`.
proc pass_quoted {
  cells quote 8
  copy quote character 8
  call pass
  loop {
    cells is
    cells ends
    is_character is character '\\'
    if is { call pass_escape }
    is_character ends character '\n'
    not is is
    and ends ends is
    or ends ends done
    if ends { fail no_end }
    is_same ends character quote 8
    and ends ends is
    call pass
    leave ends
  }
}

-- From `/*` to `*/`, or from `//` to the end of the line.
proc pass_comment {
  cells begin 32
  cells is_line
  copy begin position 32
  is_character is_line ahead '/'
  call pass
  call pass
  loop {
    cells is
    cells other
    if is_line {
      is_character is character '\n'
      or is is done
      leave is
      is_character is character '\\'
      if is { call pass_escape }
    } else {
      if done { copy position begin 32; fail t_no_comment_end }
      is_character is character '*'
      is_character other ahead '/'
      and is is other
      if is { call pass; call pass }
      leave is
    }
    call pass
  }
}

-- `$name`, `$$` or `$none`.
cells is_hole
cells hole_index 32
proc pass_hole {
  cells is
  call advance
  loop {
    is_character is character '$'
    if is {
      call advance
      if c_is_written { say out_c_result } else { call look_at_result }
    }
    leave is
    is_in is names character
    if is { } else { fail expected_name }
    call read_word
    is_same is word w_none WORD_BITS
    if is { if c_is_written { say out_c_none } }
    leave is
    call find_hole
    if is_hole { } else {
      copy wanted_name word 32
      set wanted_name.16
      call begin_problem
      call say_name
      say t_not_defined
      call end_problem
    }
    if c_is_written {
      say out_c_hole
      say_number hole_index
    }
    leave one
  }
}

-- The number of the hole with the name `word`. With two of them the last one
-- counts, as in eso.
proc find_hole {
  cells index 32
  clear is_hole
  assign index 0 32
  repeat i 14 {
    cells is
    is_same is c_names.(16 * i) word WORD_BITS
    if is { set is_hole; copy hole_index index 32 }
    step index 0 32 is
  }
}

-- `$$ = (c_str)` and `$$ = (c_bit)` say what type the result has. Everything
-- else is an <int>. Begins behind the `$$`, and stays there.
proc look_at_result {
  cells begin 32
  cells type 32
  cells is
  copy begin position 32
  is_zero is c_result 32
  if is { copy c_result int_type 32 }
  assign type 0 32
  loop {
    call skip_blanks
    is_character is character '='
    not is is
    leave is
    call advance
    call skip_blanks
    is_character is character '('
    not is is
    leave is
    call advance
    call skip_blanks
    is_in is names character
    not is is
    leave is
    call read_word
    call skip_blanks
    is_character is character ')'
    not is is
    leave is
    is_same is word w_c_bit WORD_BITS
    if is { copy type bit_type 32 }
    is_same is word w_c_str WORD_BITS
    if is { copy type str_type 32 }
    leave one
  }
  go_to begin
  is_zero is type 32
  if is { } else {
    is_same is c_result type 32
    not is is
    and is is c_is_cast
    if is { fail t_two_types }
    copy c_result type 32
    set c_is_cast
  }
}
proc skip_blanks {
  loop {
    cells is
    is_in is blanks character
    not is is
    leave is
    call advance
  }
}

-- From behind the `{` at `c_begin` to the `}` that belongs to it.
proc pass_block {
  assign c_depth 1 32
  go_to c_begin
  call advance
  loop {
    cells is
    cells other
    if done { copy position c_begin 32; fail no_block_end }
    loop {
      is_character is character '"'
      is_character other character '\''
      or is is other
      if is { call pass_quoted }
      leave is
      is_character is ahead '/'
      is_character other ahead '*'
      or is is other
      is_character other character '/'
      and is is other
      if is { call pass_comment }
      leave is
      is_character is character '$'
      if is { call pass_hole }
      leave is
      is_character is character '{'
      if is { step c_depth 0 32 other }
      is_character is character '}'
      if is { step_back c_depth 0 32 }
      is_zero is c_depth 32
      leave is
      call pass
      leave one
    }
    is_zero is c_depth 32
    leave is
  }
}

-- The definition whose `{` should be the current token. Goes to the token behind it.
proc define_c {
  cells is
  cells flag 32 = BLOCK_OF_C
  repeat i 14 {
    is_same is new_names.(16 * i) w_none WORD_BITS
    if is { fail_here t_c_none }
  }
  is_token is w_begin
  if is { } else { fail_here t_c_block }
  -- In a type, all holes have this type.
  copy value_type owner 32
  call look_for_c_type
  is_zero is owner 32
  or is_c_type is_c_type is
  is_zero is hole_count 32
  or is_c_type is_c_type is
  if is_c_type { } else { fail_here t_c_type }
  copy c_begin token_at 32
  copy c_names new_names 256
  assign c_result 0 32
  clear c_is_cast
  clear c_is_written
  call pass_block
  call advance
  put_meaning meaning BODY c_begin 32
  put_meaning meaning IS_BLOCK flag 32
  put_meaning meaning C_GIVES c_result 32
  call next_token
}

-- Entries of a block of C, which only level 9 knows.
const C_HOLE = 'V'              -- its number, its cells, its type
const C_CALL = 'T'              -- the meaning, the cells of the result, its type

proc c_is_late {
  copy position statement_at 32
  fail t_c_is_late
}
const C_IS_LATE = proc c_is_late

-- Like `make_instance`. The code in the program carries the values to C and back.
-- The core can not run C, so the code there is only a message.
proc make_c_instance {
  cells old_begin 32
  cells index 32
  cells number 32 = C_IS_LATE
  cells is
  copy old_begin code_begin 32
  copy code_begin next_code 32
  call add_instance
  assign index 0 32
  copy argument first_argument 32
  loop {
    is_same is argument next_argument 32
    leave is
    call take_argument
    call look_for_c_type
    if is_c_type { } else { call does_not_know }
    get_type wanted_cells 32 value_type TYPE_SIZE
    call allocate
    emit C_HOLE index new_cells value_type
    step index 0 32 is
    step argument 0 32 is
  }
  get_meaning value_type 32 meaning C_GIVES
  put_instance GIVES_TYPE value_type 32
  is_zero is value_type 32
  if is { } else {
    get_type wanted_cells 32 value_type TYPE_SIZE
    call allocate
    put_instance GIVES_AT new_cells 32
  }
  emit C_CALL meaning new_cells value_type
  put_instance CELLS_END next_user 32
  put_instance IS_READY unit 32
  take_down definition next_definition
  put_instance DEFINITION definition 32
  call begin_definition
  call keep_c
  copy next_code code_begin 32
  emit 'c' number nought nought
  emit 'e' nought nought nought
  call append_code
  copy code_begin old_begin 32
}
proc look_for_c_type {
  cells is
  is_same is_c_type value_type int_type 32
  is_same is value_type bit_type 32
  or is_c_type is_c_type is
  is_same is value_type str_type 32
  or is_c_type is_c_type is
}
