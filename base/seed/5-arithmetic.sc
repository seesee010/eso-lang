-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Level 5: adding, the way a processor does it. Every bit gives a sum and a
-- carry for the next one.

-- d = a + b + carry, and the new carry. d may be the same cell as a or b.
macro add_bit d carry a b {
  cells both; cells x; cells y; cells one_of_them; cells again
  nand both a b
  nand x a both
  nand y b both
  nand one_of_them x y
  nand again one_of_them carry
  nand x one_of_them again
  nand y carry again
  nand d x y
  nand carry both again
}

-- Numbers with n bits, the lowest first. `over` tells that the sum has more.
macro add d a b n over {
  clear over
  repeat i n { add_bit d.i over a.i b.i }
}
macro add_value d a value n over {
  clear over
  repeat i n { add_bit d.i over a.i (value >> i & 1) }
}

-- Whether a < b, for numbers with n bits. The highest bit that differs decides.
macro is_less d a b n {
  clear d
  loop {
    repeat i n {
      cells differs
      xor differs a.(n - 1 - i) b.(n - 1 - i)
      if differs { copy d b.(n - 1 - i) 1; leave one }
    }
    leave one
  }
}

-- Divides the 32 bits of a by 10, one bit after the other from the top, like on
-- paper. Afterwards a holds the result. The rest is 4 bits.
macro divide_by_10 a rest {
  cells part 5
  assign part 0 5
  repeat i 32 {
    cells smaller 5
    cells fits
    repeat j 4 { copy part.(4 - j) part.(3 - j) 1 }
    copy part a.(31 - i) 1
    -- Adding 32 - 10 is taking away 10. It is over if there was enough.
    add_value smaller part 22 5 fits
    if fits { copy part smaller 5 }
    copy a.(31 - i) fits 1
  }
  copy rest part 4
}
