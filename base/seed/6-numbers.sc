-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 6: the characters 4 and 2 become 42, and the other way round.

text too_big "this number is too big"

cells digits 256
add_range digits '0' '9'

-- Reads `word` as a number. Clears `is_number` if it has anything but digits.
cells number 32
cells is_number
proc read_number {
  cells at 32
  cells from 32
  -- One digit more than fits, 10 * 4294967295 + 9 needs 36 bits.
  cells long 36
  word_entry at word
  set at.5
  load_all from at 32 5
  assign long 0 36
  loop {
    cells digit 36
    cells twice 36
    cells stop
    cells over
    load_all digit from 8 3
    is_in is_number digits digit
    not stop is_number
    if stop { is_value is_number digit 0 8 }
    leave stop
    -- The digits are '0' to '9', and '0' has no bit among the lowest four.
    assign digit.4 0 4
    -- 10 * long is 8 * long + 2 * long.
    copy twice.1 long 35
    repeat i 33 { copy long.(35 - i) long.(32 - i) 1 }
    assign long 0 3
    add long long twice 36 over
    add long long digit 36 over
    is_value over long.32 0 4
    if over { } else { fail too_big }
    step from 3 32 over
  }
  copy number long 32
}

-- Prints the 32 bits of `print_me`, which is 0 afterwards.
cells print_me 32
proc print_number {
  -- 4294967295 has 10 digits, and the text ends with a 0.
  cells characters (11 * 8)
  loop {
    repeat i 10 {
      const place = characters + (9 - i) * 8
      cells stop
      divide_by_10 print_me place
      assign place.4 3 4
      assign print_at place 32
      is_value stop print_me 0 32
      leave stop
    }
    leave one
  }
  call print
}

-- Ends everything with the message at `print_at`. The levels below use it too,
-- although it stands here: a message names its line, and that is a number.
text error_line "error: line "
text colon ": "
proc stop {
  cells message 32
  cells code 8 = 1
  copy message print_at 32
  assign print_at error_line 32
  call print
  copy print_me line 32
  call print_number
  assign print_at colon 32
  call print
  copy print_at message 32
  call print
  output newline
  quit code
}
