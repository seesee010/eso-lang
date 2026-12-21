# eso base

The second layer of the tower (SDD 0.7.3, chapter 10). It turns the 16
instructions of the core into a language, one small level after the other. Each
level only uses what the levels below it have made. There is one exception:
messages. Level 1 can already fail, but a message names its line, and only level
6 can print that number.

| Level | What it adds                                         | File                   | State   |
|-------|------------------------------------------------------|------------------------|---------|
| 0     | names for NAND, jumps and pointers                   | `seed/0-bits.sc`       | works   |
| 1     | eight bits are a character                           | `seed/1-characters.sc` | works   |
| 2     | a file is one character after the other              | `seed/2-reading.sc`    | works   |
| 3     | blanks and comments mean nothing                     | `seed/3-ignoring.sc`   | works   |
| 4     | characters become words, words get numbers           | `seed/4-names.sc`      | works   |
| 5     | adding, with a sum and a carry for each bit          | `seed/5-arithmetic.sc` | works   |
| 6     | `42` becomes a number and a number becomes `42`      | `seed/6-numbers.sc`    | works   |
| 7, 8  | patterns and `:=>`, then all the usual symbols       | `base.eso`             | planned |
| 9     | writing C                                            | `base.eso`             | planned |

The design document moves on to `base.eso` with level 5. Here the seed also has the
levels 5 and 6. They are short, and `base.eso` can use numbers and messages with a
line from its beginning.

The lowest levels can not be written in eso, because nothing can read eso yet.
They use a plain notation instead, which [seedc](seedc/README.md) turns into seed
text for the core. seedc is only a helper. Once base can build its own seed,
nobody needs it anymore.

## Try it

Two small programs show what the tower can do. `list-words.sc` prints every word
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

The tests are in `seedc/tests/words.rs` and `seedc/tests/numbers.rs`.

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

## Messages

| Message | When |
|---------|------|
| `error: line 3: this text does not end` | the line or the file ends first |
| `error: line 3: a character that means nothing` | a control character, also in a text. Only a tab is fine there |
| `error: line 3: too many words` | words or text do not fit |
| `error: line 3: this number is too big` | above 4294967295 |
| `error: line 3: too much source code` | the files do not fit |

They go to stdout, because the core has no way to write to stderr. The exit code
is 1. They can not name the file yet: the core opens the main program and does not
tell its name.
