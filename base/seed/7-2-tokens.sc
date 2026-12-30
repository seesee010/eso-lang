-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7, tokens: what a statement is made of. Unlike a word of level 4, a row of
-- symbols ends where the longest known symbol ends. `?>$` is `?>` and `$`, as
-- long as nobody has invented `?>$`.

const END_OF_LINE = 0           -- or a `;`
const END_OF_FILE = 1
const NAME = 2
const NUMBER = 3
const TEXT = 4
const SYMBOL = 5
const BRACKET = 6

cells token 3
cells token_word 32
cells token_glued               -- nothing stands before it
cells token_end                 -- the end of a line or file

-- What a lock protects sees only what was there before. Meanings are numbered in
-- the order of the file, so a view is the number of the first one that is too new.
const EVERYTHING = 1024         -- 2^MEANING_BITS
cells view 32 = EVERYTHING

-- Fields of a word: since which meaning a pattern has it as a symbol, and whether
-- one of base.eso does. What a program invents does not change how base.eso is read.
const IS_PART = 2
const IS_BASE_PART = 7

-- The left side of a definition may invent symbols, so nobody can know where they
-- end. There, a row of symbols only ends before a `$` or `:=>`.
cells is_left_side
cells at_define
proc look_for_define {
  cells third 8
  cells at 32
  cells is
  is_character at_define character ':'
  is_character is ahead '='
  and at_define at_define is
  if at_define {
    copy at ahead_at 32
    step at 3 32 is
    load_all third at 8 3
    is_character at_define third '>'
  }
}
-- `!cc>` is the only symbol with letters in it.
cells at_core
proc look_for_core {
  cells third 8
  cells fourth 8
  cells at 32
  cells is
  is_character at_core character '!'
  is_character is ahead 'c'
  and at_core at_core is
  if at_core {
    copy at ahead_at 32
    step at 3 32 is
    load_all third at 8 3
    is_character at_core third 'c'
    if at_core {
      step at 3 32 is
      load_all fourth at 8 3
      is_character at_core fourth '>'
    }
  }
}
proc read_new_symbol {
  cells is
  call look_for_define
  is_character is character '$'
  if at_define {
    repeat i 3 { call take }
    is_character is character '>'
    if is { call take }
  } else {
    if is {
      -- `$`, `$&` or `$*`
      call take
      is_character is character '&'
      if is { call take } else {
        is_character is character '*'
        if is { call take }
      }
    } else {
      loop {
        call take
        is_in is symbols character
        not is is
        leave is
        call look_for_comment
        leave at_comment
        is_character is character '$'
        leave is
        call look_for_define
        leave at_define
      }
    }
  }
  call find_word
}

proc read_known_symbol {
  cells best 32
  cells best_position 32
  cells found
  cells reads_base
  cells since 32
  is_less reads_base position main_start 32
  clear found
  loop {
    cells is
    call take
    call look_up
    if is_new { } else {
      if reads_base { get_word is 1 word IS_BASE_PART } else {
        cells is_part
        get_word since 32 word IS_PART
        is_zero is_part since 32
        not is_part is_part
        is_less is since view 32
        and is is is_part
      }
      if is {
        set found
        copy best word 32
        copy best_position position 32
      }
    }
    is_in is symbols character
    not is is
    leave is
    call look_for_comment
    leave at_comment
  }
  if found {
    copy word best 32
    copy free start 32
    go_to best_position
  } else { call find_word }
}

proc next_token {
  cells before 32
  cells is
  copy before position 32
  set lines_count
  call ignore
  copy token_at position 32
  is_same token_glued before position 32
  clear token_end
  loop {
    if done {
      assign token END_OF_FILE 3
      set token_end
      assign word 0 32
    }
    leave done
    is_character is character '\n'
    if is { } else { is_character is character ';' }
    if is {
      assign token END_OF_LINE 3
      set token_end
      assign word 0 32
      call advance
    }
    leave is
    is_in is symbols character
    if is {
      assign token SYMBOL 3
      copy start free 32
      assign hash 0 HASH_BITS
      call look_for_core
      if at_core {
        repeat i 4 { call take }
        call find_word
      } else {
        if is_left_side { call read_new_symbol } else { call read_known_symbol }
      }
    }
    leave is
    is_in is singles character
    if is { assign token BRACKET 3; call read_word }
    leave is
    is_character is character '"'
    if is { assign token TEXT 3; call read_word }
    leave is
    assign token NAME 3
    is_in is digits character
    call read_word
    if is {
      call read_number
      if is_number { assign token NUMBER 3 }
    }
    leave one
  }
  copy token_word word 32
}

-- Goes back to a token that began there.
macro return_to at { go_to at; call next_token }

-- The words that base itself has to know.
text t_define ":=>";      cells w_define 32;      know w_define t_define
text t_define_all ":=>>"; cells w_define_all 32;  know w_define_all t_define_all
text t_hole "$";          cells w_hole 32;        know w_hole t_hole
text t_place "$&";        cells w_place 32;       know w_place t_place
text t_code "$*";         cells w_code 32;        know w_code t_code
text t_begin "{";         cells w_begin 32;       know w_begin t_begin
text t_end "}";           cells w_end 32;         know w_end t_end
text t_open "(";          cells w_open 32;        know w_open t_open
text t_close ")";         cells w_close 32;       know w_close t_close
text t_size "[";          cells w_size 32;        know w_size t_size
text t_size_end "]";      cells w_size_end 32;    know w_size_end t_size_end
text t_now "#";           cells w_now 32;         know w_now t_now
text t_core "!cc>";       cells w_core 32;        know w_core t_core
text t_z "z";             cells w_z 32;           know w_z t_z
text t_like "like";       cells w_like 32;        know w_like t_like

put_word w_hole IS_PART one 1
put_word w_hole IS_BASE_PART one 1
put_word w_now IS_PART one 1
put_word w_now IS_BASE_PART one 1
put_word w_core IS_PART one 1
put_word w_core IS_BASE_PART one 1

macro is_token d word { is_same d token_word word WORD_BITS }

text no_block_end "this block does not end"

-- Goes from the `{` that is the current token to the `}` that belongs to it.
proc skip_block {
  cells depth 16
  cells begin 32
  cells old_side
  copy old_side is_left_side 1
  set is_left_side
  copy begin token_at 32
  assign depth 1 16
  loop {
    cells is
    cells over
    call next_token
    is_value is token END_OF_FILE 3
    if is { copy position begin 32; fail no_block_end }
    is_token is w_begin
    if is { step depth 0 16 over }
    is_token is w_end
    if is { step_back depth 0 16 }
    is_zero is depth 16
    leave is
  }
  copy is_left_side old_side 1
}

-- Whether a token ends the statement: a line end, or the `}` of the block around.
cells at_end
proc look_for_end {
  is_token at_end w_end
  or at_end at_end token_end
}
-- Goes to the end of the statement.
proc skip_statement {
  cells is
  set is_left_side
  loop {
    call look_for_end
    leave at_end
    is_token is w_begin
    if is { call skip_block }
    call next_token
  }
  clear is_left_side
}

-- Whether the statement at the current token is a definition. Stays there.
cells is_definition
proc look_for_definition {
  cells begin 32
  copy begin token_at 32
  set is_left_side
  go_to begin
  loop {
    cells is
    call next_token
    is_token is_definition w_define
    leave is_definition
    is_token is_definition w_define_all
    leave is_definition
    is_token is w_begin
    or is is token_end
    leave is
  }
  clear is_left_side
  return_to begin
}
