# Contributing

Contributions are welcome. `kepubverto` is licensed under **AGPL-3.0-only**
([`LICENSE`](./LICENSE)), and so is everything contributed to it: by opening a
pull request you agree that your contribution is licensed under AGPL-3.0-only,
and you confirm that you have the right to license it that way. You keep the
copyright in your work. There is no contributor agreement to sign.

## The most useful contribution

A book that `kepubverto` makes worse: one that passes a validator before the
conversion and fails after it. Please [open an issue](https://github.com/veripublica/kepubverto/issues)
with the smallest book that shows it, the command you ran, and what you
expected.

## Before a pull request

- For anything larger than a small fix, open an issue first, so we can agree on
  the approach before you spend time on it.
- **Never make a book worse.** A valid book stays valid after the conversion,
  and the markup added follows the grammar of the book's EPUB version.
- A change to what the conversion does is described in `docs/SPANS.md` first,
  in our own words, and the code follows that text.
- **No kepubify code.** kepubify is only run, as a black box, to compare span
  ids. Don't copy or translate its source, or that of any port of it.
- Don't commit real books. Tests build the files they need in code.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`
  and `cargo test --workspace` must pass.
