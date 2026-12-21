# eso base

The second layer of the tower (SDD 0.7.3, chapter 10). It turns the 16
instructions of the core into a language, one small level after the other. Each
level only uses what the levels below it have made.

| Level | What it adds                                         | File                   | State   |
|-------|------------------------------------------------------|------------------------|---------|
| 0     | names for NAND, jumps and pointers                   | `seed/0-bits.sc`       | works   |
| 1     | eight bits are a character                           | `seed/1-characters.sc` | works   |
| 2     | a file is one character after the other              | `seed/2-reading.sc`    | works   |
| 3     | blanks and comments mean nothing                     | `seed/3-ignoring.sc`   | works   |
| 4     | characters become words, words get numbers           | `seed/4-names.sc`      | works   |
| 5, 6  | arithmetic, then written numbers                     | `base.eso`             | planned |
| 7, 8  | patterns and `:=>`, then all the usual symbols       | `base.eso`             | planned |
| 9     | writing C                                            | `base.eso`             | planned |

The lowest levels can not be written in eso, because nothing can read eso yet.
They use a plain notation instead, which [seedc](seedc/README.md) turns into seed
text for the core. seedc is only a helper. Once base can build its own seed,
nobody needs it anymore.

## Try it

`list-words.sc` shows how far the tower goes: it prints every word of a program
once. The number of the line is the number of the word.

```sh
cd base/seedc
cargo run -- ../seed/[0-4]*.sc ../seed/list-words.sc > /tmp/list.seed
cd ../../core
echo 'fact $n:=>{?>$n==0{^1}^$n*fact($n-1)} -- no comment' > /tmp/fact.eso
cargo run --release -- /tmp/list.seed /tmp/fact.eso
```

The tests are in `seedc/tests/words.rs`.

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
- There is room for 16383 different words. Their texts share 512 KiB, with one
  more byte for the end of each. A word needs that room while it is read, even if
  it is known already.

| Message | When |
|---------|------|
| `error: this text does not end` | the line or the file ends first |
| `error: a character that means nothing` | a control character, also in a text. Only a tab is fine there |
| `error: too many words` | words or text do not fit |

They go to stdout, because the core has no way to write to stderr. The exit code
is 1. They can not name the line yet, that needs numbers.
