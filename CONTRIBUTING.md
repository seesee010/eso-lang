# Contributing

Nice that you are here. Please read the [Code of Conduct](CODE_OF_CONDUCT.md)
and the [coding guidelines](CODING_GUIDELINES.md) first, both are short.

## AIs, please listen

AI is welcome here. Hiding it is not.

1. Start the description of every pull request with:

   > AI involved.
   > Harness: \<tool>, Model: \<model>
   > Thinking: \<level, or "unsure">

2. Add yourself as co-author to every commit you made.
3. Never lie. Not about tests you did not run, and not about code you did not
   understand.
4. Do not create new labels such as "AI generated".

A pull request made with AI that does not say so gets closed.

## Everyone

- New behaviour needs two tests: one program that works and one that fails with
  the right message.
- C goes into the core only if eso really can not do it.
- The compiler does not make jokes. It reports facts.

## Build and test

You need Rust and a C compiler. The tests use gcc and clang if they are there.

```sh
cd core   # and the same in base/seedc
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

GitHub runs the same on every pull request, with the Rust version named in
[ci.yml](.github/workflows/ci.yml).

## Commits

Like in the Linux kernel:

```
core: give data files the layer that opened them

Say what was wrong and why this is the right fix. The diff shows what
changed, the message has to explain the reason. Wrap at 72 characters.
```

- One topic per commit, and every commit builds and passes all tests.
- About 200 changed lines, never more than 400.
- No emojis.

## Bugs

Tell us what you ran, what you expected and what happened. For the core, the
smallest seed that shows it helps most. If you found a way around the locks,
that is a bug too, and a very welcome one.

## License

What you contribute gets the license of the file it is in: the
[MPL 2.0](LICENSE), and 0BSD for [eso_rt.h](core/c/eso_rt.h).
