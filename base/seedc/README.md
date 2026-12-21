# seedc

Turns names, macros and loops into seed text for the core. It is not part of the
language, see [base/README.md](../README.md).

```sh
cargo run -- a.sc b.sc > base.seed
```

All files together are one program, in the given order. It runs from the top to
the bottom and then ends.

## Notation

A statement ends with its line, with `;` or with the `}` around it. `--` starts a
comment.

| Statement | Effect |
|-----------|--------|
| `const n = 5` | a name for a number |
| `cells a` | reserves a cell |
| `cells a 32 = 5` | reserves 32 cells that hold 5 when the seed starts, lowest bit first. Without `=` they hold 0 |
| `text t "hi\n"` | reserves 8 cells for each byte, and a 0 byte at the end |
| `macro m a b { }` | a block that is copied to wherever `m 1 2` stands |
| `proc p { }` | a block that exists once and runs with `call p` |
| `repeat i 8 { }` | copies the block 8 times, with `i` from 0 to 7 |
| `if a { } else { }` | runs one of the two blocks. `else` can be left out, or it stands on the line of the `}` |
| `loop { }` | runs the block again and again |
| `leave a` | leaves the innermost loop if the cell `a` is set |

These are instructions of the core, with the operands in the same order:
`nand d a b`, `load d p` (`r`), `store p a` (`w`), `input d` (`i`), `output a`
(`o`), `quit a` (`q`), `open name d s` (`f`), `close` (`z`), `append p` (`a`),
`define k` (`d`), `run k` (`c`). The k of a proc is `const k = proc p`. `zero` and `one` are the cells 0 and 1, and hold these
values. Never write to them, seedc does not notice it and everything relies on
them.

## Good to know

- **The name of a cell is its address.** `a.3` is the third cell after `a`, and
  `.` is just another way to write `+`. The operators are, from strong to weak:
  `*` `/` `%`, then `+` `-` `.`, then `>>`, then `&`. They work on numbers that
  are known while compiling, never on what is in a cell.
- **Cells start at a multiple of their count**, rounded up to a power of two. So
  the low bits of a pointer into them are 0 and can be set directly, without an
  addition. Later, smaller ones fill the gaps.
- **`=` counts only once**, when the seed starts. A block that runs again finds
  its cells the way it left them.
- **Every copy of a block has its own cells and names.** A macro sees its
  parameters and what is global, but nothing of the place that uses it. It can
  not leave a loop around it.
- **A proc can not call itself**, it would overwrite its own cells. seedc does not
  notice that.
- `macro` and `proc` only stand outside of blocks. A proc may be used before it
  is defined, everything else has to come first.
- Blocks can be 100 levels deep, the blocks of macros included.
- Characters are numbers: `'a'`, `'\n'`. The escapes are `\n` `\r` `\t` `\0`
  `\\` `\'` `\"`.

Messages look like `error: file.sc:12: 'x' is not defined`. For a problem inside
of a macro they name the line in the macro. The exit code is 1, and 2 without any
file.
