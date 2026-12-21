# eso core

The bottom of the tower (SDD 0.7.3, chapter 11). It runs `base` before anything
else exists. It does not know what a plus is.

- `src/`: the core itself, in Rust, no dependencies, no `unsafe`.
- `c/eso_rt.h`: the C part. Generated programs are C, and this is the little
  runtime they include. The core does not link it.
- `tests/`: black-box tests. They run the real binary and the real C compiler.

    cargo run --release -- base.seed main.eso
    cargo test

The rest of this file is the contract. Code and tests follow it, not each other.

## World

- `m` has 16777216 cells. One cell is one bit. All start at 0.
- Numbers have the lowest bit first. Addresses are 32 cells, characters 8.
- `num(at, n)` below means: the number in the n cells starting at `at`.
- Every access outside of `m` fails, reads and writes alike. Nothing wraps.

## Instructions

16 of them. `a`, `b`, `c` are the operands in order, unsigned 32 bit.

| Text       | Effect |
|------------|--------|
| `n d,a,b;` | `m[d] = !(m[a] & m[b])` |
| `j a,k;`   | go to label k if `m[a]` is set. Never into code with a lower layer |
| `r d,p;`   | `m[d] = m[num(p,32)]` |
| `w p,a;`   | `m[num(p,32)] = m[a]` |
| `i d;`     | next byte of the top file into `d..d+7`, then `m[d+8]` = 1 if the file has ended, else 0. At the end the byte is 0. Works any number of times. No open file counts as ended. |
| `o a;`     | write byte `num(a,8)` to stdout |
| `f p,d,s;` | open the file whose name starts at cell p (8 cells per byte, ends with a 0 byte). `m[d]` = 1 if it worked, else 0. If `m[s]` is set it is a code file with a layer, else plain data. `m[s]` is read before `m[d]` is written. |
| `z;`       | close the top file. Only base may, and for others only what was opened since they called |
| `q a;`     | exit with code `num(a,8)` |
| `l k;`     | label k |
| `a p;`     | append the instruction stored at `num(p,32)`: op 8 cells (its letter in ASCII), then a, b, c with 32 cells each (104 cells) |
| `d k;`     | definition k starts at the next appended instruction |
| `c k;`     | call definition k |
| `e;`       | return to the caller. With no caller: done, exit 0 |
| `x k;`     | lock definition k, forever |
| `g k;`     | cells below k belong to base from now on. Only base may, and not for others. Ends the boot phase. |

Running past the last instruction is also "done, exit 0".

Code does not stop at the end of a definition by itself. Without an `e` it runs
on into whatever was appended next.

`f` never stops the build for a file it can not open. Missing file, directory,
no permission, or a name longer than 255 bytes all give `m[d]` = 0. Names are
raw bytes, relative to the working directory. A named pipe waits for its writer,
like everywhere else.

## Seed text

Instructions as above, without spaces: `n1000,0,0;`. An operator byte, then
exactly as many decimal operands as the table shows, separated by `,`, then `;`.
Newlines (`\n`) between instructions are skipped, nothing else is. A wrong
number of operands, a number above 4294967295 or a missing `;` is a broken seed.
An operator byte that is not in the table may carry 0 to 3 operands and only
fails when it is executed. All seed instructions have layer 0.

## Layers

0 is base, 1 the main program, 2 and up are libraries. Higher means fewer
rights. Every instruction, definition and open file has a layer.

1. Until the first `g` ran, everything is layer 0, also files opened by `f`.
   The one exception is the main program: it is open from the start (at the
   bottom of the file stack) and its file always has layer 1.
2. After that, `a`, `d`, `x` and `f` act with the **highest** of three layers:
   the running instruction's own, the top open file's, and the highest
   among all callers (the call stack holds the `c` instructions). What does not
   exist does not count.
3. A file keeps its layer until `z`. Reaching its end changes nothing.

After boot each opened code file gets a new layer: 2, 3, ... up to 255.
Closing does not give a layer back. A data file uses none up, it gets the layer
that `f` acts with. So a library can not have a file read in the name of
somebody else, even if its own code file was closed long ago.

- `a` stamps the appended instruction with the acting layer.
- `d` on an unused definition makes the acting layer its owner. Redefining keeps
  the owner. Anyone may redefine what is not locked.
- `x`: base and main may lock everything, libraries only what they own.
- Writes to cells (`n r w i f`) below the border of `g` are allowed only for
  instructions whose **own** layer is 0. The two other layers do not count here,
  because base has to keep books while it works for others.
- `z` needs own layer 0. If code of another layer is among the callers, the file
  must also have been opened after the last call by such code. Base can open,
  read and close a file for a library, but not close the library's code file for
  it, because then main below it would count.
- `g` needs own layer 0 and no caller of another layer.
- `j` taken by an instruction with own layer N reaches only labels whose layer is
  N or higher. A jump leaves no caller behind, so rule 2 could not see it. More
  rights are only reached through `c`.
- Code does not run on into a lower layer either. `a` refuses an instruction if
  the one before it has a higher layer and is not `e` or `q`, or if a definition
  that starts here was made by a higher layer.

## What base has to do itself

The core can not tell what a routine of base is for. These things stay with base:

- A routine that writes through a pointer from its caller has to compare that
  pointer with the border, since the write counts as base's own.
- Base locks its routines, and keeps the pointers they use below the border.
- Base gives out the numbers for `d` and `l`. The first `d` decides who owns a
  number, so a library that may pick one could own what main defines there later.
- All labels a definition jumps to have to exist before `x`. A lock does not
  cover a label that is still missing.
- `i` is open to everybody. Base should read a code file to its end before it runs
  code from it, or that code can swallow the rest.

## Failing

Buffered output is flushed first, then one line goes to stderr and the exit
code is 1.

| Message | When |
|---------|------|
| `error: can not change (k)` | `d` on a locked definition |
| `error: not yours to lock (k)` | library locks what it does not own |
| `error: nothing to lock (k)` | `x` on an unused definition |
| `error: is not defined (k)` | `c` on an unused definition |
| `error: this memory belongs to base (at)` | write below the border |
| `error: address outside of the world (at)` | at = first cell that does not exist |
| `error: no such label (k)` | `j` taken to an unknown label |
| `error: layer N tried to jump into layer M (k)` | `j` taken to label k in code with a lower layer |
| `error: layer N would run on into layer M, there is no 'e' between` | `a`, see "Layers" |
| `error: label already exists (k)` | a second `l k`, in the seed or by `a`. Otherwise a new label could bend the jumps of a locked definition |
| `error: layer N tried to close a file, only base may` | see `z` above. N is the highest of the instruction's own layer and the callers' |
| `error: layer N tried to move the border, only base may` | `g`, same rule |
| `error: there is no file to close` | `z` with no open file |
| `error: the core does not know this (op)` | unknown operator, as a number |
| `error: too much code (1048576)` | more than 1048576 instructions |
| `error: too many labels (k)` | label k >= 65536 |
| `error: too many definitions (k)` | `d` with k >= 65536 |
| `error: too deep (4096)` | more than 4096 nested calls |
| `error: too many files (64)` | more than 64 open files, main included |
| `error: too many layers (255)` | a code file after layer 255 was given out |
| `error: seed is broken after instruction (n)` | n = instructions read so far |
| `error: can not open base (path)`, `error: can not open program (path)` | arguments |
| `error: can not read a file (layer)` | a read error, with the layer of the file |
| `error: can not write (0)` | stdout is gone. A stdout that was closed before the start is not noticed, Rust replaces it with `/dev/null` |

`x`, `c` with k >= 65536 count as unused, `j` as unknown label.

Wrong number of arguments: `usage: eso-core base.seed main.eso` on stderr, exit 2.
