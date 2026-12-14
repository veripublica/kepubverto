# Licensing, in plain terms

`kepubverto` is licensed under **AGPL-3.0-only** ([`LICENSE`](./LICENSE)). Until
version 0.6.2 it was also offered under a commercial licence; that offer has
ended, and there is no other licence to ask for.

This page answers the questions people actually ask before adopting it. It is
short on purpose. **The full answers — including the GPL-compatibility
reasoning, clause by clause — live in one shared FAQ for the veripublica
tools:**

**→ [Licensing FAQ](https://github.com/veripublica/epubsana/blob/main/LICENSING-FAQ.md)**

There is deliberately only one canonical text, so the projects cannot drift
into saying different things. This page does not repeat its legal reasoning; it
states the few things that are specific to `kepubverto`, plus the commitment
behind all of it.

---

## Are the books I convert covered by your license?

**No. Unconditionally.**

The license governs this software, not the data it processes. Converting an
EPUB with `kepubverto` no more licenses that book than a compiler licenses the
program it compiles.

`kepubverto` does write to your book — that is its job — so it is fair to ask
what it adds. The conversion itself adds structural markup: `koboSpan`
wrappers around sentences and images, with identifiers derived mechanically
from their position (where one starts or ends inside a CDATA section, that
section is closed and opened again around the tag); the `book-columns` / `book-inner` wrapper divs; one small
`<style>` rule for them; and, unless you turn it off
(`--wrapper-style-fixes off`), a copy of each of your book's selectors that
names a child of `<body>`, written next to it so it reaches through the
wrapper divs, and one more `<style>` rule that lets the text inherit from
`<body>` past them. If you ask for it (`--hyphens`, EPUB 3 books only), one more `<style>`
rule that turns hyphenation on or off; with `--css`, one more `<style>`
holding the CSS you supply. Where the table of contents and the manifest
spell a file name differently, it writes both the same way, so that a Kobo
counts the book's pages once. It removes the files a Mac adds when it zips a
book (`__MACOSX/…`, `.DS_Store`), unless the book lists them. Optional fixes you switch on change your
own text or add CSS you supply. Nothing expressive of ours, and nothing we would have any
claim over even if the license reached the output, which it does not.

Sell the result, ship it to a retailer, load it on your own reader. You owe us
nothing and you need no permission.

## I convert books commercially. Do I need permission?

**No.** Running `kepubverto` — on your own books, on customers' books, inside
your company, as often as you like, for money — needs no permission. There is
no hobbyist/commercial distinction in how you may *use* it.

## When does the AGPL ask something of me?

In two cases, both about **distributing or serving this code** rather than
using it:

1. **You distribute a product that contains `kepubverto`** — an e-reader, an
   editor, a retailer's ingestion pipeline. Its source has to be available
   under the AGPL.
2. **You run a modified version as a network service.** Its users have to be
   able to get your modified source.

If you are not doing one of those two things, the AGPL asks nothing of you.

## Can a Sigil or calibre plugin use `kepubverto`? Can GPL-3.0 software?

Yes to both — but the reasoning is a licence-compatibility argument, and it
belongs in exactly one place.
**See the [Licensing FAQ](https://github.com/veripublica/epubsana/blob/main/LICENSING-FAQ.md)**,
which walks through GPLv3 §13 and AGPLv3 §13 and quotes both.

## What about kepubify?

[kepubify](https://github.com/pgaskin/kepubify) by Patrick Gaskin is the
reference EPUB → KEPUB converter, and `kepubverto` is measured against its
output. `kepubverto` is its own implementation and contains no kepubify code.
kepubify is MIT-licensed; if any of its code is ever used here, its copyright
and permission notice will ship with it.

## Contributing

Pull requests are welcome under AGPL-3.0-only, and contributors keep their
copyright; there is nothing to sign. [`CONTRIBUTING.md`](./CONTRIBUTING.md) says
what makes one easy to take.

---

## The commitment, and the disclaimer

I am not a lawyer, and nothing here is legal advice. Where this page and
[`LICENSE`](./LICENSE) could be read differently, **`LICENSE` governs.**

What is *not* hedged is the commitment itself, which I can make plainly as the
copyright holder: **I will not come after users, plugin authors, or editor
projects.** The AGPL is here because work of mine was once closed and
commercialised by someone else and I got nothing back. It is aimed at that, and
at nothing that a person converting their own books is doing.

Questions: baris@kayadelen.com
