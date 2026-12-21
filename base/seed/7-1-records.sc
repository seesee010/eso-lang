-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 7 is about patterns and needs several steps. This one adds tables, and
-- procs that call themselves.

-- A table has 2^bits entries with 2^size cells each, and starts at a multiple of
-- its whole size. The cells of an entry are fields of 32, counted from 0.
-- `at` has to begin with the address of the table, only the rest is set.
macro set_field at size bits index field {
  copy at.size index bits
  assign at.5 field (size - 5)
}
macro field_at at table size bits index field {
  cells t 32 = table
  set_field t size bits index field
  copy at t 32
}
macro get d n table size bits index field {
  cells t 32 = table
  set_field t size bits index field
  load_all d t n 5
}
macro put table size bits index field a n {
  cells t 32 = table
  set_field t size bits index field
  store_all t a n 5
}

-- The words from level 4 are such a table, with the first two fields in use.
macro get_word d n word field { get d n words 8 WORD_BITS word field }
macro put_word word field a n { put words 8 WORD_BITS word field a n }

-- Stops at the current token (see 7-2). `position` may be on the next line already.
cells token_at 32               -- its first character, `position` is behind it
macro fail_here message { copy position token_at 32; fail message }

-- Takes the next free number of a table.
macro take_entry d next bits message {
  cells over
  copy d next 32
  step next 0 bits over
  if over { fail_here message }
}

-- A proc has its cells only once. One that calls itself keeps all that has to
-- survive the call in a frame of up to 256 cells. It saves what the frame holds
-- when it begins, and puts it back at its end.
const STACK_BITS = 19
cells stack 524288              -- 2^STACK_BITS, for 2048 frames
cells stack_top 32 = stack
text too_deep "this is nested too deep"
macro enter frame n {
  cells over
  store_all stack_top frame n 8
  step stack_top 8 STACK_BITS over
  if over { fail_here too_deep }
}
macro exit frame n {
  step_back stack_top 8 STACK_BITS
  load_all frame stack_top n 8
}

-- Finds the number of a word that base itself has to know.
cells intern_at 32
proc intern {
  copy start free 32
  assign hash 0 HASH_BITS
  loop {
    cells stop
    load_all kept intern_at 8 3
    is_zero stop kept 8
    leave stop
    call keep
    step intern_at 3 32 stop
  }
  call find_word
}
macro know d text {
  assign intern_at text 32
  call intern
  copy d word 32
}
