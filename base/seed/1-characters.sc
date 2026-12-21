-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 1: eight bits are a character.

macro is_character d a character { is_value d a character 8 }

-- A set of characters is one cell for each of the 256.
macro add_range characters from to {
  repeat i (to - from + 1) { set characters.from.i }
}
macro is_in d characters a {
  cells at 32 = characters
  copy at a 8
  load d at
}

-- Texts end with a 0 character.
cells print_at 32
proc print {
  loop {
    cells character 8
    cells over
    load_all character print_at 8 3
    is_value over character 0 8
    leave over
    output character
    step print_at 3 32 over
  }
}

cells newline 8 = '\n'

-- Ends everything with a message and the current line, see `stop` in level 6.
-- The core has no way to write to stderr, so messages go to stdout.
macro fail message {
  assign print_at message 32
  call stop
}
