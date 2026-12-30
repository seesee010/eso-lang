# eso base

The second layer of the tower (SDD 0.7.3, chapter 10). It turns the 16
instructions of the core into a language, one small level after the other. Each
level only uses what the levels below it have made. There are two exceptions.
Level 1 can already fail, but a message names its line, and only level 6 can print
that number. And level 7 goes through the program, so it hands over to level 9
whatever will become C.

| Level | What it adds                                         | File                   | State   |
|-------|------------------------------------------------------|------------------------|---------|
| 0     | names for NAND, jumps and pointers                   | `seed/0-bits.sc`       | works   |
| 1     | eight bits are a character                           | `seed/1-characters.sc` | works   |
| 2     | a file is one character after the other              | `seed/2-reading.sc`    | works   |
| 3     | blanks and comments mean nothing                     | `seed/3-ignoring.sc`   | works   |
| 4     | characters become words, words get numbers           | `seed/4-names.sc`      | works   |
| 5     | adding, with a sum and a carry for each bit          | `seed/5-arithmetic.sc` | works   |
| 6     | `42` becomes a number and a number becomes `42`      | `seed/6-numbers.sc`    | works   |
| 7     | patterns, `:=>`, types and `#`                       | `seed/7-*.sc`          | works   |
| 8     | the usual symbols: `<~` `+` `-` `&` `!>` ...         | `base.eso`             | begun   |
| 9     | writing C, and C in eso                              | `seed/9-*.sc`          | begun   |

The design document moves on to `base.eso` with level 5. Here the seed goes up to
level 7. So `base.eso` is ordinary eso from its first line on, and everything in it
is a pattern. Level 9 is in the seed too, because writing C needs decisions and
texts at runtime, and eso can not do those yet.

The lowest levels can not be written in eso, because nothing can read eso yet.
They use a plain notation instead, which [seedc](seedc/README.md) turns into seed
text for the core. seedc is only a helper. Once base can build its own seed,
nobody needs it anymore.

## Try it

`base.sc` is the program that belongs on top of the whole tower. It reads
`base/base.eso`, so start it from the root of the repository:

```sh
cargo run --manifest-path base/seedc/Cargo.toml -- \
  base/seed/[0-79]*.sc base/seed/base.sc > /tmp/base.seed
echo '# !> 1 + 1' > /tmp/sum.eso
cargo run --release --manifest-path core/Cargo.toml -- /tmp/base.seed /tmp/sum.eso
```

That prints 2 while compiling. Without the `#` the line becomes a program:

```sh
echo '!> 5 + 3' > /tmp/sum.eso
cargo run --release --manifest-path core/Cargo.toml -- /tmp/base.seed /tmp/sum.eso > /tmp/sum.c
cc -std=c99 -I core/c -o /tmp/sum /tmp/sum.c && /tmp/sum
```

Two smaller programs show what the tower can do. `list-words.sc` prints every word
of a file once, and the number of the line is the number of the word.
`show-numbers.sc` prints every number of a file.

```sh
cd base/seedc
cargo run -- ../seed/[0-6]*.sc ../seed/list-words.sc > /tmp/list.seed
cargo run -- ../seed/[0-6]*.sc ../seed/show-numbers.sc > /tmp/numbers.seed
cd ../../core
echo 'fact $n:=>{?>$n==0{^1}^$n*fact($n-1)} -- no comment' > /tmp/fact.eso
cargo run --release -- /tmp/list.seed /tmp/fact.eso
echo 'x <~ 42 + 007' > /tmp/numbers.eso
cargo run --release -- /tmp/numbers.seed /tmp/numbers.eso
```

The tests are in `seedc/tests/words.rs`, `numbers.rs`, `patterns.rs`,
`programs.rs` and `c_blocks.rs`.

## Words

| Kind    | What belongs to it                                                 |
|---------|--------------------------------------------------------------------|
| name    | letters, digits, `_` and every byte beyond ASCII, as many as follow |
| text    | from `"` to the next `"` on the same line. `\` protects the character after it |
| bracket | `(` `)` `[` `]` `{` `}`, and `;` `,` too, always one alone          |
| symbol  | all other visible characters, as many as follow                    |

- `--` starts a comment up to the end of the line, except in a text.
- `:=>{` is two words, but `?>$` is one. Where a symbol really ends depends on
  the patterns that exist, so level 7 cuts it.
- There is room for 8191 different words. Their texts share 128 KiB, with one
  more byte for the end of each. A word needs that room while it is read, even if
  it is known already.
- All files together can have 256 KiB, `base.eso` included.

## Numbers

A word that has only digits is a number from 0 to 4294967295. Zeros in front do
not count. Whether `1a` is a mistake is decided further up, here it is just a word
that is no number. That is also true for `4294967296a`.

These numbers have no sign, because they are also addresses and sizes. `<int>`,
the type with a sign, comes with level 8.

## Patterns

How a pattern is written, which one wins and what a level is stands in chapter 5
of the design document. This is how base does it:

| File                 | What it does |
|----------------------|--------------|
| `7-1-records.sc`     | tables, and a stack for procs that call themselves |
| `7-2-tokens.sc`      | cuts symbols where the longest known one ends |
| `7-3-patterns.sc`    | reads the left side of `:=>` and sorts the patterns, the winner first |
| `7-4-trees.sc`       | finds the patterns that a statement is made of. If one does not fit, the next one gets its turn |
| `7-5-code.sc`        | collects core instructions, gives them to the core and runs them |
| `7-6-meaning.sc`     | turns trees into code, and picks the meaning that fits the types |
| `7-7-uses.sc`        | uses definitions that are written in eso |
| `7-8-core-words.sc`  | what `!cc>` can name |
| `7-9-files.sc`       | goes through a file, statement by statement |
| `7-9-locks.sc`       | makes patterns final |
| `9-c-blocks.sc`      | reads blocks of C, and turns them into definitions |
| `9-c.sc`             | keeps the code of the program and writes it as C |

- **`$a !& $b :=> !cc> nand`** gives a pattern a meaning that is built in. Only
  `base.eso` can do that. The words are `nand`, `print`, `give`, `assign`, `bit`,
  `count`, `when`, `while` and `lock`.
- **A definition of one line is copied** to where it is used. So `$a & $b` costs
  no call. Base keeps what it has read of the line until there is a new definition,
  as long as there is room.
- **A definition with a block becomes code of its own**, once for each combination
  of types. It is made again after a new definition, because that may change what
  it means.
- **A program does not change `base.eso`.** What it defines again is only new for
  itself. The types of a program are the exception. Their definitions belong to the
  values, so they count wherever these are used.
- **A type can be defined several times**, to add something to it. It has to keep
  its size. That also works with `<int>` and `<bit>`.
- **A text is 64 bits**: where its characters begin, and how many there are. Each
  character has 8 cells and begins at a multiple of 8. `!>` prints it with a loop
  that runs in the program. In a text, `\` protects the character after it.
- **A definition can call itself.** Before such a call its cells go onto a stack,
  and they come back after the result is copied. The cells of definitions that
  were first used inside of it are left out, because they are not running then.
  A frame has room for 8192 cells, and calls can go 127 deep.
- **The name of a loop ends with the loop.** The variables that the block has made
  stay.
- **`?>` runs its block if any bit of the value is set.** A value that is known
  while compiling decides at once, and the block is translated or not. Otherwise
  there is one jump for each bit. A variable that the block makes stays after it,
  and is 0 if the block did not run.
- **`@>` with a condition** works the same way, and jumps back up after its block.
  Where `@> i : 0..9` fits, counting wins.

What is missing for now:

- `:=>>`, `'` for the older meaning, and imports.
- `$&x` and `$*x` outside of `base.eso`, and blocks as values.
- Definitions that call each other in a circle, like `f` calls `g` calls `f`.
- `@>` only counts, up to 1023, and both ends have to be known while compiling. The
  body is there once for each round.
- Definitions of one line that use each other twice, again and again, double their
  work with every step. A single statement or block can use 32767 of them, then a
  message says that it is too much. Every round of a `@>` counts, so a long loop can
  reach this without any doubling. A definition with a block is translated only
  once, so it does not have this problem.
- Joining texts, and turning numbers into texts.

## Locks

```
f $x :=> ^ $x + 1
=!= f
=!= { + - @> }
```

- **`=!=` makes patterns final.** After that every definition is refused that would
  have the same text, and there is no way back. That is true for definitions in a
  type as well, so a type that needs its own `+` has to come before `=!= +`.
- **On the right stands the name of a pattern**, which is its text up to the next
  hole: `-` for `$a - $b` and for `-$a`, `if` for `if $a else $b`, `<int>` for the
  type. All patterns with this name are locked. Without `{ }` the name goes on to
  the end of the line, in `{ }` it ends at a blank.
- **A pattern with more text is another one.** `$a + 7` can still be defined after
  `=!= +`, and wins where it fits.
- **What a locked pattern uses stays as it is.** Its code sees only what was there
  before the lock, with the meanings and levels from then. All other code goes on
  with the new ones. That also counts for types: what one brings after the lock is
  unknown there. A second lock changes nothing. A block of the program that several
  locks use is translated once for each of them, and one `=!= { ... }` for all of them
  avoids that.
- **`=!=` is an ordinary definition**, `=!= $*x.. :=> !cc> lock`. `base.eso` has locked
  it with itself. No other pattern can use it, and no other symbol can begin with it,
  or a program could get in front of it.
- **Not everything is a definition.** A variable still wins against a pattern with
  the same name where it lives, and C can change other C, for example with
  `#define`.

## C

The lines without `#` are not run. Base keeps their code, and the code of every
definition with a block, and writes all of it as C when the program has ended.

- What the lines with `#` print comes first. The C begins with the line
  `#include "eso_rt.h"`, everything before it was printed while compiling.
- A file without such lines gives no C at all.
- Each definition with a block becomes a function `f` and its number, the lines
  of the program become `main`. Every cell is written on its own, as in chapter
  10 of the design document: `m[12] = !(m[4] & m[5]);`. Nothing is optimized yet.
- `!>` uses two small functions with `printf`, `show_int` and `show_bit`. Base
  prints numbers with its own code, but that code is part of the seed and can
  not become C.
- A variable of a line with `#` has its cells in base, while the program runs
  later and somewhere else. So neither can see the variables of the other, unless
  their value is known while compiling.
- The C passes `-std=c99 -Wall -Wextra -Wconversion -Wpedantic -Werror` with gcc
  and clang.
- There is room for 16383 entries of code, for the whole program and all of its
  definitions. A row of cells that belong together is one entry. Variables of the
  program have 1048576 cells, which is 32768 numbers. The other half is the stack.

## C in eso

```
!c< "unistd.h"

$a / $b z 90 :=> !c> {
  if ($b == 0) $none;
  $$ = (int32_t)((int64_t)$a / $b);
}

io.put $f $text :=> !c> {
  if ($f == 1) (void)fflush(stdout);  // `!>` has a buffer
  ssize_t put = write($f, $text.p, $text.n);
  if (put < 0) $none;
  $$ = (int32_t)put;
}
```

- **`!c>` gives a new pattern a meaning in C.** Base does not understand the C. It
  only looks for the holes, `$$` and `$none`, and for the `}` that belongs to the
  `{`. Quotes and comments are left alone, also when a `}` or a `$` is in there. So
  every quote and brace has to be part of a pair, even behind `#if 0`. Everything else
  is up to the C compiler. For a mistake in a block it names the line in the eso file,
  which it calls `program.eso`, since base does not know the name. In its messages
  `$$` is `eso_r`, and the holes are `eso_h0`, `eso_h1` and so on.
- **C is only for what is new.** A pattern can have C once, when it is made. If it
  has any meaning already, in the program or in `base.eso`, C is refused, and `..`
  does not make it another pattern. In a type, the meanings for all types count too,
  and without a hole those for each type. Numbers and texts are no patterns, so this
  is not about them.
  The other way is fine: eso can replace C, and it can use other definitions that
  are C.
- **`!c>` behind `:=>` and `!c<` at the beginning of a line are always C.** Everywhere
  else they are three words. So a pattern can not begin with `!c<`.
- **`!c>` and `!cc>` are not the same.** `!c>` puts C into the program, and everyone
  may do that. `!cc>` speaks to the compiler, and only `base.eso` can use it.
- **`!c< "name.h"` includes a header**, before all other C but behind `eso_rt.h`. It
  begins a line outside of blocks. What POSIX adds to the headers of C needs
  `-D_POSIX_C_SOURCE=200809L` for the C compiler.

| Type    | In C |
|---------|------|
| `<int>` | `int32_t` |
| `<bit>` | `c_bit`, which is `unsigned`. As a result everything but 0 is 1 |
| `<str>` | `c_str`, which is `struct { const char *p; size_t n; }`. `p[n]` is always 0 |

- **A hole is a constant in C.** With two holes of one name the last one counts.
- **`$$` is the result**, a variable that is 0 or empty at the beginning. Base can not
  know the type of C, so it looks at the assignments: `$$ = (c_str)` is a `<str>`,
  `$$ = (c_bit)` is a `<bit>`, everything else is an `<int>`. The cast has to be the
  first thing behind the `=`, and one of them is enough for all assignments. Without
  any `$$` there is no value. A text is always written like `$$ = (c_str){$t.p, $t.n};`.
- **`$none;` ends the block without a result.** If the definition gives a value, that
  ends the program with a message, because there is no plan B in eso yet. `return`
  belongs to base: it would end the block before the result is taken.
- **A text for C is a copy**, and only there until the block ends. A text from C is
  copied at the end of the block, so it may be a part of a hole or a local array.
  Nothing frees these characters yet, and there is room for 524288 of them.
- **For each combination of types the block is there once**, with its own `static`
  variables. The blocks come in the order in which they are used, so none should
  rely on a `#define` of another one.
- **Some names belong to base**: all that begin with `eso_`, `f` with a number,
  `c_bit`, `c_str`, `show_int`, `show_bit`, `too_deep`, and `m`, `addr` and `byte` from
  `eso_rt.h`. A header that needs one of them can not be used.

What is missing for now:

- C in lines with `#`. It has to run while compiling, and the core can not do that.
- Holes with other types than these three.

## Messages

| Message | When |
|---------|------|
| `error: line 3: this text does not end` | the line or the file ends first |
| `error: line 3: a character that means nothing` | a control character, also in a text. Only a tab is fine there |
| `error: line 3: too many words` | words or text do not fit |
| `error: line 3: this number is too big` | above 4294967295 |
| `error: line 3: too much source code` | the files do not fit |
| `error: line 3: this needs too much code at once` | a single statement or block does too much |
| `error: line 3: this type has another size already` | a type is defined again with another size |
| `error: line 3: the lines with '#' need too much code` | all of them together, the core has room for 1048576 instructions |
| `error: line 3: 'x' is not defined` | nobody has made this name |
| `error: line 3: 'x' was made while compiling, the program can not see it` | the program uses a variable of a line with `#` |
| `error: line 3: 'x' only exists when the program runs` | a line with `#` uses a variable of the program |
| `error: line 3: this program needs too much code` | all lines without `#` and their definitions together |
| `error: line 3: 'f' calls itself before it gives a value` | the type of the result is not known yet |
| `error: line 3: 'f' calls itself through another definition, that does not work yet` | `f` calls `g`, which calls `f` |
| `error: line 3: 'f' needs too many cells to call itself` | more than 8192 cells would go onto the stack |
| `error: this calls itself too deeply` | more than 127 calls deep, while compiling or in the program, which writes it to stderr |
| `error: line 3: '+' makes no sense here` | no pattern goes on like that |
| `error: line 3: '+' does not know what to do with <int> and <bit>` | no meaning fits these types |
| `error: line 3: base.eso line 17: ...` | line 3 used something from `base.eso`, and that went wrong |
| `error: line 3: '+' can not change` | a pattern with this text is locked |
| `error: line 3: a lock can not be inside of something else` | `=!=` is a line of its own, outside of blocks and definitions |
| `error: line 3: '+' already exists, and C is only for new patterns` | `!c>` for a pattern that means something already |
| `error: line 3: C stands in a block, like '!c> { }'` | something else follows `!c>` |
| `error: line 3: C only knows <int>, <bit> and <str> for now` | a definition in C with a hole, inside of another type |
| `error: line 3: this comment does not end` | a `/*` in C without a `*/` |
| `error: line 3: in C, '$none' is not a hole` | a definition in C has a hole with this name |
| `error: line 3: a header is written like '!c< "stdio.h"'` | something else follows `!c<` |
| `error: line 3: C can not run while compiling yet` | a line with `#` needs a definition that is C |
| `error: line 3: this gives nothing` | from the program, on stderr: the C that begins in line 3 has used `$none`, but gives a value otherwise |
| `error: no room for more texts (16777216)` | from the program, on stderr: C has given too many characters. The number is the cell where the next text would begin |

They go to stdout, because the core has no way to write to stderr. The exit code
is 1. They can not name the file yet: the core opens the main program and does not
tell its name.
