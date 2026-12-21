-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 2: a file is one character after the other.
--
-- `character` is the first one that nobody has used yet, `ahead` the one after
-- it. At the end of the file both are 0 and `done` is set.

cells character 9
cells ahead 9
const done = character.8

-- The line that `character` is in.
cells line 32

proc advance {
  cells is_end
  is_character is_end character '\n'
  if is_end { step line 0 32 is_end }
  copy character ahead 9
  input ahead
}

-- Starts with the file that is on top now.
proc start_reading {
  assign line 1 32
  input ahead
  call advance
}
