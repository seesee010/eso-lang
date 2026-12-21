# Coding guidelines

The rules this project really follows. Where they are silent, Google's
[Rust style guide](https://google.github.io/styleguide/rustguide.html) counts,
without the parts marked [chrome] or [Fuchsia].

## Everywhere

- **The contract comes first.** [core/README.md](core/README.md) says what the
  core does. Code and tests follow it, not each other. To change behaviour,
  change the contract in the same commit.
- **Comments say why**, in short plain English. What the code does should be
  visible in the code.
- **No jokes in code, comments or messages.** The compiler reports facts.
- **Only what is needed now.** No options, layers or helpers for later.
- **Every source file starts with its license notice.**

## Rust

`cargo fmt` and `cargo clippy --all-targets -- -D warnings` have to be clean.

- No dependencies and no `unsafe` in the core. It is the part everything else
  has to trust.
- No panic on any input. Addresses, numbers and files come from outside, so
  check them and return an `Error`.
- Every error is a variant of `Error`, and its text is written only in
  `error.rs`. The texts are part of the contract.
- Things that must not be mixed up get types of their own. `Layer` is not a
  `u8`, because cells are `u8` too.
- An enum instead of a `bool` parameter. `open(name, true, false)` tells nobody
  anything.
- `pub` is for users of the crate, everything else is `pub(crate)` or private.
- A module is named after its main type, and `lib.rs` holds only modules and
  re-exports. A constant lives next to the code that checks it.
- A constructor that can fail is called `try_new`. Plain conversions are `From`.
- Import types by name, but call functions with their module: `thread::sleep`.
  Import a trait inside the one function that uses it.
- The question who may do what is answered in as few places as possible, and
  `acting_layer` is the main one. New rules for rights need an attack in
  `tests/attacks.rs`.

### Where we differ from the guide, and why

| The guide prefers | We do | Because |
|---|---|---|
| `expect` over `unwrap` | `unwrap` in tests | the error and the line number already say enough |
| keeping the cause of an error | drop it for files | the contract fixes the message |
| a constructor next to each `From` | only `From` | the second one would never be used |

### Speed

The run loop in `machine.rs` executes billions of instructions. Measure a change
there in a release build, several times, before and after. Differences of up to
15 % can come from where the linker happens to put the loop, so look for the
cause before you believe a number.

## C

- C goes in only if eso or Rust really can not do it.
- C99, clean with `-Wall -Wextra -Wconversion -Wpedantic -Werror` in gcc and
  clang.
- No undefined behaviour. Compute in unsigned types, check every pointer.
- `eso_rt.h` ends up in other people's programs. Keep it small, start new names
  with `eso_`, and make every function `static inline`.

## Tests

- Test from outside: run the real program, compare output, message and exit code.
- New behaviour needs two tests: one that works and one that fails with the right
  message.
- Limits are tested exactly at the edge and one step past it.
- The name says the behaviour: `a_locked_definition_is_locked_for_everybody`.
- Break the code on purpose once. If no test notices, a test is missing.
- Random input uses a fixed seed, so that a failure comes back.
