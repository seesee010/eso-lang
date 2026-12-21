-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 4: characters become words, and every word gets a number.
--
-- A word is a name (letters, digits, `_` and everything beyond ASCII), a text
-- in quotes, a single bracket, `;` or `,`, or a row of other symbols. The same
-- word always gets the same number. The first one is 1, so 0 means "none".

const WORD_BITS = 14
const TEXT_BITS = 22
const HASH_BITS = 12

cells texts (4 * 1048576)        -- 2^TEXT_BITS, 512 KiB of characters
cells words (64 * 16384)         -- 2^WORD_BITS entries: next word, text
cells first_words (32 * 4096)    -- 2^HASH_BITS lists

cells word 32                    -- what read_word found
cells last_word 32
cells free 32 = texts            -- where the next text goes
cells hash HASH_BITS

cells names 256
add_range names 'a' 'z'
add_range names 'A' 'Z'
add_range names '0' '9'
add_range names 128 255
set names.'_'

cells singles 256
set singles.'('; set singles.')'
set singles.'['; set singles.']'
set singles.'{'; set singles.'}'
set singles.';'; set singles.','

-- All that can be seen, without what has a meaning of its own.
cells symbols 256
add_range symbols '!' '/'
add_range symbols ':' '@'
add_range symbols '[' '`'
add_range symbols '{' '~'
clear symbols.'"'
clear symbols.'_'
clear symbols.'('; clear symbols.')'
clear symbols.'['; clear symbols.']'
clear symbols.'{'; clear symbols.'}'
clear symbols.';'; clear symbols.','

text too_many_words "error: too many words"
text no_end "error: this text does not end"
text unknown "error: a character that means nothing"

-- Entries have 64 cells and lists 32, so a number only has to be put into the
-- right place of the address.
macro word_entry at word { cells t 32 = words; copy t.6 word WORD_BITS; copy at t 32 }
macro list_entry at hash { cells t 32 = first_words; copy t.5 hash HASH_BITS; copy at t 32 }

-- Adds a character to the text that is being read.
proc put_free {
  cells over
  step free 3 TEXT_BITS over
  if over { fail too_many_words }
}
proc take {
  -- Turning by 3 spreads names that differ only in their digits.
  cells turned HASH_BITS
  repeat i HASH_BITS { copy turned.((i + 3) % HASH_BITS) hash.i 1 }
  repeat i 8 { xor turned.i turned.i character.i }
  copy hash turned HASH_BITS
  store_all free character 8 3
  call put_free
  call advance
}

proc take_name {
  loop {
    cells more
    call take
    is_in more names character
    not more more
    leave more
  }
}

proc take_symbols {
  loop {
    cells more
    call take
    is_in more symbols character
    not more more
    leave more
    call look_for_comment
    leave at_comment
  }
}

cells controls 256
add_range controls 0 31
set controls.127
clear controls.'\t'

-- A text ends on its line. The quotes and backslashes stay in it. Control
-- characters are refused, most of all the 0 that ends every stored text.
proc check_text {
  cells bad
  if done { fail no_end }
  is_character bad character '\n'
  if bad { fail no_end }
  is_in bad controls character
  if bad { fail unknown }
}
proc take_text {
  call take
  loop {
    cells quote
    cells escape
    call check_text
    is_character quote character '"'
    is_character escape character '\\'
    call take
    leave quote
    if escape {
      call check_text
      call take
    }
  }
}

-- Compares the text of `word` with the one at `start`.
cells start 32
cells is_equal
proc compare {
  cells at 32
  cells other 32
  word_entry at word
  set at.5
  load_all other at 32 5
  copy at start 32
  loop {
    cells a 8
    cells b 8
    cells over
    load_all a at 8 3
    load_all b other 8 3
    is_same is_equal a b 8
    not over is_equal
    leave over
    is_value over a 0 8
    leave over
    step at 3 32 over
    step other 3 32 over
  }
}

-- Gives the text at `start` a number, the old one if it has one.
proc find_word {
  cells list 32
  cells at 32
  cells is_new
  list_entry list hash
  load_all word list 32 5
  loop {
    is_value is_new word 0 WORD_BITS
    leave is_new
    call compare
    leave is_equal
    word_entry at word
    load_all word at 32 5
  }
  if is_new {
    cells next 32
    cells over
    call put_free
    step last_word 0 WORD_BITS over
    if over { fail too_many_words }
    copy word last_word 32
    load_all next list 32 5
    store_all list word 32 5
    word_entry at word
    store_all at next 32 5
    set at.5
    store_all at start 32 5
  } else {
    copy free start 32
  }
}

-- Reads the word that starts at `character`.
proc read_word {
  cells is
  cells nothing 8
  copy start free 32
  assign hash 0 HASH_BITS
  is_in is names character
  if is { call take_name } else {
    is_in is singles character
    if is { call take } else {
      is_character is character '"'
      if is { call take_text } else {
        is_in is symbols character
        if is { call take_symbols } else { fail unknown }
      }
    }
  }
  store_all free nothing 8 3
  call find_word
}
