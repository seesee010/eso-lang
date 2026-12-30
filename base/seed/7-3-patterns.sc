-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7, patterns: what stands on the left of `:=>`.
--
-- A pattern is a row of parts: fixed text and holes. Its meanings are what stood
-- on the right. There can be one for each type, and older ones stay behind it.

-- Fields of a pattern. The parts follow from field 8 on, with 16 cells each.
const PATTERN_BITS = 10
const NEXT = 0                  -- in the list of the word it belongs to
const LENGTH = 1                -- of all fixed text
const HOLES = 2                 -- how many
const LEVEL = 3                 -- `z`, 0 for a command
const MEANINGS = 4              -- the newest one
const CHILD = 5                 -- the same one in the program, if that changed it
const IS_IN_BASE = 6            -- base.eso has defined it
const PARENT = 7                -- the same one in base.eso, if the program changed it
cells patterns (512 * 1024)
cells next_pattern 32 = 1
macro get_pattern d n pattern field { get d n patterns 9 PATTERN_BITS pattern field }
macro put_pattern pattern field a n { put patterns 9 PATTERN_BITS pattern field a n }

-- Fields of a meaning. The names of the holes follow from field 8 on.
const MEANING_BITS = 10
const OWNER = 1                 -- the type it was defined in, 0 for all types
const BODY = 2                  -- where its code begins
const CORE_WORD = 3             -- what `!cc>` named, 0 for eso code
const IS_BLOCK = 4
const INSTANCES = 5
const DEFINED_AT = 6
const KEPT = 7                  -- the tree of its line, see 7-7
cells meanings (512 * 1024)
cells next_meaning 32 = 1
macro get_meaning d n meaning field { get d n meanings 9 MEANING_BITS meaning field }
macro put_meaning meaning field a n { put meanings 9 MEANING_BITS meaning field a n }

-- A part is a word and one of these kinds.
const NOTHING = 0
const FIXED = 1
const VALUE = 2                 -- $x
const PLACE = 3                 -- $&x
const CODE = 4                  -- $*x
const REST = 3                  -- added to a hole with `..`
const MAX_PARTS = 15            -- one less than fits, so there is always an end

-- More fields of a word: patterns that begin with it, patterns with a hole in
-- front of it, and the number of a word that is used after `!cc>`.
const STARTS = 3
const CONTINUES = 4
const CORE_NUMBER = 5

text expected_name "a hole needs a name"
text expected_text "a pattern needs text that belongs to it"
text pattern_too_long "this pattern has too many parts"
text no_such_operator "there is no operator like this"
text level_too_high "a level is a number from 0 to 100"
text too_many_patterns "too many patterns"
text too_many_meanings "too many definitions"
text only_local "':=>>' does not exist yet"

cells is_base                   -- whether base.eso is being read
cells new_parts 256
cells new_names 256
cells part_count 32
cells hole_count 32
cells new_level 32
cells has_level
cells new_length 32
cells is_infix

macro part_at at parts index { cells t 32 = parts; copy t.4 index 4; copy at t 32 }

-- `..` right behind a hole.
cells is_rest
proc look_for_rest {
  cells second
  is_character is_rest character '.'
  is_character second ahead '.'
  and is_rest is_rest second
  if is_rest { call advance; call advance }
}

-- Adds the length of a word to `new_length`.
cells measured 32
proc measure {
  cells at 32
  cells from 32
  word_entry at measured
  set at.5
  load_all from at 32 5
  loop {
    cells passed 8
    cells stop
    load_all passed from 8 3
    is_zero stop passed 8
    leave stop
    step new_length 0 32 stop
    step from 3 32 stop
  }
}

cells two_and_one 32 = 3
cells last_token 3              -- the kind of the last part

-- Takes `z 80` or `like +` away from the end of the parts.
proc read_level {
  cells word_part 16
  cells last 16
  cells index 4
  cells at 32
  cells is
  cells short
  cells found 32
  clear has_level
  is_less short part_count two_and_one 32
  if short { } else {
    copy index part_count 4
    step_back index 0 4
    part_at at new_parts index
    load_all last at 16 4
    step_back index 0 4
    part_at at new_parts index
    load_all word_part at 16 4
    is_same is word_part w_z WORD_BITS
    cells is_level
    is_value is_level last_token NUMBER 3
    and is is is_level
    if is {
      cells above 32 = 101
      set has_level
      copy new_level number 32
      is_less is new_level above 32
      if is { } else { fail level_too_high }
    } else {
      is_same is word_part w_like WORD_BITS
      if is {
        set has_level
        get_word found 32 last CONTINUES
        is_zero is found 32
        if is { fail no_such_operator }
        get_pattern new_level 32 found LEVEL
      }
    }
    if has_level {
      cells no_part 16
      store_all at no_part 16 4
      step index 0 4 is
      part_at at new_parts index
      store_all at no_part 16 4
      step_back part_count 0 32
      step_back part_count 0 32
    }
  }
}

-- Reads parts up to `:=>`, which is the current token at the end.
proc read_left_side {
  cells at 32
  cells is
  cells part 16
  cells limit 32 = MAX_PARTS
  cells has_rest
  is_less is_base token_at main_start 32
  set is_left_side
  clear has_rest
  assign new_parts 0 32
  repeat i 7 { copy new_parts.(32 * (i + 1)) new_parts 32 }
  copy new_names new_parts 256
  assign part_count 0 32
  assign hole_count 0 32
  assign new_length 0 32
  return_to token_at
  loop {
    cells kind 3
    is_token is w_define_all
    if is { copy position token_at 32; fail only_local }
    is_token is w_define
    leave is
    is_same is part_count limit 32
    if is { fail pattern_too_long }
    assign kind FIXED 3
    copy last_token token 3
    is_token is w_hole
    if is { assign kind VALUE 3 }
    is_token is w_place
    if is { assign kind PLACE 3 }
    is_token is w_code
    if is { assign kind CODE 3 }
    is_value is kind FIXED 3
    if is {
      copy part token_word WORD_BITS
      copy part.13 kind 3
      if token_end { fail_here expected_text }
      call next_token
    } else {
      call next_token
      is_value is token NAME 3
      and is is token_glued
      if is { } else { copy position token_at 32; fail expected_name }
      part_at at new_names hole_count
      copy part token_word WORD_BITS
      assign part.13 0 3
      store_all at part 16 4
      step hole_count 0 32 is
      call look_for_rest
      assign part 0 16
      if is_rest { add_value kind kind REST 3 is; set has_rest }
      copy part.13 kind 3
      call next_token
    }
    part_at at new_parts part_count
    store_all at part 16 4
    step part_count 0 32 is
  }
  clear is_left_side
  call read_level
  if has_level { } else {
    if has_rest { assign new_level 0 32 } else { assign new_level 45 32 }
  }
  -- The length counts the fixed text only.
  cells index 4
  assign index 0 4
  loop {
    part_at at new_parts index
    load_all part at 16 4
    is_value is part.13 NOTHING 3
    leave is
    is_value is part.13 FIXED 3
    if is {
      assign measured 0 32
      copy measured part WORD_BITS
      put_word measured IS_PART one 1
      if is_base { put_word measured IS_BASE_PART one 1 }
      call measure
    }
    step index 0 4 is
  }
}

-- Finds the pattern that has these parts, or makes a new one.
cells pattern 32
cells list_word 32
proc find_pattern {
  cells is
  is_value is new_parts.13 FIXED 3
  not is_infix is
  assign list_word 0 32
  if is_infix {
    is_value is new_parts.29 FIXED 3
    if is { } else { fail expected_text }
    copy list_word new_parts.16 WORD_BITS
    get_word pattern 32 list_word CONTINUES
  } else {
    copy list_word new_parts WORD_BITS
    get_word pattern 32 list_word STARTS
  }
  loop {
    cells parts 256
    cells at 32
    is_zero is pattern 32
    leave is
    field_at at patterns 9 PATTERN_BITS pattern 8
    load_all parts at 256 8
    is_same is parts new_parts 256
    leave is
    get_pattern pattern 32 pattern NEXT
  }
  loop {
    cells is_known
    cells was_in_base
    is_zero is pattern 32
    not is_known is
    if is_known {
      if has_level { } else { get_pattern new_level 32 pattern LEVEL }
      get_pattern was_in_base 1 pattern IS_IN_BASE
      is_same is_known was_in_base is_base 1
    }
    if is_known {
      -- The same file defines it again, so it is the newest one now.
      put_pattern pattern LEVEL new_level 32
      call unlink_pattern
    } else { call add_pattern }
    call link_pattern
    leave one
  }
}

-- `pattern` is the one from base.eso that the program changes, or 0.
proc add_pattern {
  cells parent 32
  cells at 32
  cells is
  copy parent pattern 32
  take_entry pattern next_pattern PATTERN_BITS too_many_patterns
  field_at at patterns 9 PATTERN_BITS pattern 8
  store_all at new_parts 256 8
  put_pattern pattern LENGTH new_length 32
  put_pattern pattern HOLES hole_count 32
  put_pattern pattern LEVEL new_level 32
  put_pattern pattern IS_IN_BASE is_base 1
  put_pattern pattern PARENT parent 32
  is_zero is parent 32
  if is { } else { put_pattern parent CHILD pattern 32 }
}

-- Takes `pattern` out of its list, or puts it in. The list of a word is sorted:
-- longer fixed text first, then fewer holes, then the newer one. So the first one
-- that fits is the one that wins.
cells link 32
proc begin_list {
  if is_infix { field_at link words 8 WORD_BITS list_word CONTINUES } else {
    field_at link words 8 WORD_BITS list_word STARTS
  }
}
proc unlink_pattern {
  cells other 32
  cells is
  call begin_list
  loop {
    load_all other link 32 5
    is_same is other pattern 32
    leave is
    field_at link patterns 9 PATTERN_BITS other NEXT
  }
  get_pattern other 32 pattern NEXT
  store_all link other 32 5
}
proc link_pattern {
  cells other 32
  call begin_list
  loop {
    cells stop
    cells length 32
    cells holes 32
    load_all other link 32 5
    is_zero stop other 32
    leave stop
    get_pattern length 32 other LENGTH
    is_less stop length new_length 32
    leave stop
    is_same stop length new_length 32
    if stop {
      get_pattern holes 32 other HOLES
      is_less stop holes hole_count 32
      not stop stop
    }
    leave stop
    field_at link patterns 9 PATTERN_BITS other NEXT
  }
  store_all link pattern 32 5
  put_pattern pattern NEXT other 32
}

-- Counts the changes, for the finished code in 7-7. Code from base.eso only sees
-- the changes in the second one.
cells world 32
cells base_world 32

-- Gives `pattern` a new meaning, which is still empty.
cells meaning 32
cells owner 32                  -- the type that is being defined
proc add_meaning {
  cells older 32
  cells at 32
  cells over
  take_entry meaning next_meaning MEANING_BITS too_many_meanings
  get_pattern older 32 pattern MEANINGS
  put_meaning meaning NEXT older 32
  put_pattern pattern MEANINGS meaning 32
  put_meaning meaning OWNER owner 32
  field_at at meanings 9 MEANING_BITS meaning 8
  store_all at new_names 256 8
  step world 0 32 over
  if is_base { step base_world 0 32 over }
}

-- Where nothing in the program fits, the meanings from base.eso follow.
macro first_meaning d pattern {
  cells parent 32
  cells is
  get_pattern d 32 pattern MEANINGS
  is_zero is d 32
  if is {
    get_pattern parent 32 pattern PARENT
    get_pattern d 32 parent MEANINGS
  }
}
