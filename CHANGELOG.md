# Changelog

All notable changes to `kepubverto` (and the `kepubverto-wasm` bindings, which
track the same version) are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
kepubverto is pre-1.0, so breaking changes land as minor-version bumps
(`0.x.0`), per [Cargo's SemVer compatibility
rules](https://doc.rust-lang.org/cargo/reference/semver.html).

## [0.9.2] - 2026-12-20

### Changed

- epubveri 0.61.0, styloria 0.26.0 and zip 9.10.0, and windows-sys and
  windows-link 0.101.0 in the lock (the family's update round of 2026-12-20,
  the versions epubveri 0.61.0 and epubsana 0.54.0 hold).

## [0.9.1] - 2026-12-18

### Fixed

- **An image in a `nav` is no longer wrapped in a span.** A link in the
  navigation document that holds only an image (its `alt` is the label) lost
  its text to the span around the image, and a valid EPUB 3 book became
  invalid (RSC-005, by epubcheck 5.4.0 and epubveri). The image is counted, so
  every other span keeps kepubify's id, and left as it was. Found by the new
  release run over epub-test-books v0.14.0 (`label-img-alt`).

### Changed

- epubveri 0.59.0, and indexmap 2.15.0, roxmltree 0.21.3 and zlib-rs 0.6.10
  in the lock (the family's update round of 2026-12-17). roxmltree now refuses
  a character reference to a surrogate or above U+10FFFF and a processing
  instruction named `xml` in any case: a content document with one is left as
  it was, with a warning, as any document that is not well-formed.

### Added

- `examples/test_books.rs`, run by `scripts/preflight.sh` before every
  release: converts every book of the latest epub-test-books release and fails
  on a worse epubveri verdict, an added finding, or a character of the
  original that becomes U+FFFD or disappears.

## [0.9.0] - 2026-12-14

### Changed

- **The book's own CSS keeps working inside the wrapper divs, by default.**
  The `div#book-columns > div#book-inner` wrapper every KEPUB gets changes the
  document tree, so two kinds of the book's CSS rules stopped doing what the
  book meant: a rule naming a child of `body` (`body.titleleaf > p`) matched
  nothing, and a plain `div` rule reached the text through the wrapper
  (`div { font-weight: bold }` turned a whole book bold). Now each such
  selector gets a twin through the wrapper (`body.titleleaf > div > div > p`),
  written right after it in the same selector list, in the style sheet file or
  `<style>` that holds it, and one more `<style>` makes the wrapper inherit
  the text properties from `body`. Both are CSS2, valid in EPUB 2 and EPUB 3;
  a twin is added only where its own text draws no epubveri finding. On the
  730-book test shelf: findings added 0, spans unchanged, no rule matching an
  element it did not match before. kepubify and calibre add the same wrapper
  and leave the CSS as it is.

### Added

- **`--wrapper-style-fixes <on|off>`** (`Options::wrapper_style_fixes`,
  `true` by default; the WebAssembly `convert`'s fourth argument). `off`
  leaves the book's CSS as it is, as kepubify does: the output is 0.8.0's.
- `Conversion::twins` lists the files that got twins and how many; the summary
  line, `--format json`'s `summary.twins` and the WebAssembly result's
  `twins` give the total.
- The web page has a switch for it, "The book's styles".

## [0.8.0] - 2026-12-10

### Changed

- **EPUB 2: `--hyphens` is not applied, with a warning.** EPUB 2 style sheets
  are CSS2, which has no `hyphens` property, and a Kobo reads only the
  prefixed `-webkit-hyphens`, which CSS2 does not allow either. From epubveri
  0.58.0 on both are an error in an EPUB 2 book (CSS-008), so the rule would
  make a valid book invalid. The book is converted without it; the CLI prints
  a warning, and `--format json` carries a `KEPUB-007` finding at `warning`
  (the exit code is unchanged). EPUB 3 is not affected.
- **EPUB 2: a `--css` value that goes beyond CSS2 is refused** (exit 2,
  nothing written), as epubveri 0.58.0 grades it: `::before` where CSS2 writes
  `:before`, a media query where CSS2 takes a media type, a property or value
  CSS2 does not define.
- epubveri 0.58.0 (was 0.56.0) and styloria 0.25.0 (was 0.24.0), the versions
  epubveri 0.58.0 and epubsana 0.52.0 use; with them memchr 2.8.4,
  getrandom 0.4.4 and r-efi 7.2.0.

### Added

- `Conversion::hyphens_skipped`, and `hyphens_skipped` in the WebAssembly
  result: `hyphens` was asked for and not applied, because the book is EPUB 2.

### Security

- serde_json 1.0.157 (was 1.0.154), for RUSTSEC-2026-0649, -0650 and -0659,
  and serde 1.0.230 (1.0.229 is yanked). kepubverto writes JSON and parses
  none, so none of the three reached it.

## [0.7.1] - 2026-12-06

### Fixed

- EPUB 2: a `--css` value with a declaration that has no value, such as
  `p { color: }`, is refused. It was written into the book, where CSS 2 makes
  it an error (CSS-008 from epubveri 0.56.0 on). EPUB 3 is not affected.

### Changed

- epubveri 0.56.0 (was 0.55.0) and styloria 0.24.0 (was 0.23.2), the versions
  epubveri 0.56.0 and epubsana 0.50.0 use.

## [0.7.0] - 2026-12-05

### Added

- The files a Mac's archiver adds to a ZIP are removed from the book: every
  entry in a top-level `__MACOSX` folder, and every `.DS_Store`. No reading
  system uses them, and a validator reports a file in `__MACOSX` as one the
  manifest does not list. An entry the manifest lists is kept. kepubify
  removes them too. The run reports the count: `removed` in the JSON summary,
  on the summary line, and in the library's `Conversion` and the wasm result.

### Changed

- Rust API: `Conversion` has a new public field, `removed`. Code that builds
  a `Conversion` itself, or matches it field by field, has to name it.
- kepubverto is licensed under AGPL-3.0-only alone. It is no longer also
  offered under a commercial licence, and `LICENSE-COMMERCIAL.md` is gone from
  the repository, the release archives and the npm package. Pull requests are
  now welcome under AGPL-3.0-only; contributors keep their copyright and sign
  nothing (`CONTRIBUTING.md`). Earlier versions keep the terms they were
  released under.

## [0.6.2] - 2026-12-04

### Fixed

- EPUB 3: the text of an `rp`, and of a `time` with no `datetime` attribute, is
  no longer wrapped in spans. HTML allows only text there, so a valid book with
  either became invalid (RSC-005). Both are still counted, so every other span
  keeps its id.

### Changed

- EPUB 2: a `--css` value with a comment that is never closed is refused, as in
  EPUB 3. epubveri reports it as an error (CSS-008) from 0.53.0 on.
- Dependencies, the update round of 2026-12-03: epubveri 0.55.0 (was 0.51.2)
  and pin-project-lite 0.2.19 (was 0.2.18, yanked from crates.io).

## [0.6.1] - 2026-11-29

### Changed

- The crate manifest no longer sets `homepage`, which was the same as
  `repository`; crates.io links the repository either way. The wasm package
  keeps it for npm.
- Dependencies, the update round of 2026-11-29: epubveri 0.51.2 (was 0.50.0),
  styloria 0.23.2 (was 0.23.1), zip 9.9.0 (was 9.8.1, used for reading
  only), zlib-rs 0.6.9, crc32fast 1.5.6, constant_time_eq 0.6.2. Converted
  books are byte for byte 0.6.0's on the test shelf, and graded by epubveri
  0.51.2 the conversion adds no findings.

## [0.6.0] - 2026-11-23

### Fixed

- EPUB 3: the text of an `option` with no `label` attribute, outside a
  `datalist`, is wrapped in spans. HTML's content model allows phrasing
  content there, and kepubify 5.0.0 adds the same spans with the same ids.
  With `label`, or in a `datalist`, an `option` holds text only, and it is
  still counted and not wrapped. EPUB 2's `option` is unchanged (text only).
- The text of a `textarea` is no longer counted, as kepubify 5.0.0 does not
  count it, so the spans after one in the same paragraph get kepubify 5's ids.
  It was counted and not wrapped. The same holds for `title`, `iframe`,
  `xmp`, `noembed` and `noframes` in the body, which an HTML parser reads as
  text alone; text in them is an error already.

### Changed

- Span numbering follows kepubify 5.0.0, which is now the test oracle. A
  CDATA section in a content document is text: its content joins the text on
  either side and is segmented and wrapped with it, where 4.0.4 treated it like
  a comment. A span that starts or ends inside a section closes the section
  before the tag and opens it again after, so the text is unchanged. On the
  test shelf (562 books, none with CDATA in body text) the output is byte for
  byte 0.5.3's.
- The minimum supported Rust version is 1.95 (was 1.88), the version every
  veripublica crate declares. zip 9.8.1 needs at least 1.89.
- zip 9.8.1 (was 9.7.0), used for reading only. The output is byte for byte
  the same on the test shelf.
- epubveri 0.50.0 (was 0.47.0) and styloria 0.23.1 (was 0.21.0). Converted
  books are byte for byte the same on the test shelf, and graded by epubveri
  0.50.0 the conversion adds no findings. `--css` follows epubveri 0.48's
  CSS-001: a `direction` or `unicode-bidi` declaration the parsed style sheet
  does not keep, such as one inside `@supports foo { … }`, is now accepted in
  EPUB 3.

## [0.5.3] - 2026-11-18

### Changed

- epubveri 0.47.0 (was 0.43.0), styloria 0.21.0 (was 0.20.0) and zip 9.7.0
  (was 9.5.1). Converted books are byte for byte the same as 0.5.2's on the
  562-book shelf, with no option and with `--hyphens auto` plus two `--css`
  values, and graded by epubveri 0.47.0 they gain no findings at any
  severity.
- `--css` follows styloria 0.21's CSS rules, in EPUB 3 and EPUB 2. Now
  refused: a pseudo-class that may not follow a pseudo-element
  (`p::before:first-child`), the `column-width` and `columns` values the CSS
  specification dropped (`stretch`, `min-content`, `max-content`,
  `fit-content`, `contain`), and `ui-serif`, `ui-sans-serif`, `ui-monospace`
  or `ui-rounded` used as a family name (`font-family: ui-serif foo`). Now
  accepted: `::part(a)::part(b)` and `::-webkit-scrollbar:horizontal`.

## [0.5.2] - 2026-11-14

### Fixed

- A converted book whose table of contents spells a file name differently
  from its manifest, such as `Agatha%27nin.html` against `Agatha'nin.html`,
  no longer opens halfway through on a Kobo with its page count doubled.
  Kobo's renderer matches the two by the name as written, so it counted
  the book twice (kepubify#107). Seen on a Kobo with firmware 4.38.23852:
  a book converted by 0.5.1 opened on page 89 of 178, and the same book with
  the names matched showed the normal count.
- kepubverto now writes both names the same way, in a valid spelling: the
  manifest's, with a raw space in it written `%20`. Only those attribute
  values change, in the package document, the NCX or the navigation
  document. Names that already agree are left alone, as is a name that
  differs only in letter case, which is a broken reference for epubsana to
  repair.
- A KEPUB converted by an earlier version is fixed by converting it again:
  its documents stay as they are, and only the names change.
- On the 562-book shelf, with no option and with `--hyphens auto` plus two
  `--css` values: 553 books come out byte for byte as with 0.5.1, the 9
  whose names disagreed now agree, and graded by epubveri 0.43.0 the
  conversion adds no findings at any severity.

## [0.5.1] - 2026-11-14

### Changed

- epubveri 0.43.0 (was 0.40.1) and styloria 0.20.0 (was 0.19.0). Converted
  books are byte for byte the same as 0.5.0's on the 562-book shelf, with no
  option and with `--hyphens auto` plus two `--css` values, and graded by
  epubveri 0.43.0 they gain no findings at any severity.
- `--css` in an EPUB 3 book follows epubveri 0.41's CSS rules: a nested
  style rule (`p { span { color: red } }`) is now accepted, and a selector
  with an undeclared namespace prefix (`svg|rect`) or a comment that runs to
  the end of the value is now refused. In EPUB 3 and EPUB 2, a custom
  property value that cannot fit `<declaration-value>` (`--x: a)`) and a
  pseudo-element after `::before` (`p::before::before`) are now refused.

## [0.5.0] - 2026-11-11

### Fixed

- An `img` with no `alt` that is alone in a `figure` with a caption is no
  longer wrapped in a span (#2). HTML lets such an image leave out `alt`,
  and the span ended that exception, so a valid EPUB 3 book gained an
  RSC-005 error for every such image. The image is counted and its span left
  out, so every other span keeps kepubify's id. epubveri reports this from
  0.39.0 on; EPUBCheck 5.4.0 does not.
- On the 562-book shelf, graded by epubveri 0.40.1 with no option and with
  `--hyphens auto` plus two `--css` values: findings added 0 at every
  severity. The one shelf book with such a figure is EPUB 2, where its image
  was already an error; the image now has no span there either.

### Changed

- **Breaking:** `Conversion` has a new public field, `epub3`. Code that
  builds a `Conversion` itself must set it.
- New `Reason::code_for(media_type, epub3)`. A UTF-16 document in an EPUB 2
  book now gets `KEPUB-006` (error) in the `--format json` report and on
  the web page, not `HTM_058`: OCF 2.0.1 § 1.3 allows UTF-16 there.
  `Reason::code` is unchanged and gives EPUB 3's grade.
- epubveri 0.40.1 (was 0.37.1). Its CSS changes since 0.37.1 do not change
  which `--css` values are accepted: `@charset` labels are read only from a
  file's bytes, and a `url()` nested in another function was already
  refused, like every `url()`.

### Security

- zip 9.5.1 (was 9.3.0), with the family (R19). Its changes are in writing
  and extraction, which kepubverto does not use.

## [0.4.0] - 2026-11-04

### Security

- zip 9.3.0 (was 9.1.3), for reader fixes merged after 9.1.3 that no advisory
  listed yet on 2026-11-03. kepubverto opens untrusted files with it. On the
  562-book shelf, no book that opened before is refused now.
- roxmltree 0.21.2 (was 0.21.1), which fixes a stack overflow on deeply nested
  elements. `xmlguard` already stopped such a document before the parse.

### Changed

- epubveri 0.37.1 (was 0.35.0) and styloria 0.19.0 (was 0.17.0). This changes
  which `--css` values are accepted, and only that:
  - A value its property cannot take is now refused, such as `p { font-style:
    bold }` or `p { width: 150 }` (epubveri's ADV-024).
  - Names the CSS specifications define are no longer refused as unknown, such
    as `size`.
  - In an EPUB 2 book, CSS2's own names are accepted, such as `marker-offset`.
- With no option and with `--hyphens auto` plus two `--css` values, the converted
  book, stderr and the exit code are byte for byte the previous build's on the
  562-book shelf. Findings added: 0 at every severity.

## [0.3.1] - 2026-10-29

### Changed

- The container is written by kepubverto itself (`src/zipwrite.rs`, taken
  from epubsana 0.36.0), not by `zip`. An entry the conversion did not change
  is copied verbatim: local header, data, data descriptor and central record,
  only the local-header offset moved. Before, its extra fields were dropped
  from both headers. A converted document keeps every header field of the
  original (time, attributes, extra fields, entry comment) but CRC, sizes and
  the data-descriptor flag. The archive comment is kept. On the 562-book
  shelf, every entry's contents are byte for byte 0.3.0's, and every entry
  left unchanged is byte for byte the input's.

- epubveri 0.35.0 (was 0.33.0) and styloria 0.17.0 (was 0.16.1). For
  `--css`, a selector that fails only on a code point the CSS Syntax draft
  may take out of names (`.‣ {}`, w3c/csswg-drafts#7129, under review) no
  longer draws epubveri's CSS-008, so such a value is accepted; epubcheck
  accepts it too. A value invalid in both readings is still refused.

### Security

- zip 9.1.3 (was 9.0.4), the floor raised with it, for GHSA-m665-v7pm-7grj,
  GHSA-gmfj-vffv-32pw and GHSA-wjr6-mhvj-cjvm. zip now only reads the
  container. epubveri 0.35.0 found that the last one's fallback to an
  earlier end record is still so in 9.1.3; kepubverto does not validate,
  and such a book is epubveri's to refuse before conversion.

## [0.3.0] - 2026-10-23

### Added

- `--css <CSS>` (library: `Options::css`), repeatable: adds the user's CSS
  to every converted document, in one `<style>` after the style rule and
  the hyphenation rule, in the form the EPUB version allows. The values
  are written back by styloria's `serialize_stylesheet_for_xml`, so the
  element holds no `<`, `&` or `]]>`. A value is refused (exit 2, nothing
  written; `Error::Css` in the library) when it cannot be written that way,
  refers to a file, has `@font-face`, holds no CSS, or would add a finding:
  it is checked with epubveri's `check_style_text` by the book's EPUB
  version, advisory checks included. kepubify's `-c` is not accepted.
  docs/SPANS.md, "Extra CSS".
- kepubverto-wasm: `convert(epub, hyphens, css)` takes the `--css` values
  as a third, optional argument; a refused value throws `extra CSS: …`.
  The web page has an "Extra CSS" box.
- `CssReason` displays the reason alone, without the value number.

### Changed

- epubveri 0.33.0 (was 0.31.0), for `check_style_text`; styloria 0.16.1
  is now a direct dependency, at epubveri's own requirement.
- `content::convert` takes the extra CSS as a fourth argument.

## [0.2.3] - 2026-10-21

### Changed

- epubveri 0.31.0 (was 0.30.0), which moves to styloria 0.15. kepubverto
  uses none of what changed (stylesheet decoding and `url()` scans in
  `css`, a new `NEXT-018` id): on all 562 shelf books, with no option and
  with `--hyphens auto` and `none`, the converted book, the JSON report,
  stderr and the exit code are byte for byte those of 0.2.2.

## [0.2.2] - 2026-10-18

### Changed

- epubveri 0.30.0 (was 0.29.1), which moves to styloria 0.13. kepubverto
  uses none of what changed (selector checks in `css`, a new `ADV-017`
  id): on all 562 shelf books the converted book, the JSON report, stderr
  and the exit code are byte for byte those of 0.2.1. zip stays at 9.0.4,
  the version epubveri and epubsana use.

## [0.2.1] - 2026-10-17

### Changed

- zip 9 (`>= 9.0.4`), which clears RUSTSEC-2026-0367, -0368 and -0369 (zip
  below 9.0.0; kepubverto never called the affected `extract`). epubveri
  0.29.1, tsify 0.5.8 and the compatible updates. Without options the
  converted entries are the same as 0.2.0's on all 562 shelf books.
- An entry copied unchanged keeps the "made by" system and the file
  attributes the input gives it. zip 8 rewrote both to Unix ones.
- Under zip 9, stored and deflated entries are inflated from their raw
  bytes, as epubveri and epubsana do, and untouched entries are copied
  without extra fields, as zip 8 copied them. So a book with an entry whose
  header understates its size, or with an Info-ZIP Unix extra field
  (0x7875), converts as it did with 0.2.0; zip 9 alone refuses both.

### Fixed

- An entry whose CRC is wrong no longer stops the conversion (exit 2, or a
  document left alone); epubcheck ignores the CRC too.
- `kepubverto-wasm`: `convert` returns its result as `tsify::Ts`, since
  `into_wasm_abi` leaked memory (tsify issue #65). The `.d.ts` types are
  unchanged.

## [0.2.0] - 2026-10-15

### Added

- `--hyphens <auto|none>` adds CSS that turns hyphenation on or off in every
  converted document; without it, the book's own CSS decides. `auto` leaves
  headings, table cells and the book's per-element choices alone; `none`
  overrides the book. It writes `-webkit-hyphens`, which Kobo readers use,
  and the standard `hyphens`, in the `<style>` form each EPUB version allows.
  kepubify's `--hyphenate` / `--no-hyphenate` map to `auto` / `none`
  (docs/SPANS.md, "Hyphenation").
- Library: `convert_with(&epub, &Options)` and `Hyphens`; `convert` is
  `convert_with` with the default options. `content::convert` takes the
  hyphenation setting as a third argument.
- Web page and `kepubverto-wasm`: a hyphenation choice, and
  `convert(epub, hyphens?)`.
- `--format json`: the family's shared envelope (FORMATS, conventions
  v0.7), with `output`, a per-input `summary` of the documents by outcome,
  and one `finding` per document left as it was, coded as epubcheck codes
  the same state where it grades it an error or worse, `KEPUB-001` to
  `KEPUB-006` otherwise (README, "Machine-readable output"). An EPUB that
  cannot be read, or a book that cannot be written, is an `error` input; a
  refusal or a usage error prints no envelope.
- Library: `Reason::code(media_type)` gives that code and severity;
  `Document::media_type`; `Reason::Utf16` and `Reason::Encoding` say which
  encoding a document left alone for its encoding is in, read with
  epubveri's `encoding::sniff`. `content::codes` holds the `KEPUB-` codes.
- `kepubverto-wasm`: a document left as it was carries `code` and
  `severity`, as in the CLI's `--format json`. The web page shows them.

### Changed

- Requires epubveri 0.28 (its `encoding` module, which classifies a
  document's encoding the way epubcheck does, and `Input::transformed`).
- Conforms to veripublica conventions v0.7 (was v0.6): `--help` says so, and
  the envelope's `convention` is `"0.7"`.
- `Reason::NotUtf8` now means only *not UTF-8, with no sign of another
  encoding*; the other cases are `Reason::Utf16` and `Reason::Encoding`.

## [0.1.1] - 2026-10-12

### Fixed

- The style element no longer makes a valid EPUB 2 book invalid. 0.1.0 wrote
  kepubify's `<style type="text/css" class="kobostylehacks">` in every
  document. XHTML 1.1 allows no `class` on `<style>`, so epubcheck reported an
  error (RSC-005) in each converted EPUB 2 document. In EPUB 3 the obsolete
  `type` added a usage finding (RSC-036) per document. The element now
  follows the EPUB version: `<style type="text/css">` in EPUB 2,
  `<style class="kobostylehacks">` in EPUB 3. The rule inside is unchanged.

### Changed

- The validity tests fail on any finding the conversion adds, usage
  included, not only on errors. They grade with epubveri 0.25, the first
  release that reports the EPUB 2 `<style>` errors.

## [0.1.0] - 2026-10-09

### Added

- The conversion: `koboSpan` elements around sentences and images, numbered
  as kepubify 4.0.4 numbers them; the `book-columns`/`book-inner` divs; the
  `kobostylehacks` style rule. The behavior is specified in `docs/SPANS.md`.
- Markup is inserted at byte offsets, so every other byte of a document is
  kept, and entries the conversion does not touch are copied from the archive
  unchanged.
- Where a span would be invalid, it is counted and left out: the book gains
  no errors and every added span keeps kepubify's id.
- Manifest items declared `text/html` are converted too, when they parse as
  XML, as kepubify converts them.
- The CLI (`kepubverto -i book.epub` → `book.kepub.epub`), following the
  veripublica conventions v0.6.
- `kepubverto-wasm`, and a page that converts a book in the browser.
