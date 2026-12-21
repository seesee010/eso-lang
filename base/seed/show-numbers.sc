-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Shows that the levels 5 and 6 work: prints every number of the program on a
-- line of its own.

call start_reading
loop {
  call ignore
  leave done
  call read_word
  call read_number
  if is_number {
    copy print_me number 32
    call print_number
    output newline
  }
}
