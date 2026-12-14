# kepubverto-wasm

WebAssembly bindings for [**kepubverto**](https://github.com/veripublica/kepubverto),
a pure-Rust EPUB to KEPUB converter for Kobo e-readers. Convert an `.epub`
**entirely in the browser** (or any JS runtime): no server, no native
dependencies. **The bytes never leave the page.**

It runs the same conversion as the command line, and the result is byte for
byte what the CLI writes.

## Install

```
npm install @veripublica/kepubverto-wasm
```

## Usage

```js
import init, { convert, version } from "@veripublica/kepubverto-wasm";

await init();
const r = convert(new Uint8Array(await file.arrayBuffer()));
// r.epub:      Uint8Array, the converted book → save as <name>.kepub.epub
// r.complete:  every content document was converted
// r.removed:   leftover files taken out of the book (__MACOSX/…, .DS_Store)
// r.hyphens_skipped: hyphens was given, and the book is EPUB 2, which
//            gets none (CSS2 has no hyphens property)
// r.twins:     selectors given a twin so the book's CSS keeps working
//            inside the wrapper divs (0 when that is turned off)
// r.documents: [{ path, outcome, spans, reason?, code?, severity? }]
//   outcome: "converted" | "already_converted" | "nothing_to_do" | "left_alone"
//   reason:  why a document was left as it was, for a person to read
//   code, severity: for a document left as it was, the code and severity
//            the CLI's --format json gives it ("RSC-016" / "fatal", …)

// The CLI's --hyphens: "auto" turns hyphenation on, "none" off (EPUB 3 only).
convert(bytes, "auto");

// The CLI's --css, one string per value: CSS added after kepubverto's own.
convert(bytes, undefined, ["p { text-indent: 1.5em }"]);

// The CLI's --wrapper-style-fixes off: the book's CSS as kepubify leaves it.
// Leave it out (or pass true) to keep the book's CSS working in the wrapper.
convert(bytes, undefined, undefined, false);
```

`convert` throws when the file cannot be read as an EPUB at all, on a
`hyphens` value other than `"auto"` or `"none"`, and on a refused `css` value
(it refers to a file, has `@font-face`, or would add a finding epubveri
reports); the message starts `extra CSS:` and says why.

## License

**AGPL-3.0-only**; see [`LICENSE`](./LICENSE) and the project's
[LICENSING.md](https://github.com/veripublica/kepubverto/blob/main/LICENSING.md).
