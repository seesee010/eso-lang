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
  cells too_long
  clear too_long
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
    -- Only a problem if the rest are digits too. `4294967296a` is a name.
    if over { } else { set too_long }
    step from 3 32 over
  }
  and too_long too_long is_number
  if too_long { fail too_big }
  copy number long 32
}

-- Takes the last digit away from `print_me`.
cells print_me 32
cells last_digit 4
proc take_digit { divide_by_10 print_me last_digit }

-- Prints the 32 bits of `print_me`, which is 0 afterwards.
proc print_number {
  -- 4294967295 has 10 digits, and the text ends with a 0.
  cells characters (11 * 8)
  loop {
    repeat i 10 {
      const place = characters + (9 - i) * 8
      cells stop
      call take_digit
      copy place last_digit 4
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
--
-- base.eso is read before the program, which begins at `main_start`. The core
-- does not tell the name of the program, so only base.eso has one.
text error "error: "
text in_base "base.eso "
text in_line "line "
text colon ": "
cells main_start 32 = sources
macro say text { assign print_at text 32; call print }

-- Counts the lines up to `position`. `in_main` says whose lines they are.
cells in_main
proc find_line {
  cells at 32
  cells stop
  is_less in_main position main_start 32
  not in_main in_main
  if in_main { copy at main_start 32 } else { assign at sources 32 }
  assign print_me 1 32
  loop {
    cells passed 8
    is_same stop at position 32
    leave stop
    load_all passed at 8 3
    is_character stop passed '\n'
    if stop { step print_me 0 32 stop }
    step at 3 32 stop
  }
}
-- A statement of the program can fail inside of base.eso. Then both are named.
cells statement_at 32 = sources
proc begin_problem {
  cells at 32
  say error
  call find_line
  if in_main { } else {
    copy at position 32
    copy position statement_at 32
    call find_line
    if in_main {
      say in_line
      call print_number
      say colon
    }
    copy position at 32
    call find_line
    say in_base
  }
  say in_line
  call print_number
  say colon
}
proc end_problem {
  cells code 8 = 1
  output newline
  quit code
}
proc stop {
  cells message 32
  copy message print_at 32
  call begin_problem
  copy print_at message 32
  call print
  call end_problem
}
