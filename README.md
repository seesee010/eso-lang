<div align="center">

# eso

**A programming language that can not even add<br>until somebody tells it what that looks like.**

![Made With:Agentic_Engineering](https://img.shields.io/badge/made%20with-Agentic_Engineering-red?style=plastic)
![Core: Rust](https://img.shields.io/badge/core-Rust-b7410e?style=plastic&logo=rust)
![Output: C99](https://img.shields.io/badge/output-C99-00599c?style=plastic&logo=c)
![Built from: NAND](https://img.shields.io/badge/built_from-NAND-black?style=plastic)
[![License: MPL 2.0](https://img.shields.io/badge/license-MPL_2.0-brightgreen?style=plastic)](LICENSE)
![Status: early](https://img.shields.io/badge/status-early-orange?style=plastic)

</div>

```
$a + $b :=> {
  carry <~ <bit>
  sum   <~ <int>
  @> i : 0..31 {
    sum.i <~ $a.i >< $b.i >< carry
    carry <~ ($a.i & $b.i) | (carry & ($a.i >< $b.i))
  }
  ^ sum
}
```

That is not a trick, that is how `+` is defined. Operators, `if`, loops, numbers
and types are all written in eso itself, and `:=>` changes any of them.

## The tower

| Layer  | What it is                                                | State   |
|--------|-----------------------------------------------------------|---------|
| `std`  | text, lists, files, network                               | planned |
| `base` | reading, patterns, types, arithmetic, writing C           | started |
| `core` | NAND, jumps, pointers, I/O and locks, in 16 instructions  | works   |

`core` runs a seed of plain instructions. `base` is such a seed, and it reads
`base/base.eso` and then your program. Lines with `#` in front run while
compiling, all other lines become a C program.

## What works

```
fact $n :=> {
  ?> $n == 0 { ^ 1 }
  ^ $n * fact ($n - 1)
}

!> "Hello, world!"
!> fact 12
```

- Numbers with `+`, `-`, `*`, the logic `!&`, `&`, `|`, `><`, `~`, and the
  comparisons `==`, `!=`, `<`, `>`, `<=`, `>=`. All of them are definitions in
  [base/base.eso](base/base.eso), built from NAND.
- Variables, `?>`, `@> i : 0..9` and `@>` with a condition, `^` to give a result.
- Definitions with holes, their own operators and levels, and definitions that
  call themselves, up to 127 calls deep.
- Texts that `!>` prints. Texts can not be joined yet.
- Your own types, like `<int> :=> [32] { ... }`.
- C for what eso can not do: `dice :=> !c> { $$ = rand() % 6 + 1; }`, and headers
  with `!c< "unistd.h"`. Only new patterns can be C.
- `=!= +` makes `+` final. Nobody can change it anymore.

Milestones M0 to M5 of the design document are done, and the first part of M7,
which is C and locks. Next is M6: definitions for everybody with `:=>>`, `'` for
the older meaning, and changing the source with `<<$`. What is missing in detail is
in [base/README.md](base/README.md).

## Try it

Needs Rust and a C compiler.

```sh
cargo run --manifest-path base/seedc/Cargo.toml -- \
  base/seed/[0-79]*.sc base/seed/base.sc > /tmp/base.seed
printf '!> "Hello, world!"\n!> 5 + 3\n' > /tmp/hello.eso
cargo run --release --manifest-path core/Cargo.toml -- /tmp/base.seed /tmp/hello.eso > /tmp/hello.c
cc -std=c99 -I core/c -o /tmp/hello /tmp/hello.c && /tmp/hello
```

That prints `Hello, world!` and `8`. With `# !> 5 + 3` the line runs while
compiling instead, and there is no C at all.

The core on its own runs seeds like this one, which prints a file bit by bit:

```sh
cd core
printf 'n1000,0,0;l1;i10;j18,2;o10;j1000,1;l2;' > /tmp/cat.seed
cargo run --release -- /tmp/cat.seed README.md
cargo test
```

Every instruction, rule and error message of the core is in
[core/README.md](core/README.md).

## Join in

Start with [CONTRIBUTING.md](CONTRIBUTING.md). People and AIs are both welcome,
as long as the AIs say that they are one.

## License

[Mozilla Public License 2.0](LICENSE), with one exception:
[eso_rt.h](core/c/eso_rt.h) becomes part of every program made with eso, so it is
under 0BSD. Your programs carry no conditions from us.
