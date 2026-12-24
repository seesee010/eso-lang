-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- What base does when it starts: it reads base.eso, then the program, and then
-- it writes the program as C.

text base_file "base/base.eso"
text t_no_base "error: can not open base/base.eso"

cells is_open
open base_file is_open zero
if is_open { } else {
  cells failure 8 = 1
  say t_no_base
  output newline
  quit failure
}
assign main_start 16777215 32
call load_file
close
call run_file

copy main_start source_end 32
call load_file
call run_file
call write_c
