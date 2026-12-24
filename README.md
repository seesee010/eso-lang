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

| Layer  | What it is                                         | State   |
|--------|----------------------------------------------------|---------|
| `std`  | text, lists, files, network                        | planned |
| `base` | reading, patterns, types, arithmetic, C            | started |
| `core` | NAND, jumps, pointers, I/O and locks, in 16 instructions | works |

Small programs work: `!> 5 + 3` becomes a C program that prints 8, `fact 12`
works too, and `+` and `*` are definitions in `base/base.eso`. With a `#` in front, a line runs while compiling.
There are `?>`, loops and texts, but texts can not be joined yet. See [base/README.md](base/README.md).

## Try the core

Needs Rust, and a C compiler for the tests.

```sh
cd core
printf 'n1000,0,0;l1;i10;j18,2;o10;j1000,1;l2;' > /tmp/cat.seed
cargo run --release -- /tmp/cat.seed README.md   # prints the file, bit by bit
cargo test
```

Every instruction, rule and error message is in [core/README.md](core/README.md).

## Join in

Start with [CONTRIBUTING.md](CONTRIBUTING.md). People and AIs are both welcome,
as long as the AIs say that they are one.

## License

[Mozilla Public License 2.0](LICENSE), with one exception:
[eso_rt.h](core/c/eso_rt.h) becomes part of every program made with eso, so it is
under 0BSD. Your programs carry no conditions from us.
