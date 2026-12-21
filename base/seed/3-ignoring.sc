-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 3: blanks and comments mean nothing.

cells blanks 256
set blanks.' '
set blanks.'\t'
set blanks.'\r'
set blanks.'\n'

-- A comment starts with `--`, wherever that is.
cells at_comment
proc look_for_comment {
  cells second
  is_character at_comment character '-'
  is_character second ahead '-'
  and at_comment at_comment second
}

-- Goes to the next character that means something.
proc ignore {
  loop {
    cells stop
    is_in stop blanks character
    if stop {
      call advance
    } else {
      call look_for_comment
      not stop at_comment
      leave stop
      loop {
        leave done
        is_character stop character '\n'
        leave stop
        call advance
      }
    }
  }
}
