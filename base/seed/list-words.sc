-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Shows that the levels 1 to 4 work: prints every word of the program once. The
-- line is the number of the word, since numbers can not be printed yet.

call start_reading
loop {
  call ignore
  leave done
  call read_word
}
assign word 0 32
loop {
  cells stop
  cells at 32
  is_same stop word last_word WORD_BITS
  leave stop
  step word 0 WORD_BITS stop
  word_entry at word
  set at.5
  load_all print_at at 32 5
  call print
  output newline
}
