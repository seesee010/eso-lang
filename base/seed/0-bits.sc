-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 0: the core only knows NAND, jumps and pointers. Here are the names
-- for what everybody else needs all the time.
--
-- The result always comes first: `and d a b` means d = a and b. Unless a line
-- says otherwise, d may be the same cell as a or b.

macro not d a { nand d a a }
macro and d a b { cells t; nand t a b; not d t }
macro or d a b { cells x; cells y; not x a; not y b; nand d x y }
macro xor d a b {
  cells t; cells x; cells y
  nand t a b
  nand x a t
  nand y b t
  nand d x y
}

macro set d { nand d zero zero }
macro clear d { nand d one one }

-- Copies n cells.
macro copy d a n {
  repeat i n { cells t; not t a.i; not d.i t }
}

-- Writes a number that is known now. The cells 0 and 1 hold 0 and 1, so a bit
-- of the number is the address of a cell that holds it.
macro assign d value n {
  repeat i n { not d.i (1 - (value >> i & 1)) }
}

-- d must not be one of the n cells that are compared.
macro is_same d a b n {
  clear d
  loop {
    repeat i n { cells t; xor t a.i b.i; leave t }
    set d
    leave one
  }
}
macro is_value d a value n {
  clear d
  loop {
    repeat i n { cells t; xor t a.i (value >> i & 1); leave t }
    set d
    leave one
  }
}
macro is_zero d a n {
  clear d
  loop {
    repeat i n { leave a.i }
    set d
    leave one
  }
}

-- Counts up, for a number in the cells `from` to `to - 1` of a. In a pointer
-- that is a step of 2^from cells. `over` tells that it started from 0 again.
macro step a from to over {
  set over
  loop {
    repeat i (to - from) {
      not a.from.i a.from.i
      if a.from.i { clear over; leave one }
    }
    leave one
  }
}
-- The other way round. Nobody may go below 0.
macro step_back a from to {
  loop {
    repeat i (to - from) {
      cells was
      copy was a.from.i 1
      not a.from.i a.from.i
      leave was
    }
    leave one
  }
}

-- Reads or writes n cells in a row through the pointer p. The address has to
-- be a multiple of 2^low, and n at most 2^low. Then the low bits of p count
-- the cells and nothing has to be added.
macro load_all d p n low {
  repeat i n { point p i low; load d.i p }
  assign p 0 low
}
macro store_all p a n low {
  repeat i n { point p i low; store p a.i }
  assign p 0 low
}
-- Moves the low bits of p from cell i - 1 to cell i. Bit b only changes if i / 2^b
-- does, so most of the time one or two instructions are enough. The 65536 keep the
-- numbers above 0.
macro point p i low {
  repeat b low {
    repeat once ((65536 + i >> b) - (65535 + i >> b)) { not p.b (1 - (i >> b & 1)) }
  }
}
