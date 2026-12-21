-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 2: a file is one character after the other.
--
-- Files are read as a whole and stay in memory, one behind the other, each with
-- a 0 at its end. So every character has an address, and reading can go back.

const SOURCE_BITS = 21
cells sources 2097152           -- 2^SOURCE_BITS, 256 KiB of characters
cells source_end 32 = sources   -- where the next file goes

-- `character` is the one at `position`, `ahead` the one after it. `done` is set
-- at the end of the file, and nothing goes beyond that.
cells position 32
cells character 8
cells ahead 8
cells done

cells ahead_at 32
proc look_ahead {
  cells over
  copy ahead_at position 32
  step ahead_at 3 32 over
  load_all ahead ahead_at 8 3
  is_value done character 0 8
}
proc advance {
  if done { } else {
    copy position ahead_at 32
    copy character ahead 8
    call look_ahead
  }
}
proc read_position {
  load_all character position 8 3
  call look_ahead
}
macro go_to at { copy position at 32; call read_position }

text too_much_source "too much source code"
text nul "a character that means nothing"

-- Reads the file that is on top now, and goes to its first character.
proc load_file {
  cells start 32
  copy start source_end 32
  loop {
    cells next 9
    cells is_nul
    cells over
    input next
    store_all source_end next 8 3
    copy position source_end 32
    step source_end 3 SOURCE_BITS over
    if over { fail too_much_source }
    leave next.8
    is_value is_nul next 0 8
    if is_nul { fail nul }
  }
  go_to start
}
