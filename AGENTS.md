# kepubverto: detail for code agents and maintainers

`README.md` is the short introduction. This file holds the detail and is kept
true at every release. What the conversion does, rule by rule, and every
measurement run are in [`docs/SPANS.md`](docs/SPANS.md). Past changes:
`CHANGELOG.md`. API docs: <https://docs.rs/kepubverto>.

Figures below name the versions they were measured on. Current version: 0.9.2.

## Scope

kepubverto converts an EPUB to a KEPUB for Kobo e-readers. It ships as a CLI
and library (crate `kepubverto`) and a WebAssembly package
(`@veripublica/kepubverto-wasm`), released together under one version. The web
page at <https://veripublica.github.io/kepubverto/> runs the WebAssembly build;
the book never leaves the browser.

In each content document the conversion makes four insertions:

1. `<span class="koboSpan" id="kobo.P.S">` around text runs and images.
2. `<div id="book-columns"><div id="book-inner">…</div></div>` around the
   contents of `<body>`.
3. One `<style>` element at the end of `<head>`.
4. The wrapper style fixes, which keep the book's own CSS working through the
   divs: a twin after each selector that names a child of `body`, in the
   style sheet or `<style>` that holds it, and one more `<style>` that keeps
   the book's `div` rules off the text (`docs/SPANS.md`, "The book's CSS
   through the wrapper"). `--wrapper-style-fixes off` leaves them out, which
   is the CSS kepubify writes.

On request it adds one more `<style>` (`--hyphens`, EPUB 3 only) and a further one (`--css`).
Where the NCX or the navigation document spells a file differently from the
manifest (`%27` against `'`), both are written in one valid spelling, because
Kobo's renderer otherwise counts the book twice (kepubify#107; `docs/SPANS.md`,
"File names in the table of contents").
It also removes the files a Mac's archiver adds to a ZIP (`__MACOSX/…`,
`.DS_Store`) when the book does not list them (`docs/SPANS.md`, "Leftover
files from other tools").
A content document is every manifest item of type `application/xhtml+xml`,
the navigation document included, or `text/html`.

Rules the code follows:

- **Never make a book worse.** A valid input stays valid. "Added findings = 0"
  counts every severity, usage included.
- **Surgical byte edits.** Documents are parsed with roxmltree to find byte
  offsets and our markup is inserted at them. Nothing is re-serialized. Entries
  the conversion does not change are copied verbatim, headers included. A
  converted entry keeps its header fields.
- **Span ids match kepubify 5.0.0** (`kobo.P.S`; 4.0.4 until 0.5.3), so
  reading positions and highlights survive a switch. Where a span would be
  invalid, it is counted and not written: the spans present are a subset of
  kepubify's, with the same ids. This is verified by running kepubify, not
  assumed. kepubify makes no promise of identical output across its own
  versions.
- **Fresh code.** No kepubify code, and no translation of it. Behaviour is
  written in `docs/SPANS.md` first and the code from that. kepubify is only a
  black-box test oracle. `LICENSING.md` says so; if that ever changes, its
  notice ships and that sentence changes.
- **Added markup follows the EPUB version's grammar.** For example, an EPUB 2
  `<style>` carries `type` and no `class`.
- **No C dependencies, no `unsafe`.** The core must build for
  `wasm32-unknown-unknown`.

## What it declines to do

- **It does not validate.** Invalid input is neither refused nor reported.
  [epubveri](https://github.com/veripublica/epubveri) does the checking and
  [epubsana](https://github.com/veripublica/epubsana) the repair; plugins and
  the web page run them first. epubveri is a run-time dependency only for the
  shared parts below. Its `validate_bytes` is used in tests alone and must stay
  out of the run-time path.
- **It has no image policy.** WebP and the like belong elsewhere.
- **It has no in-place mode.** The output is never the input.
- **It converts one book per run.** Batch conversion belongs to plugins and
  shell loops.
- **Its one OPF change is a file name's spelling** (above). The EPUB 2 cover
  fix waits on a device test, and must write EPUB 2 syntax in EPUB 2
  (`<meta name="cover">`, no `properties`), with namespace prefixes taken from
  the document. A reference that differs only in letter case is a broken one,
  left to epubsana.
- **It does not yet offer** kepubify's smart punctuation, find and replace,
  fullscreen CSS, or character-set rewriting. Each comes
  in its own release, with its own section in `docs/SPANS.md`. It never adds a
  generated title page.

## Install

Pre-built binaries are attached to every
[GitHub Release](https://github.com/veripublica/kepubverto/releases/latest), for
macOS (Intel and Apple Silicon), Windows (x64 and ARM) and Linux (x64 and ARM,
each as a fully static `musl` build plus a dynamically linked `gnu` variant).
They need no toolchain.

```sh
cargo install --locked kepubverto         # the CLI
npm install @veripublica/kepubverto-wasm  # WASM bindings for the browser
```

`--locked` builds with the exact dependency versions the release was tested
against. On Windows, Rust also needs Microsoft's linker, which comes with
[Build Tools for Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
when you tick *Desktop development with C++*.

## CLI

```
kepubverto -i <PATH> [OPTIONS]
```

The CLI follows the family spec, [veripublica conventions
v0.7](https://github.com/veripublica/conventions). It is a transformer: exactly
one `-i`, no positional paths, and no prompts off a TTY.

| Option | Meaning |
| --- | --- |
| `-i, --input <PATH>` | The input. |
| `-o, --output <PATH>` | The output file. Default `<input-stem>.kepub.epub`, beside the input. |
| `-f, --force` | Allow replacing an existing output. Never lifts the output-equals-input refusal. |
| `--hyphens <auto\|none>` | Turn hyphenation on or off in every converted document. `auto` leaves headings, table cells and the book's per-element choices alone; `none` overrides the book. Without it, the book decides. Not applied to an EPUB 2 book (CSS2 has no `hyphens`): a warning, `KEPUB-007` in JSON. |
| `--css <CSS>` | Add CSS to every converted document, after kepubverto's rules. Repeatable; all values go in one `<style>`. |
| `--wrapper-style-fixes <on\|off>` | `on` (the default): add CSS so the book's own rules keep their effect inside the `div#book-columns > div#book-inner` wrapper. `off`: leave the book's CSS as it is, as kepubify does. |
| `--format <human\|json>` | Report format. Default `human`. |
| `-V, --version` | Print the version, with the git hash when built from a checkout. |
| `-h, --help` | Print help. |

`--css` is refused (exit 2, nothing written) when a value is empty, cannot be
written safely in XML, refers to a file, has `@font-face`, or draws any finding
from epubveri's `check_style_text` at the book's version. That checks the
argument, not the book. Since epubveri 0.37 that check includes CSS values
(ADV-024), so `p { font-style: bold }` and `p { width: 150 }` are refused.
Since epubveri 0.41, EPUB 3 accepts a nested rule (CSS Nesting, `p { span { … } }`)
and refuses a selector with an undeclared namespace prefix (`svg|rect`) or a
comment left open; EPUB 2 still refuses nesting. A reader that does not know
CSS Nesting drops the nested rule, so it adds nothing there. Since epubveri
0.46 (styloria 0.21), `p::before:first-child`, `columns: stretch` and
`font-family: ui-serif foo` are refused, and `::part(a)::part(b)` is accepted.
Since epubveri 0.48, CSS-001 applies only to a `direction` or `unicode-bidi`
declaration the parsed style sheet keeps, so one inside `@supports` with a
condition that does not parse is accepted (EPUBCheck still reports it,
w3c/epubcheck#1781).

```sh
kepubverto -i book.epub                 # writes book.kepub.epub
kepubverto -i book.epub --hyphens auto
kepubverto -i book.epub --css 'p { text-indent: 1.5em; margin: 0 }'
kepubverto -i book.epub -o out/book.kepub.epub -f
find . -name '*.epub' ! -name '*.kepub.epub' -print0 | xargs -0 -n1 kepubverto -i
```

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Every content document was converted, or already had been. |
| `1` | The book was written, but some documents were left as they were. Each is named on stderr, or as a finding in the JSON report. |
| `2` | kepubverto could not run: a usage error, a refused `--css`, an unreadable EPUB, an output path that is the input, an existing output without `-f`, or an I/O failure. |

### JSON report

`--format json` prints one JSON object on stdout: the family's shared envelope
([FORMATS](https://github.com/veripublica/conventions/blob/main/FORMATS.md)),
with `output` naming the book written. The input's `summary` counts the content
documents by outcome:

```json
"summary": { "documents": 12, "converted": 11, "already_converted": 0,
             "nothing_to_do": 0, "left_alone": 1, "spans": 4210,
             "removed": 2, "twins": 0 }
```

`removed` counts the leftover files taken out of the container, `twins` the
selector twins the wrapper style fixes added (0 with `--wrapper-style-fixes off`).

Each document left as it was is one `finding`, with its path as `location` and
the reason as `message`. The `code` is epubcheck's where epubcheck grades the
same state as an error or worse, and kepubverto's own otherwise. A document left
alone is always at least an error, so the input is `problems` and the exit code
`1`.

| The document | `code` | `severity` |
| --- | --- | --- |
| is not well-formed XML | `RSC-016` | fatal |
| has no XHTML `<body>` | `RSC-005` | error |
| is named in the manifest but missing from the container | `RSC-001` | error |
| is UTF-16 (`application/xhtml+xml` in EPUB 3) | `HTM_058` | error |
| is UTF-16 (`text/html` in EPUB 3, which epubcheck grades only as a warning, or any item in EPUB 2, where UTF-16 is allowed) | `KEPUB-006` | error |
| is in UCS-4, EBCDIC or another declared encoding | `RSC-028` | error |
| … declared under a name epubcheck's XML parser does not take | `RSC-016` | fatal |
| is not UTF-8, and declares no other encoding | `KEPUB-001` | error |
| is past the XML safety limits | `KEPUB-002` | error |
| already uses an id the conversion would add | `KEPUB-003` | error |
| declares an entity that expands to markup | `KEPUB-004` | error |
| cannot be read out of the container | `KEPUB-005` | error |

`--hyphens` on an EPUB 2 book, which it is not applied to, is one more
`finding` with no `location`: `KEPUB-007` at `warning`. It does not change the
exit code.

A book that cannot be read, or written after converting, is an input with
`status: "error"` and exit `2`. A refusal (the output is the input, or exists
without `-f`) and a usage error print no envelope, only a line on stderr.

### From kepubify

| kepubify | kepubverto |
| --- | --- |
| `kepubify book.epub` | `kepubverto -i book.epub` |
| `-o, --output PATH` | `-o, --output PATH` (a file, not a directory) |
| several inputs, or a directory | one `-i` per run; let the shell loop |
| `-i, --inplace` (no `_converted` suffix) | not needed: the output is always `<name>.kepub.epub` |
| `-u, --update` (do not overwrite) | the default: an existing output is replaced only with `-f` |
| `--calibre` (`.kepub` extension) | `-o book.kepub` |
| `--no-preserve-dirs`, `-x, --copy` | not needed: one book per run |
| `--add-dummy-titlepage`, `--no-add-dummy-titlepage` | never adds one (kepubify adds one when a heuristic says so) |
| `--hyphenate` | `--hyphens auto` |
| `--no-hyphenate` | `--hyphens none` |
| `-c, --css` | `--css` (no short flag), with the refusals above |
| (the wrapper divs, the book's CSS left as it is) | the wrapper divs, and CSS that keeps the book's rules working through them; `--wrapper-style-fixes off` for kepubify's CSS |
| `--smarten-punctuation`, `--fullscreen-reading-fixes`, `-r, --replace`, `--charset` | not yet |
| `-v, --verbose` | not yet |
| `--version` | `-V, --version` |

Option names follow the family's rules and the language the option writes, not
kepubify's spelling. A new long name is checked against the family's registry
first. The short-flag set is closed.

## API

### Rust

```rust
let book = std::fs::read("book.epub")?;
let conversion = kepubverto::convert(&book)?;
for (path, reason) in conversion.left_alone() {
    eprintln!("{path} was left as it was: {reason}");
}
std::fs::write("book.kepub.epub", &conversion.epub)?;
```

- `convert(&[u8])` and `convert_with(&[u8], &Options)` return
  `Result<Conversion, Error>`.
- `Options { hyphens: Option<Hyphens>, css: Vec<String>, wrapper_style_fixes:
  bool }` mirrors `--hyphens`, `--css` and `--wrapper-style-fixes`.
  `Options::default()` has `wrapper_style_fixes: true`.
- `Conversion` holds `epub`, `documents` (one `Document { path, media_type,
  outcome }` per content document, in manifest order), `epub3`, `removed`
  (the leftover entries taken out, in container order) and `hyphens_skipped`
  (`hyphens` asked for on an EPUB 2 book, which gets none), `twins` (with
  `wrapper_style_fixes`: each file that got selector twins, and how many), plus
  `left_alone()`, `complete()` and `spans()`.
- `Error` is `NotAnEpub`, `TooLarge`, `Unreadable`, `Write` or `Css`. A document
  that cannot be converted is not an error: it is an `Outcome` with a `Reason`.
  `Reason::code_for(media_type, epub3)` gives the code and severity of the
  table above. `Reason::code(media_type)` is EPUB 3's grade.
- `container` and `content` are public modules, and `codes` holds the
  `KEPUB-00N` constants.

### WebAssembly

```js
import init, { convert, version } from "@veripublica/kepubverto-wasm";

await init();
const r = convert(new Uint8Array(await file.arrayBuffer()));
// r.epub, r.complete, r.documents, r.removed, r.hyphens_skipped, r.twins
convert(bytes, "auto");                                  // --hyphens auto
convert(bytes, undefined, ["p { text-indent: 1.5em }"]); // --css
convert(bytes, undefined, undefined, false);             // --wrapper-style-fixes off
```

The result is byte for byte what the CLI writes. `convert` throws on an
unreadable book, on a `hyphens` value other than `"auto"` or `"none"`, and on a
refused `css` value (the message starts `extra CSS:`).
`kepubverto-wasm/README.md` has the full shape.

## Limits

| Limit | Value | Constant |
| --- | --- | --- |
| Entries in the container | 10,000 | `container::MAX_ENTRIES` |
| One inflated entry | 64 MiB | `container::MAX_ENTRY_BYTES` |
| All inflated entries | 256 MiB | `container::MAX_INFLATED_BYTES` |

Before every roxmltree parse, `epubveri::xmlguard::check` applies the family's
XML limits (nesting depth, entity expansion, attribute and element counts). A
document past them is left alone (`KEPUB-002`).

A document is also left alone when it is not UTF-8, is not well-formed XML, has
no XHTML `<body>`, already uses an id the conversion would add, or declares an
entity that expands to markup. A document with a `koboSpan` already in it counts
as already converted: converting twice changes nothing.

## Measurements

From the test shelf, 452 real books (the family's shelf as it stands since
2026-12-19, manifest `ebook-shelf-2026-12-19`), kepubify 5.0.0 as the oracle
(4.0.4 until 2026-11-22). The shelf is private and never goes to public CI.
Latest run: 2026-12-20 (0.9.2, the update round of 2026-12-20), graded by
epubveri 0.61.0, with no option (the wrapper style fixes on) and with `--hyphens auto`
plus two `--css` values. The output is byte for byte 0.9.1's in all 452, in
both modes. Every earlier run is in `docs/SPANS.md`; runs before 2026-12-20
were on a larger, partly different shelf.

- Findings added by the conversion, every severity: **0**.
- Books whose spans are identical to kepubify 5.0.0's: **439**; 13 differ, not
  yet analysed one by one on this shelf. In the 16 of the 562-book shelf,
  as analysed on 2026-11-22: 8 have a block inside a `p`, which kepubify's HTML
  parser rebuilds; 5 have spans left out where they would be invalid, the rest
  carrying kepubify's ids; 2 have matching ids with text that differs where
  the bytes do not decode; and 1 is already a KEPUB, which kepubify 5 copies
  unchanged and kepubverto converts in its one document without spans.

Converted books have also been read on a real Kobo.

## Where the output differs from kepubify 5.0.0

These come from different goals. kepubify reads through an HTML parser and
writes polyglot XHTML/HTML that both kinds of parser can read; its author has
said it is deliberately not necessarily DTD-valid (pgaskin/kepubify#118).
kepubverto holds itself to what epubcheck and epubveri accept, and reads
documents as XML, as the EPUB specification requires.

On the test shelf (562 books, 2026-11-11), kepubify 5.0.0 added findings to
545 books: 49,429 by epubveri 0.40.1, nearly all `RSC-005`, and 18,146 errors
by EPUBCheck 5.4.0. kepubverto 0.5.0 added none by epubveri; EPUBCheck counts
35 more errors in 9 EPUB 2 books that were invalid already, as
`docs/SPANS.md` explains. The differences, checked against 5.0.0 on small
documents (2026-12-05, epubveri 0.55.0):

- kepubify writes `<meta charset="UTF-8" />` into every document. XHTML 1.1's
  `meta` has no `charset`, so each EPUB 2 document gains an error.
- kepubify's `<style class=…>` is not allowed on an XHTML 1.1 `<style>`: an
  error in each EPUB 2 document. In EPUB 3 each `<style>` it adds, its
  `--hyphenate` and `--css` ones included, carries an obsolete `type`.
- kepubify wraps text and images wherever it finds them, including where a span
  is not allowed: an `img` in a `picture`; the text of an `option` with a
  `label` or in a `datalist`, of an `rp`, and of a `time` without `datetime`;
  and in EPUB 2, text directly in a `blockquote`. kepubverto counts these and
  leaves the span out, so every span it adds carries kepubify's id.
- kepubify also wraps an `img` with no `alt` that its `figure`'s caption stands
  in for. The span ends HTML's exception and the image becomes `RSC-005`
  (epubveri 0.39.0 on; EPUBCheck 5.4.0 does not report it). kepubverto counts
  the image and leaves its span out (#2).
- kepubify's `--css` writes the value as it is: one holding `</style>` ends the
  element there, and the rest becomes markup. kepubverto refuses a value that
  would add a finding.
- kepubify rewrites what it does not change: the XML declaration's encoding,
  entity references (`&nbsp;` becomes `&#160;`, `&mdash;` the character itself),
  line endings and some whitespace. kepubverto changes only the bytes it adds.
- A book with a `koboSpan` in any document is copied unchanged by kepubify,
  its other documents included. kepubverto converts each document that has
  none.

kepubify 4.0.4 also read `<div/>` and `<pre/>` as left open, so the rest of the
chapter ended up inside them (122 of 544 shelf books had one, 2026-10-05), and a
book converted twice got its style rule twice. 5.0.0 does neither.

## Layout

| Path | Holds |
| --- | --- |
| `src/lib.rs` | `convert`, `Options`, `Conversion`, `Error` |
| `src/main.rs` | The CLI, the envelope |
| `src/container.rs` | Reading the zip and the package document; the limits |
| `src/zipwrite.rs` | Writing the container; unchanged entries verbatim |
| `src/content.rs` | One content document: spans, divs, style, outcomes and codes |
| `src/segment.rs` | Sentence segmentation |
| `src/css.rs` | Checking and writing `--css` |
| `src/wrapper.rs` | `--wrapper-style-fixes`: selector twins |
| `src/names.rs` | One spelling for a file in the manifest, the NCX and the nav |
| `tests/convert.rs` | Conversion rules |
| `tests/validity.rs` | Fixtures graded by epubveri before and after |
| `tests/names.rs` | File-name spelling, graded by epubveri before and after |
| `tests/cli.rs` | Exit codes, refusals, output naming |
| `docs/SPANS.md` | The behaviour document, written before the code |
| `kepubverto-wasm/` | The WebAssembly member and the web page (`demo/`) |
| `scripts/` | `bump.sh`, `preflight.sh`, `wait-runs.sh`, `release-verify.sh` |
| `examples/test_books.rs` | The release run over epub-test-books (verdicts, findings, characters, attributes) |

Dependencies:

- **epubveri:** `xmlguard::check`, `envelope`, `htm::declare_dtd_entities` and
  `htm::xhtml_entity`, `encoding`, `ids`, `check_style_text` and
  `style_text_urls`. These are never a second copy.
- **styloria:** `serialize_stylesheet_for_xml`.
- **zip:** reading only.
- **flate2 (zlib-rs):** raw inflate in `Container::read`.
- **roxmltree:** parsing.

The release-asset layout (`release-binaries.yml`, `SHA256SUMS.txt`) is a contract
with the plugins. The two publish workflows are named in trusted publishing, so
they must not be renamed.

## Build and test

CI runs these on every push to `main` and on pull requests:

```sh
cargo fmt --all --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo build --lib --target wasm32-unknown-unknown --locked
cargo build -p kepubverto-wasm --target wasm32-unknown-unknown --locked
```

CI also builds against the declared minimum epubveri and compiles at the MSRV,
1.95, the family's one Rust version. `scripts/preflight.sh X.Y.Z` runs all of these before a release, with the
release checks.

Preflight also converts every book of the latest epub-test-books release, read
in place from `../epub-test-books` at its tag (the family's RELEASING §4), and
fails on a book whose epubveri verdict gets worse, that gains a finding,
where a character of the original becomes U+FFFD or disappears, where an
attribute value of the original changes or an attribute the conversion does
not write appears, or whose output holds a character that is nowhere in the
original and not one kepubverto writes. A book whose verdict goes from invalid
to valid is listed, not failed:

```sh
cargo run --release --locked --example test_books -- ../epub-test-books/books
```

Any change to behaviour goes in `docs/SPANS.md` first, and `LICENSING.md` lists
what the conversion adds to a book: update it when the scope grows. A behaviour
change also needs the shelf run before release, with 0 findings added, recorded
in `docs/SPANS.md`.

## Contributing and licence

Pull requests are welcome under AGPL-3.0-only (`CONTRIBUTING.md`); contributors
keep their copyright and sign nothing. Issues are welcome too.

`AGPL-3.0-only` (`LICENSE`, `LICENSING.md`). Until 0.6.2 kepubverto was also
offered under a commercial licence; that offer has ended.

"Kobo" stays out of the name and branding (a Rakuten trademark); "for Kobo
e-readers" is fine.
