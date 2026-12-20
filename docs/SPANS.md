# What the conversion does to a content document

**Status: draft.** This is the behavior kepubverto implements, written before
the code. The code is written from this document. Each rule marked
*(oracle)* is checked by tests that run the reference converter,
[kepubify](https://github.com/pgaskin/kepubify), on the same input and
compare. The aim is compatibility with what kepubify produces, not with how it
is built: kepubverto contains no kepubify code.

Every *(oracle)* rule was checked against kepubify 4.0.4 on synthetic
documents on 2026-10-09, and against kepubify 5.0.0, the oracle since
2026-11-22, on 2026-12-05: on every synthetic document, the spans kepubverto
adds are kepubify 5.0.0's, the rest left out where they would be invalid, and
the rules outside the spans (the divs, the style rule, the documents
converted) hold as written. Where 5.0.0 behaves differently from 4.0.4, the
text says so. The oracle is run with `--no-add-dummy-titlepage`,
because by default kepubify may add a title page and change the OPF, which
this version does not do.

## Why span ids have to match

Kobo readers record reading position, bookmarks and highlights against the
`id` of the `koboSpan` they fall in (to be confirmed on a device before the
first release). If a book is converted again by a tool
that numbers its spans differently, those records point at the wrong text or
at nothing. kepubify is the converter most Kobo users already have books
from, so kepubverto numbers spans exactly as kepubify does. A user who
switches tools keeps their annotations.

There is one limit. kepubify reads XHTML with an HTML parser, and an HTML
parser does not understand a self-closed non-void element such as `<pre/>`
or `<div/>`. It treats the element as left open, so everything after it moves
inside it. On a Project Gutenberg book this put the rest of the book inside a
`<pre>`. The output gained 273 validation errors and lost its spans, because
`pre` is skipped. 122 of the 544 books on the test shelf (2026-10-05) contain such an
element. kepubverto reads documents as XML, as the EPUB specification
requires. The promise is therefore: **ids match kepubify's wherever kepubify
reads the document correctly.** Where it does not, kepubverto follows the
document.

## What changes, and what does not

The conversion changes four things in an XHTML content document:

1. It wraps text runs and images in `<span class="koboSpan" id="kobo.P.S">`.
2. It wraps the contents of `<body>` in
   `<div id="book-columns"><div id="book-inner">…</div></div>`.
3. It appends one `<style>` element to `<head>`.
4. It keeps the book's own CSS working through those divs: a second `<style>`
   right after the first, and a twin after each of the book's selectors that
   names a child of `body`
   ([The book's CSS through the wrapper](#the-books-css-through-the-wrapper---wrapper-style-fixes)).
   `--wrapper-style-fixes off` leaves this out, as kepubify does.

With `--hyphens`, in EPUB 3, it appends one more `<style>` element after these
([Hyphenation](#hyphenation---hyphens)), and with `--css`, one more after
that ([Extra CSS](#extra-css---css)). Nothing else is optional. Outside the
content documents, it changes two things: the twins of item 4 in the book's
style sheet files, and the spelling of a file name where the table of contents
and the manifest disagree
([File names in the table of contents](#file-names-in-the-table-of-contents)).

Every byte of the original document that is not one of these insertions is
written out unchanged. kepubverto does not re-serialize documents: the XML
declaration, the DOCTYPE, entity references, namespace prefixes, attribute
order and quoting, comments, CDATA sections and whitespace all stay exactly as
they were. The one exception is a span tag that falls inside a CDATA section:
the section is closed before the tag and opened again after it
([Text](#text)). A document that is unchanged by the rules below is not rewritten
at all.

## Which documents are converted

A content document is every manifest item whose media type is
`application/xhtml+xml`, the navigation document included, or `text/html`.
`text/html` is not a content-document type in either EPUB version, so a book
with such an item is already invalid; kepubify converts these items like any
other *(oracle)*, and kepubverto does too, so that their ids match. One that
does not parse as XML is left untouched, like any other. All other entries
(the OPF, CSS, images, fonts, …) are copied byte for byte, headers
included: only where each one starts in the archive changes.

An EPUB 2 document whose DOCTYPE references the XHTML DTD may use that DTD's
named entities (`&nbsp;`, `&rsquo;`, …). An XML parser does not load the DTD,
so for parsing only, the entities used are declared in the document's
internal subset. The written document never contains these declarations. In
EPUB 3 such entities are an error, and the document is not well-formed.

A content document is **left untouched**, and the report says why, when:

- it is not UTF-8 (every insertion is ASCII, but the sentence rules read
  characters). When its first bytes or its declaration say which encoding
  it is in (UTF-16, UCS-4, EBCDIC, or a declared name), the reason names it,
  classified by epubveri's copy of epubcheck's encoding sniffer. A document
  that declares another encoding but whose bytes are valid UTF-8 (plain
  ASCII, for instance) is converted as before;
- it is not well-formed XML. A character XML 1.0 forbids, such as a form
  feed, makes a document not well-formed, even though an HTML parser, and so
  kepubify, reads past it;
- it fails the family's XML safety limits (nesting depth, entity expansion,
  attribute and element counts);
- it already contains an element whose `class` includes the token `koboSpan`
  (it was converted before; converting twice changes nothing). kepubify 5.0.0
  goes further: a book with a `koboSpan` in any document is copied unchanged,
  its other documents included ("already a KEPUB"). With `--reprocess-kepub`
  it adds no spans to such a document *(oracle)*, but it adds the divs if they
  are missing, and its `<style>` once. (kepubify 4.0.4 converted such a book
  again and appended its `<style>` a second time.) Leaving the document alone
  never differs from kepubify in an id;
- it already uses an id that the conversion would add (`book-columns` or
  `book-inner` when the divs are to be added, or any `kobo.N.N`), since
  converting would create a duplicate id;
- an entity the document declares itself expands to markup, so its parsed
  elements do not sit at byte offsets of their own.

An entity the document declares that expands to text is read as one ordinary
letter by the sentence rules.

## Span numbering

### Walk order

The rules walk the descendants of `<body>` in document order (depth first,
parent before children). The elements in the table are in the XHTML
namespace, except `svg` and `math`, which are skipped in any namespace.
Elements in other namespaces (`epub:switch`, …) count as "other elements":
kepubify walks into them too *(oracle)*.

Two counters are kept for the whole document: **P** (the paragraph) and
**S** (the segment within it). Both start at 0. There is also a **pending**
flag, initially off.

### Elements

| Element | Effect |
|---|---|
| `script`, `style`, `pre`, `audio`, `video`, `svg`, `math` | Skipped with everything inside it. No spans are added inside, and the counters do not move. *(oracle)* |
| `textarea`, `title`, `iframe`, `xmp`, `noembed`, `noframes` | Skipped the same way. An HTML parser reads their content as text that holds no elements, and kepubify 5 does not count it. Only `textarea` holds text in a valid book; text in the others is an error already. *(oracle)* |
| `p`, `ol`, `ul`, `table`, `h1` to `h6` | Sets **pending**, then its contents are walked. An empty `<p/>` sets **pending** like `<p></p>`. *(oracle)* |
| `img` | P increases by 1, S becomes 1, **pending** is cleared, and the `img` is wrapped in a span `kobo.P.1`. *(oracle)* |
| any other element (`div`, `li`, `span`, `a`, `blockquote`, …) | Its contents are walked. The counters are not affected. |

Leaving an element never changes the counters. Text that follows `</p>`
inside the same `div` continues the paragraph that was open, unless another
listed element comes first. This is deliberate: it is how kepubify numbers,
and the ids must match.

**Pending** means "the next span starts a new paragraph". It is applied
lazily, so an empty `<p>` or a `<p>` holding only an image uses no paragraph
number of its own.

### Where a span would be invalid

kepubify wraps text and images wherever it finds them, including places
where a `span` is not allowed: text in some `option`s, an `img` in a
`picture`, and, in EPUB 2, text directly in
a `blockquote` (XHTML 1.1 allows only block content there). The result is invalid: on the test shelf, two
books gained 3,994 `RSC-005` errors this way.

kepubverto **counts** such a segment or image exactly as the rules below say,
and then does **not** wrap it. The counters move as if the span had been
added, so every span that is added carries kepubify's id; the ids that are
left out are simply absent. *(oracle: the spans kepubverto adds are a subset
of kepubify's, with the same ids)*

A `span` is not allowed as a child of these XHTML elements:
`select`, `optgroup`, `datalist`, `picture`, `table`, `thead`, `tbody`,
`tfoot`, `tr`, `colgroup`, `ul`, `ol`, `dl`, `hgroup`. In EPUB 2 also
`option`, `blockquote`, `form`, `noscript` and `map`, and `body` itself,
unless the divs are added, since text in `body` then ends up in
`div#book-inner`. Elements in another namespace accept one, as kepubify
assumes.

**`option` in EPUB 3** takes a span unless it has a `label` attribute or is
inside a `datalist`. HTML's content model for `option`:

> If the element has a label attribute and a value attribute: Nothing.
> If the element has a label attribute but no value attribute: Text.
> If the element has no label attribute and is not a descendant of a datalist
> element: Zero or more div elements or phrasing content, but there must be no
> interactive content descendant, datalist element descendant, object element
> descendant, or descendant with the tabindex attribute specified.
> If the element has no label attribute and is a descendant of a datalist
> element: Text.

A `span` with `class` and `id` is phrasing content and none of the things the
third case excludes. In EPUB 2, XHTML 1.1's `option` holds text only.
kepubify 5.0.0 wraps the text of every `option` and counts it; kepubverto
counts it too, so the ids match in every case and the spans are added in the
third. *(oracle)*

**`rp`, and `time` without a `datetime` attribute,** take no span. HTML's
content model for both is text: `rp` § 4.5.12, and `time` § 4.5.14, "If the
element has a datetime attribute: Phrasing content. Otherwise: Text, but must
match requirements described in prose below." A `time` with `datetime` is
wrapped as any other text. The rule is the same in both versions. kepubify
5.0.0 wraps and counts the text of all three *(oracle, 2026-12-04)*, so here
too the id is left out and the others keep kepubify's numbers. Up to 0.6.1
kepubverto wrapped them as well, and a valid book with either became invalid
(RSC-005). epubveri reports the span in `rp` in 0.51.2 already, and the one in
`time` in 0.55.0 but not in 0.51.2.

Text in an `option`, `rp` or `time` that takes no span is valid; the rule keeps
it valid. Anywhere else in the list, only whitespace is valid, and
whitespace-only text there is not wrapped anyway (see below), so the rule
only reaches text or images that already make the document invalid. The book
stays as invalid as it was, and gets no worse.

**An image whose caption stands in for `alt`.** HTML lets an `img` leave out
`alt` when the image is all its `figure` holds besides a caption (HTML
§ 4.8.4.4.15). A span would be a second element in the figure, so the image
would lose the exception and become an error (RSC-005). Such an `img` is
counted and not wrapped, as above. It is one where all of these hold in the
input:

- the `img` has no `alt` attribute;
- its nearest `figure` ancestor has a `figcaption` child holding an element
  or non-whitespace text;
- outside its `figcaption` children, that `figure` holds no element but the
  `img` and no text but whitespace (space, tab, line feed, carriage return).

The rule is the same in both versions. EPUB 2 has no `figure` and requires
`alt`, so there it only reaches an image that is already an error. An `img`
with an `alt` is wrapped as before, in a `figure` or not. kepubify wraps the
image *(oracle, 2026-11-11: `kobo.1.1` in the smallest case)*, so here too
the id is left out and the others keep kepubify's numbers.

This was reported in
[#2](https://github.com/veripublica/kepubverto/issues/2): one book in a
reader's 549 gained 36 RSC-005 errors in 0.4.0. epubveri reports a missing
`alt` from 0.39.0 on. epubveri 0.37.1, which graded the shelf runs below,
and epubcheck 5.4.0 report neither the input nor the output, so those runs
could not see it.

**An image in a `nav`.** In the navigation document, a link or heading may
hold only an image, its label being the image's `alt` (EPUB 3.3,
`sec-nav-def-model`: the concatenated label includes `alt`). epubcheck 5.4.0 and epubveri
accept the image as a child of the `a` but not inside a span there: the `a`
then holds no text, and the span holds none either, so both report RSC-005
("Anchors within nav elements must contain text", and with an empty `alt` also
"Spans within nav elements must contain text"). An `img` with a `nav`
ancestor is therefore counted and not wrapped, in both versions (EPUB 2 has
no `nav`). kepubify 5.0.0 wraps it *(oracle, 2026-12-18: `kobo.3.1` in
epub-test-books' `label-img-alt`)*, so here too the id is left out and the
others keep kepubify's numbers. Up to 0.9.0 kepubverto wrapped it, and a
valid book became invalid; the RELEASING §4 run over epub-test-books v0.14.0
found it in `label-img-alt` and `label-img-no-alt`.

### Text

Each text node in the walk is split into **segments** (see
[Sentence segments](#sentence-segments)). For each segment, in order:

- If the segment is whitespace only and the text node's **direct** parent is
  not a `p`, it is written as it was, with no span. Whitespace here is every
  Unicode `White_Space` character, NO-BREAK SPACE and EM SPACE included, so a
  `<div>&#160;</div>` gets no span *(oracle)*. This is wider than the
  whitespace a sentence cut needs (below): kepubify uses two definitions, and
  so does kepubverto.
- Otherwise: if **pending** is set, P increases by 1, S becomes 0, and
  **pending** is cleared. Then S increases by 1, and the segment is wrapped in
  a span `kobo.P.S`. *(oracle)*

Whitespace-only text directly inside a `<p>` is wrapped, and so uses up a
paragraph number when **pending** is set. Whitespace-only text directly inside
any other element (`li`, `h1`, `td`, a `span` inside a `p`, …) is not.
Both match kepubify. *(oracle)*

A comment or a processing instruction ends a text node: the text on either
side of it is segmented and wrapped separately, and its own content is never
wrapped. *(oracle)*

A CDATA section is text. Its content joins the text on either side of it into
one text node, and that text is segmented as if the section's content were
written there as plain characters: `&` and `<` inside it are just letters.
An empty section adds nothing, so `<p><![CDATA[]]></p>` holds no text and gets
no span. *(oracle)* kepubify writes the content out escaped, without the
section. kepubverto keeps every section, and when a span begins or ends
inside one, it closes the section before the tag and opens a new one after
it. The text stays the same, character for character:
`<p>abc<![CDATA[x. y]]>def</p>` becomes
`<p><span …kobo.1.1>abc<![CDATA[x. ]]></span><span …kobo.1.2><![CDATA[y]]>def</span></p>`.
A span that starts at the beginning of a section's content opens before the
section. (kepubify 4.0.4 read a CDATA section as a comment, as an HTML parser
does. kepubify 5 reads it as text, and kepubverto follows 5.)

Text before the first listed element gets P = 0, so ids `kobo.0.1`,
`kobo.0.2`, ….

### Sentence segments

A text node is cut into segments. Joined back together, the segments
reproduce the text exactly. A cut happens at the start of the first
character that follows all of these, in order:

1. one or more of `.` `!` `?`;
2. optionally **one** closing character: `'` `"` `”` `’` `“` `…`;
3. one or more whitespace characters, where whitespace means only space, tab,
   line feed and carriage return (not NO-BREAK SPACE; a form feed would count
   too, but XML 1.0 does not allow one in a document);

and when that next character is not itself whitespace. The whitespace stays
at the end of the earlier segment. *(oracle)*

Consequences, each a test:

| Text | Segments |
|---|---|
| `One. Two.` | `One. ` · `Two.` |
| `3.14 is pi.` | one segment (no whitespace after the `.`) |
| `“Stop!” she said.` | `“Stop!” ` · `she said.` |
| `Wait..."' Then` | one segment (two closing characters) |
| `Really?! Yes.` | `Really?! ` · `Yes.` |
| `End.` + NO-BREAK SPACE + `Next` | one segment |
| `End.` + EM SPACE + `Next` | one segment |
| `Mr. Smith. A.B. c` | `Mr. ` · `Smith. ` · `A.B. ` · `c` |
| `A!!! B?? C.?! D` | `A!!! ` · `B?? ` · `C.?! ` · `D` |
| `A… B. C’ D.’ E.“ F.” G` | `A… B. ` · `C’ D.’ ` · `E.“ ` · `F.” ` · `G` |
| `End. ` (at the end of the text) | one segment; never an empty one |
| `x. ` + NO-BREAK SPACE | `x. ` · NO-BREAK SPACE (a whitespace-only segment, see [Text](#text)) |

Characters are classified **after** entity and character references are
decoded: `&#46;` is a full stop, `&nbsp;` is not whitespace. The cut itself
is made in the original bytes, so references are never split and never
rewritten. A span boundary never falls inside a reference.

## The wrapper divs

The children of `<body>` are wrapped, unchanged, in
`<div id="book-columns"><div id="book-inner">` … `</div></div>`. This is not
done when `<body>` already has a child `div#book-columns` that has a child
`div#book-inner`. *(oracle)*

## The style rule

Appended as the last child of `<head>`. The rule is kepubify's, 4.0.4's and
5.0.0's, byte for byte; the element around it follows the EPUB version,
because the two versions allow different attributes on `<style>`:

```html
<!-- EPUB 3 -->
<style class="kobostylehacks">div#book-inner { margin-top: 0; margin-bottom: 0;}</style>
<!-- EPUB 2 -->
<style type="text/css">div#book-inner { margin-top: 0; margin-bottom: 0;}</style>
```

- **EPUB 3** (HTML): `type` on `<style>` is obsolete, and epubcheck reports
  it as a usage finding (RSC-036), once per document. It is left out.
- **EPUB 2** (XHTML 1.1): `type` is required and `class` is not allowed on
  `<style>`; either one wrong is an error (RSC-005). So the element has
  `type` and no marker class.

kepubify writes `<style type="text/css" class="kobostylehacks">` in both
versions, which is an error in every EPUB 2 document and a usage finding in
every EPUB 3 one. 5.0.0 still does *(oracle, 2026-12-05)*, and also writes
`<meta charset="UTF-8" />` into every document, a second error in EPUB 2,
where XHTML 1.1's `meta` has no `charset`. kepubverto 0.1.0 wrote the same
element; 0.1.1 fixed it.

The rule is not appended when `<head>` already has an element whose `class`
includes `kobostylehacks` (kepubify's, or ours in EPUB 3), or a `<style>`
whose text is exactly the rule (ours in EPUB 2, which has no marker). A
document converted earlier but that has no `koboSpan` (no text at all) would
otherwise get the rule twice, which is what kepubify itself does.

## Hyphenation (`--hyphens`)

Off unless asked for. Without `--hyphens`, kepubverto adds nothing about
hyphenation, and the book's own CSS decides. With it, in an EPUB 3 book, a
second `<style>` element is appended to `<head>`, right after the style rule,
with no class.

**Not in EPUB 2** (since 0.8.0). EPUB 2 style sheets are CSS2 (OPS 2.0.1
§ 1.3.7), and CSS2 has neither `hyphens` nor `-webkit-hyphens`, the one a
Kobo reads (below). epubveri 0.58.0 grades both as an error in an EPUB 2 book
(CSS-008), so no spelling both keeps the book valid and works on the device.
The book is converted without the rule and the conversion says so: a warning
on stderr, a `KEPUB-007` finding at `warning` in `--format json` (the exit code
does not change), `Conversion::hyphens_skipped` in the crate. Until 0.7.1 the
rule was written into EPUB 2 books as `<style type="text/css">`. This holds
until the W3C's answer on CSS in EPUB 2 says otherwise.

`--hyphens auto` writes:

```css
* { -webkit-hyphens: auto; hyphens: auto; } h1, h2, h3, h4, h5, h6, td { -webkit-hyphens: none !important; hyphens: none !important; }
```

`--hyphens none` writes:

```css
* { -webkit-hyphens: none !important; hyphens: none !important; }
```

Why each part is there:

- **`-webkit-hyphens` and `hyphens`.** A Kobo Forma (software 4.38.23828,
  the kepub renderer at its default) hyphenates on `-webkit-hyphens` and
  ignores the standard property. The standard one is written too, for
  readers and firmware that read it. Neither adds a finding in EPUB 3.
- **`auto` has no `!important`.** It sets hyphenation on where the book says
  nothing. A rule the book sets on an element (`p { hyphens: manual }`) wins
  over `*`, so a publisher's explicit choice is kept.
- **`none` has `!important`.** Switching hyphenation off is the reader's
  explicit request, so it overrides the book's own CSS. Checked on the device:
  a book whose stylesheet hyphenates stops hyphenating.
- **Headings and table cells are not hyphenated** under `auto`: a broken word
  in a heading or a narrow cell reads worse than a short line.
- **Words are broken by the reader**, with its dictionary for the book's
  language. kepubverto adds no rule of its own about where. On the device, a
  Turkish book (language in the OPF only, no `lang` on `<html>`) was broken by
  Turkish rules; the one wrong break seen, *İsviçr-e'nin*, is the dictionary's
  handling of a suffix after an apostrophe, and no CSS here changes it.

The element is not appended when `<head>` already has a `<style>` whose text
is exactly one of the two rules above, so converting again never adds a
second one. A document that is already converted (it has a `koboSpan`) is
left as it is, as everywhere else in this document: to change the
hyphenation of a book, convert the original EPUB.

kepubify's `--hyphenate` and `--no-hyphenate` do the same job differently
*(oracle, 2026-10-15; unchanged in 5.0.0, 2026-12-05)*: the element is
`<style type="text/css" class="kepubify-hyphenate">` (or
`kepubify-nohyphenate`) in both versions, an error in every EPUB 2 document
for the reason given in
[The style rule](#the-style-rule); it adds `-moz-hyphens`, which no Kobo
reads, and `-webkit-hyphenate-limit-before`, `-after` and `-lines`, which
made no visible difference on the device and did not prevent the wrong break
above.

Checked (2026-10-15) on Pride and Prejudice (Project Gutenberg, EPUB 3,
English) and a Turkish EPUB 2 book: findings added 0 at every severity, usage
included, in epubveri 0.25.0 and 0.28.0 and epubcheck 5.4.0. On the Kobo
Forma: `auto` hyphenates (the device does not by default); a book that
hyphenates by itself still does, and stops under `none`. Checked twice:
with hand-built variants first, then with kepubverto's own output. Shelf run the same
day, 562 books (the 544 plus 18 added since), epubveri 0.28.0: findings added
0 at every severity with no option, `--hyphens auto` and `--hyphens none`
alike, and the spans the same in all three.

## Extra CSS (`--css`)

Off unless asked for. `--css <CSS>` adds the user's CSS to every converted
content document; it can be given more than once. All the values go into one
`<style>` element, appended to `<head>` after the style rule and the
hyphenation rule, so the user's CSS comes last in the cascade. The element
takes the form the EPUB version allows, as for hyphenation: `<style>` in
EPUB 3, `<style type="text/css">` in EPUB 2.

The text written is not the argument's bytes. Each value is parsed by
[styloria](https://crates.io/crates/styloria) and written back with
`serialize_stylesheet_for_xml`: the same CSS in styloria's compact form
(`p { text-indent: 1em }` becomes `p {text-indent:1em;}`), with comments
dropped, and `<` and `&` inside strings,
identifiers and urls written as CSS escapes (`\3c `, `\26 `). The result
holds no `<`, no `&` and no `]]>`, so it is the same text to an XML parser and
to an HTML one, and no escaping of the XML kind is needed (a reader that parsed
the document as HTML would see `&lt;` as four characters). The values are
joined with a line feed, in the order they were given.

A value is refused, and nothing is converted (exit 2), when:

- **It cannot be written that way.** A `<` or `&` that is CSS syntax rather
  than text (a media-query range `(width < 600px)`, the nesting selector
  `&`), a `<!--` inside a rule, or `]]>` spelled by tokens. The message gives
  the line and column in the value.
- **It names a url** (`url()`, `src()`, `@import`, `image-set()`). The same
  text goes into documents in different folders, where a relative url
  resolves to different files, and kepubverto adds no resources to the book.
- **It has `@font-face`.** A font has to come from the book or the device; a
  url is refused above, and a font the device has is used by its name in
  `font-family`, with no `@font-face`. epubveri also notes every non-empty
  `@font-face` (CSS-028, usage), which would add a finding.
- **It would add a finding.** The value is checked with
  `epubveri::check_style_text`, by the rules epubveri applies to a `<style>`
  in the book's EPUB version, advisory checks included: a syntax error
  (CSS-008), `position: fixed` (CSS-006), a property EPUB 3 flags (CSS-001), a
  property nobody defines or a value that cannot fit its grammar (ADV-*).
  Every finding is shown, located at `--css` with its line and column. The
  serialized text is checked the same way before it is written. So the
  accepted CSS is epubveri's: in EPUB 3 a nested style rule (CSS Nesting) is
  accepted, as epubveri 0.41 grades it, even though an older reading system
  drops it; in EPUB 2 it is CSS-008 and refused. Since epubveri 0.46
  (styloria 0.21), a pseudo-class that may not follow a pseudo-element
  (`p::before:first-child`) and the values the CSS specification dropped
  (`columns: stretch`, `font-family: ui-serif foo`) are refused, and
  `::part(a)::part(b)` is accepted. Since epubveri 0.48, CSS-001 is drawn only
  by a `direction` or `unicode-bidi` declaration the parsed style sheet keeps,
  so `@supports foo { p { direction: rtl } }` is accepted in EPUB 3. Since
  epubveri 0.58, EPUB 2 takes CSS2 only (CSS-008): `p::before` is refused
  where `p:before` is accepted, and so are a media query
  (`@media (max-width: 600px)`, where CSS2 takes `@media print`) and a
  property or value CSS2 does not define.
- **It is empty**, or holds only whitespace and comments.

This checks the argument, not the book: kepubverto still does not validate
books. The check needs the EPUB version (EPUB 3 flags `direction`, EPUB 2
does not), so it runs once the package document is read, before any document
is converted.

The element is not appended when `<head>` already has a `<style>` whose text
is exactly the one this run would write, as with the other two, so a document
converted twice gets it once. A document that is already converted (it has a
`koboSpan`) is left as it is: to change a book's extra CSS, convert the
original EPUB.

kepubify's `--css` *(oracle, 2026-10-22 and 2026-12-05)* writes each value
raw, in its own `<style type="text/css" class="kepubify-extracss">`, in both
versions: an error in every EPUB 2 document ([The style rule](#the-style-rule))
and a usage finding in every EPUB 3 one. kepubify 4.0.4 left a document that
was no longer well-formed when the CSS held `&` (even in a comment); 5.0.0
puts the value between `/*<![CDATA[*/` and `/*]]>*/`, which mends that. In
both, a value holding `</style>` ends the element there and the rest becomes
markup. kepubverto refuses such a value.

## The book's CSS through the wrapper (`--wrapper-style-fixes`)

**Status: since 0.9.0, on by default** (Baris,
2026-12-14: first an option off by default, then, after the device test, on
by default, with `--wrapper-style-fixes off` for kepubify's CSS; epublift and
the web page show it as a switch). Name claimed under R14 the same day;
conventions proposed `--wrapper-style-fixes` over the first claim,
`--preserve-styles`, which read as if styles were removed without it; the
values `on|off` were proposed to conventions when the default turned on.
Prompted by a note from epublift. A user's book lost the styles of its title
page, imprint and chapter headings, and calibre's output of the same book
kept them.

### The problem

[The wrapper divs](#the-wrapper-divs) change the document tree. The book's
style sheets were written for the tree without them, so two kinds of rule stop
doing what the book meant:

1. **A rule naming a child of `body` stops matching.** In `body.titleleaf > p`
   or `body > h1:first-child`, the `p` and the `h1` are now children of
   `div#book-inner`, not of `body`.
2. **A `div` rule starts matching the wrapper.** `div { font-weight: bold }`
   now also matches `div#book-columns` and `div#book-inner`. Text that was
   never inside a `div` inherits the bold from them.

kepubify 5.0.0 *(oracle, 2026-12-14)* and calibre's KEPUB code both add the
same wrapper and leave the book's CSS as it is. Both kinds of rule therefore
break the same way in their output. calibre's full conversion appears correct
only because it rewrites every style sheet into its own classes first.

Measured on the shelf (2026-12-14): every selector was run on every content
document, once without the wrapper and once with it. That is 730 EPUBs (31 of
them are epublift backup copies), 32,398 documents and 1.48 million
selectors; 1,177 selectors could not be evaluated.

- **Kind 1:** 3 books.
  - `body > p { text-align: justify }` on 750 paragraphs of a Project
    Gutenberg play.
  - `body > :last-child { margin-bottom: 0 }` in 28 documents of one book,
    which is on the shelf twice.
  - The user's book (not on the shelf) had 13 such selectors, including
    `body.bd-book > h1.bd-heading:first-child` on all 67 chapter headings.
- **No selector newly matches an element of the book.**
- **Kind 2:** 161 books have a `div` rule that matches the wrapper. Most of
  these rules are resets (`margin: 0; padding: 0`) and change nothing. In 4
  books an inherited property reaches text that no rule of its own sets:
  - in one book, 5,835 of 5,969 paragraphs become bold;
  - in another, 239 paragraphs lose their indent and 38 are centred;
  - in the other two, 46 and 6 paragraphs change.

### What is added

`--wrapper-style-fixes on` is the default. With `off`, nothing in this section
happens, and the output is byte for byte kepubverto 0.8.0's.

**1. A twin for each selector that names a child of `body`.**

- **Which selectors.** A selector whose compound with the type selector
  `body` is followed by a child combinator `>`.
- **The twin.** The same selector with ` > div > div` inserted after that
  compound:

  ```css
  body.titleleaf > p,
  body.titleleaf > div > div > p { … }
  ```

- **Where it goes.** Right after the original, in the same selector list. The
  rule keeps its place in the cascade and its `@media` context, in the
  `<style>` element or style sheet file that holds it.
  - **Style sheet files:** the manifest's `text/css` items, read as UTF-8. A
    file that is not UTF-8, or opens with an `@charset` naming another
    encoding, is left as it is.
  - **`<style>` elements:** those in `<head>` of each document the run
    converts, where the element's bytes are its text. One holding a reference
    (`&gt;`) or a CDATA section is left as it is, since an offset in the CSS
    would not be an offset in the document.
- **Rules skipped.** A selector list that does not parse, which every reader
  drops anyway; a rule nested in another style rule; and a twin whose own
  text would draw an epubveri finding under the book's version. The check is
  the one `--css` makes on its values, run on what kepubverto writes, not on
  the book. In EPUB 2, `body > p::before` gets no twin, because `::` is not
  CSS2; `body > p:before` does.
- **The rest is untouched.** Every other byte of the style sheet stays as it
  was: no re-serialization, as with content documents.
- **Positional pseudo-classes still work.** The children keep their order
  inside `div#book-inner`, so `:first-child` and `:last-child` match the same
  elements as before.
- **Type selectors, not ids.** `body > div#book-columns > div#book-inner > p`
  would add two ids of specificity and could beat a class rule that beat the
  original. `div > div` adds two type selectors. The twin can then win only
  against a rule with the same ids and classes and at most two more types.
  `:where()` would add nothing, but CSS2 does not have it, and older Kobo
  renderers may not either.
- **Not covered.** A compound with no `body` type selector that matches
  `body` only through its class or id (`.titleleaf > p`). Whether such a
  compound matches `body` depends on the document, not on the style sheet.
  None was seen on the shelf.

**2. One rule that stops the book's `div` rules from restyling the text through
the wrapper.**

- **The rule:**

  ```css
  div#book-columns, div#book-inner { color: inherit; font-family: inherit; font-size: inherit; font-style: inherit; font-variant: inherit; font-weight: inherit; letter-spacing: inherit; line-height: inherit; text-align: inherit; text-indent: inherit; text-transform: inherit; white-space: inherit; word-spacing: inherit }
  ```

- **Where it goes.** In a `<style>` element of its own, appended after
  [the style rule](#the-style-rule) and before the hyphenation and extra-CSS
  elements, so that `--css` can still override it. The element takes the form
  the EPUB version allows, as for the others.
- **Why this works.** The rule's id outranks a plain `div` rule. The text
  therefore inherits from `body`, as it did before the wrapper.
- **Which properties.** Only inherited properties are listed.
  - `direction` is left out: EPUB 3 flags it (CSS-001).
  - Margins, padding and borders are not inherited, so they do not reach the
    text. They are left alone: the reader may lay out its pages through the
    wrapper, and a `div` margin on it is what kepubify's own rule already
    half-resets.
- **Exceptions.** A `div` rule with `!important` still wins. So does any rule
  that names the wrapper on purpose, such as a user's `--css`.

**Converting twice adds nothing.**

- A twin is not added where the selector list already holds it.
- A selector that is itself another selector's twin in the same list gets no
  twin of its own.
- The `<style>` element is not added where `<head>` already has one with
  exactly its text.

**Reporting.** `Conversion::twins` lists each style sheet or document that got
twins, with how many. The summary line ends with `, N selector twins added`,
and `--format json`'s `summary.twins` gives the total (0 without the option).

### What is checked

- **Valid in both EPUB versions.** The test fixtures carry a style sheet and
  `<style>` elements with rules of both kinds. With the option, epubveri finds
  nothing in either version, at any severity, usage included
  (`tests/validity.rs`).
- **The shelf** (2026-12-14, 730 books, epubveri 0.58.0, built from this
  section; the 0.9.0 run repeated it with no option and with `--hyphens auto`
  plus two `--css` values, and found `--wrapper-style-fixes off` byte for byte
  0.8.0's output in all 730):
  - findings added with the option: 0, at every severity;
  - spans: the same as without the option in every book;
  - every CSS rule of every book run on the original and on the output: no
    rule matches an element it did not match before. The only elements lost
    are lost without the option too. They are not the wrapper's doing but the
    spans': an `img` inside a `koboSpan` no longer matches `figure > img`,
    `p + p` or `:last-child` (4 books, as in kepubify's output);
  - the user's book: 102 elements lost without the option, none with it.
- **On a device** (Baris, 2026-12-14, Kobo): four books, each as kepubverto
  0.8.0 writes it and with a prototype of this section applied to that output:
  the user's book, a Project Gutenberg play, the book that turned all bold and
  the one that lost its indents. Checked against what was expected: without
  the fixes, the styles lost as measured; with them, the book's own styles,
  and the reader's font, size, spacing, margin and justification settings
  still taking effect. "As expected" for both.

## File names in the table of contents

**Status: built in 0.5.2** (decided by Baris, 2026-11-14). The first change
outside the content documents.

Kobo's KEPUB renderer matches the table of contents to the manifest by the
file name as it is written, not by the file it names. When the NCX or the
EPUB 3 navigation document spells a file one way and the manifest another
(`Ugultulu%20tepeler.html` against `Ugultulu tepeler.html`, or
`Agatha%27nin.html` against `Agatha'nin.html`), both point to the same entry
in the container, but the renderer counts the book twice: page numbers start
halfway, the total is doubled, and the table of contents jumps to the second
copy. The same book read as an EPUB is not affected. kepubify#107 describes
it on firmware 4.44.23552; kepubify 5.0.0 works around it.

Seen on a Kobo (firmware 4.38.23852, 2026-11-14), with *Agatha'nın Anahtarı*,
whose NCX writes `%27` for each of its 10 references and whose manifest writes
`'`: converted by kepubverto 0.5.1, it opens on page 89 of 178. The same
output with the NCX respelled to the manifest's `'`, kepubify 5.0.0's output,
and the original EPUB all show the normal page count.

**What is compared.** Each manifest `item`'s `href`, resolved against the
package document, and each reference in the table of contents, resolved
against its own file, with any fragment dropped: every `content/@src` of the
NCX and every `a/@href` inside a `nav` of the navigation document. A reference
*differs in spelling* when it and a manifest `href` are different strings that
are the same after percent-decoding both.

**What changes.** Only the references that differ in spelling, and only the
attribute value:

- When the manifest's spelling is a valid URL, each reference that differs is
  rewritten to it. *Agatha'nın Anahtarı*'s `%27` becomes `'`, which a URL
  allows as it is.
- When the manifest's spelling holds a character a URL must encode (a raw
  space, for example), the manifest `href` is rewritten with that character
  percent-encoded, and nothing else in it. Every reference in the table of
  contents to that item is then rewritten to the same text, including one that
  matched the old raw spelling. The shelf's 7 such books write `%20` in the
  NCX, so there it is the manifest that changes. A manifest `href` with a raw
  space that no reference spells differently is left as it is.

The new value is written in the attribute's own quotes, with `&` and a quote
that matches them written as character references. Every other byte of the
package document, the NCX and the navigation document stays as it was, as in
a content document. The spine refers to items by `id`, so it is not touched.
The links between content documents are not compared: the renderer does not
match them to the manifest.

**What does not change.**

- A reference that matches the manifest exactly, even when both write a raw
  space (14 shelf books do): the renderer sees one name, and kepubverto does
  not repair books.
- A reference that differs only in letter case. In a ZIP container,
  `Chapter1.html` and `chapter1.html` are different entries, so that is a
  broken reference, which is epubsana's to repair. No shelf book has one.
- A reference to no manifest item.
- A package document, NCX or navigation document that is not well-formed: it
  is left as it is, like a content document.

This is not validation: nothing is checked against the EPUB specification at
run time. The rewritten value is always a valid spelling of the same file, so
it adds no finding; where the manifest wrote a raw space, its RSC-020 error
goes away. There is no option: the change has no effect on a book whose names
already agree, and a book that epubsana has repaired arrives with them in
agreement.

**On the shelf** (2026-11-14, `tools/refspell.py`): 9 of the 562 books, all
EPUB 2, spell some references differently. 7 write a raw space in the
manifest and `%20` in the NCX, which epubveri reports as RSC-020 and epubsana
0.41.0 repairs. 2 write `'` or `(` in the manifest and `%27` or `%28` in the
NCX, both valid, so no other tool changes them. No book differs in letter
case, and no EPUB 3 book differs at all.

Converted by 0.5.2 (2026-11-14), with no option and with `--hyphens auto`
plus two `--css` values: no book's names differ any more, 553 books are byte
for byte 0.5.1's output and the other 9 are those above, and graded by
epubveri 0.43.0 the conversion adds no findings at any severity. The output
for *Agatha'nın Anahtarı* is, entry for entry, the file that showed the normal
page count on the device, and converting 0.5.1's KEPUB of it again gives the
same file.

## How "never make a book worse" is kept

kepubverto converts. It does not validate. Checking a book belongs to
[epubveri](https://github.com/veripublica/epubveri), and repairing it to
[epubsana](https://github.com/veripublica/epubsana). The integrations (the
Sigil and calibre plugins, the web page) run those checks before calling
kepubverto. A CLI user who wants them runs `epubveri -i book.epub` first.

The promise that a valid book stays valid therefore rests on how the
conversion is built and tested, not on a check at run time:

- **By construction.** Documents are read as XML, and only the three
  insertions above are made (four with `--hyphens`, one more with `--css`). Every other byte is kept. The rules skip every
  place where a `span` would be invalid, and any document where an added id
  would collide. A document that cannot be read is left as it was.
- **On every commit.** CI converts a fixture set (public-domain books and
  synthetic edge cases) and grades input and output with epubveri. Any
  finding the output has and the input did not, at any severity, fails the
  build.
- **Before every release.** The whole test shelf (562 real books) is
  converted, and the findings the conversion added must be zero, at every
  severity, usage included: a reader sees the total.

A defect found that way is fixed in the rules, for every book, never patched
around in one. The rule in
[Where a span would be invalid](#where-a-span-would-be-invalid) came from
the first such run.

The 0.2.0 run (2026-10-15), all 562 shelf books, kepubify 4.0.4
as the oracle, three times: with no option, `--hyphens auto` and
`--hyphens none`:

- **Findings added by the conversion: 0** in all three (epubveri 0.28.0,
  every severity, usage included, before and after). The 0.1.1 run (544
  books, epubveri 0.25.0) also added 0. The 0.1.0 run counted errors and
  fatals only, with epubveri 0.24.0, which did not see the EPUB 2 `<style>`
  error described in [The style rule](#the-style-rule).
- **Spans identical to kepubify's in 543 books**, and the same in all three
  runs. The 18 books added to the shelf since 0.1.1 have no difference. In
  the other 19, every
  difference is one of: markup an HTML parser rebuilds, a block element inside
  a `p` or a self-closed non-void element, where kepubify misreads the
  document (13 books); spans left out where they would be invalid, the rest
  carrying kepubify's ids (4 books); and two documents whose ids match while
  the text differs, because an HTML parser maps `&#128;` to `&#159;` onto
  Windows-1252 characters.

The zip 9 move (2026-10-17, for 0.2.1), all 562 books with no option:
findings added 0 (epubveri 0.29.1, every severity, usage included), spans
identical to kepubify's in the same 543. Against 0.2.0's output, every
entry's contents, order, method and CRC are the same in every book; what
differs is the metadata of entries copied unchanged, which now keeps the
"made by" system and file attributes of the input (zip 8 rewrote them as
Unix ones).

The epubveri 0.30.0 move (2026-10-18, for 0.2.2), all 562 books with
`--format json`: the converted book, the report, stderr and the exit code
are byte for byte 0.2.1's, so the findings and spans above stand.

The epubveri 0.31.0 move (2026-10-21, for 0.2.3), all 562 books with no
option, `--hyphens auto` and `none`, in both `--format`s: the converted
book, the report, stderr and the exit code are byte for byte 0.2.2's. The
shelf A/B graded by epubveri 0.31.0 (no option): findings added 0 at every
severity, spans identical to kepubify's in the same 543.

The `--css` run (2026-10-23, for 0.3.0), all 562 books, epubveri 0.33.0
(styloria 0.16.1), every severity, usage included: findings added 0 with no
option and 0 with `--hyphens auto` plus two `--css` values (one with `<` and
`&` in a string, one with `!important`); spans identical to kepubify's in the
same 543 in both. With no option, the converted book, stderr and the exit
code are byte for byte 0.2.3's in every book.

The container-writer move (2026-10-28, for 0.3.1: our own writer, zip
9.1.3), all 562 books with no option: findings added 0 (epubveri 0.33.0,
every severity, usage included), spans identical to kepubify's in the same
543. Against 0.3.0, every book has the same entries in the same order with
the same contents, and the archive comment of its input; every entry the
conversion left unchanged is byte for byte the input's, headers included.
What differs from 0.3.0 is header metadata: the extra fields 0.3.0 dropped,
and a converted document's header fields, now the original's.

The epubveri 0.35.0 move (2026-10-28, with styloria 0.17.0, for 0.3.1), all
562 books: the converted book, stderr and the exit code are byte for byte
those of the container-writer build, with no option and with `--hyphens
auto` plus two `--css` values. The shelf A/B graded by epubveri 0.35.0 (no
option): findings added 0 at every severity, spans identical to kepubify's
in the same 543.

The dependency move (2026-11-04: epubveri 0.37.1, styloria 0.19.0, zip 9.3.0,
roxmltree 0.21.2), all 562 books: the converted book, stderr and the exit code
are byte for byte those of the build before it, with no option and with
`--hyphens auto` plus two `--css` values, so zip 9.3.0's stricter reader refuses
no shelf book. The shelf A/B graded by epubveri 0.37.1, with no option and with
those options: findings added 0 at every severity, spans identical to kepubify's
in the same 543.

The 0.5.0 run (2026-11-11: the [figure caption](#where-a-span-would-be-invalid)
rule, epubveri 0.40.1, zip 9.5.1), all 562 books, graded by epubveri 0.40.1,
with no option and with `--hyphens auto` plus `--css 'p::after { content:
"<&" }'` and `--css 'p { text-indent: 1.5em !important }'`: findings added 0 at
every severity in both, and the same exit codes (561 books 0, one 1 for a file
its manifest names and its container lacks). Spans identical to kepubify's in
542: the one more that differs is an EPUB 2 book with an `img` and its caption
alone in a `figure`, whose image now has no span. EPUB 2 has no `figure` and
requires `alt`, so the image was an error before the conversion and still is.
No EPUB 3 book on the shelf has the case of #2.

The dependency move (2026-11-14: epubveri 0.43.0, styloria 0.20.0), all 562
books: the converted book, stderr and the exit code are byte for byte those of
0.5.0, with no option and with the same options. The shelf A/B graded by
epubveri 0.43.0, with no option and with those options: findings added 0 at
every severity, the same exit codes, spans identical to kepubify's in the same
542.

The dependency move of R19's second round (2026-11-18: epubveri 0.47.0,
styloria 0.21.0, zip 9.7.0), all 562 books: the converted book, stderr and the
exit code are byte for byte those of 0.5.2, with no option and with the same
options. The shelf A/B graded by epubveri 0.47.0, with no option and with
those options: findings added 0 at every severity, the same exit codes, spans
identical to kepubify's in the same 542.

The dependency move of R19's third round (2026-11-23: zip 9.8.1, then epubveri
0.50.0 and styloria 0.23.1), all 562 books: the converted book, stderr and the
exit code are byte for byte those of the commit before each move, with no
option and with the same options. The shelf A/B graded by epubveri 0.50.0,
with kepubify 5.0.0 as the oracle, with no option and with those options:
findings added 0 at every severity, the same exit codes, spans identical to
kepubify 5.0.0's in 546 books (the other 16 as in
[Measurements](../AGENTS.md#measurements)).

The 0.6.0 run (2026-11-23: CDATA as text, `option` in EPUB 3, `textarea`
uncounted, each as kepubify 5.0.0 does), all 562 books: the converted book,
stderr and the exit code are byte for byte those of the dependency move above,
with no option. No shelf book has CDATA in body text, an `option` or a
`textarea`, so the shelf A/B above stands for 0.6.0.

The dependency move of the update round of 2026-11-29 (epubveri 0.51.2,
styloria 0.23.2, zip 9.9.0, zlib-rs 0.6.9, crc32fast 1.5.6, constant_time_eq
0.6.2), all 562 books: the converted book, stderr and the exit code are byte
for byte those of 0.6.0, with no option and with the same options. The shelf
A/B graded by epubveri 0.51.2, with no option and with
those options: findings added 0 at every severity, the same exit codes, spans
identical to kepubify 5.0.0's in the same 546 books.

The 0.8.0 run (2026-12-10: epubveri 0.58.0, styloria 0.25.0, `--hyphens` not
applied in EPUB 2), the shelf now 686 books, graded by epubveri 0.58.0, which
holds EPUB 2 style sheets to CSS2: with no option, and with `--hyphens auto`
plus `--css 'p:after { content: "<&" }'` and
`--css 'p { text-indent: 1.5em !important }'` (CSS2's `:after`, since EPUB 2
refuses `::after` now): findings added 0 at every severity, exit 0 in 684 books
and 1 in 2 (a manifest item missing from the container, in the input), spans
identical to kepubify 5.0.0's in 667. With the options, `--hyphens` was not
applied, with its warning, in the 591 EPUB 2 books.

The 0.9.0 run (2026-12-14: the wrapper style fixes on by default), the shelf
now 730 books, graded by epubveri 0.58.0: with no option, and with the 0.8.0
run's options, findings added 0 at every severity, exit 0 in 728 books and 1
in 2 (as before), spans identical to kepubify 5.0.0's in 708. With
`--wrapper-style-fixes off`, the converted book, stderr and exit code are byte
for byte 0.8.0's in all 730 (`wholecmp.py`).

The 0.9.1 run (2026-12-18: the update round of 2026-12-17, epubveri 0.59.0,
indexmap 2.15.0, roxmltree 0.21.3, zlib-rs 0.6.10; an image in a `nav` counted
and not wrapped), the shelf now 612 books, graded by epubveri 0.59.0: with no
option, and with the 0.8.0 run's options, findings added 0 at every severity,
exit 0 in 611 books and 1 in 1 (a manifest item missing from the container, in
the input), spans identical to kepubify 5.0.0's in 596. The converted book,
stderr and exit code are byte for byte 0.9.0's in all 612, in both modes
(`wholecmp.py`): no shelf book has an image in a `nav`, or a markup shape
roxmltree 0.21.3 now refuses. The image rule was found by the RELEASING §4 run
over epub-test-books v0.14.0 (954 books): 2 books flagged before it, 0 after,
14 not converted (a container or package document that cannot be read, as
the library builds them on purpose). Since 2026-12-20 the run also compares
every attribute value and flags a character new to the book: over v0.14.0 and
v0.16.0 (1,067 books), 0 flagged; 4 go from invalid to valid, the same 4 in
both (text directly in an EPUB 2 `body`, which the wrapper divs enclose, and
three containers with junk or a broken data descriptor, which the rewritten
zip drops).

The 0.9.2 run (2026-12-20: the update round of 2026-12-20, epubveri 0.61.0,
styloria 0.26.0, zip 9.10.0, windows-sys 0.101.0), on the family's shelf as it stands since
2026-12-19 (452 books, manifest `ebook-shelf-2026-12-19`; the earlier runs
were on a larger, partly different shelf), graded by epubveri 0.61.0: with no
option, and with the 0.8.0 run's options, findings added 0 at every severity,
exit 0 in 451 books and 1 in 1 (a manifest item missing from the container, in
the input), spans identical to kepubify 5.0.0's in 439. The converted book,
stderr and exit code are byte for byte 0.9.1's in all 452, in both modes
(`wholecmp.py`).

EPUBCheck 5.4.0 counts more errors after the conversion in 9 EPUB 2 books of
the shelf (2026-11-14), all of them invalid already: a `u` or `font` element,
which XHTML 1.1 does not have, or an `img` without `alt`. With a span inside
or around such an element, EPUBCheck reports the same element twice, once at
the element and again where the span ends. The fault and its place are those
of the input, and epubveri reports it once, as before the conversion.

## Leftover files from other tools

**Status: built in 0.7.0** (Baris, 2026-12-05). A default, with no
option, as in kepubify.

When a Mac makes a ZIP archive, it adds files that are not part of the book.
Two kinds are removed from the container:

- every entry in a top-level `__MACOSX` folder, the folder's own entry
  included: resource forks and Finder information, such as
  `__MACOSX/OEBPS/._c1.xhtml`;
- every entry whose file name is `.DS_Store`, in any folder: Finder's view
  settings.

Names are compared exactly, letter case included, as the Mac writes them. No
reading system opens these files. epubveri reports each file in `__MACOSX` as
one the manifest does not list (OPF-003, usage), and passes over `.DS_Store`
(0.55.0). Removing them takes those findings away and adds none. None of the
575 books on the test shelf has either (2026-12-05).

An entry is kept, whatever its name, when the package document's manifest
lists it, or when `META-INF/container.xml` names it as the package document.
Removing it would leave a reference to a missing file (RSC-001), an error.
Other files are left alone: a `._` file outside `__MACOSX`, `Thumbs.db`,
`desktop.ini`.

Every other entry keeps its bytes and its place, and the entries keep their
order. The run reports how many entries it removed.

kepubify 5.0.0 removes the same files without an option *(oracle,
2026-12-05)*, and `Thumbs.db` too. It also removes a `.DS_Store` that the
manifest lists, so the book becomes invalid (RSC-001).

## What kepubverto does not do (in this version)

kepubify also changes things this version leaves alone:

- character-set declarations in content documents;
- the OPF (cover metadata); its one OPF change is a file name's spelling
  ([File names in the table of contents](#file-names-in-the-table-of-contents));
- leftover files other than `__MACOSX` and `.DS_Store`, such as `Thumbs.db`
  ([Leftover files from other tools](#leftover-files-from-other-tools));
- optional features: smart punctuation, find and replace, fullscreen CSS,
  extra CSS, a generated title page. (Hyphenation is in: see
  [Hyphenation](#hyphenation---hyphens).)

Each may come in a later version, one at a time, with its own section here.

Because kepubify re-serializes every document through an HTML parser, it also
makes changes that are not part of the conversion and that kepubverto never
makes. Seen on the oracle runs: it adds `<tbody>` to tables and
`type="text/javascript"` to scripts, rewrites references (`&#46;` becomes
`.`, `&quot;` becomes `&#34;`, `&nbsp;` becomes `&#160;`), turns carriage
returns into line feeds, expands `<image/>` to `<image></image>`, and moves
the whitespace after `</body>` inside `book-inner`. None of these changes a
span id, so they do not affect compatibility.

## Open questions

Counts are from the 544-book test shelf (2026-10-05). Each question is
settled by the EPUB specification first and checked on a Kobo device second.

1. **Ids left out.** Where a span would be invalid, its id is left out (see
   [Where a span would be invalid](#where-a-span-would-be-invalid)). A device
   test should confirm that a reader does not need the missing ids.
2. **Ids already in use.** No shelf book uses `book-columns` or `book-inner`.
   One uses `kobo.P.S` ids, and it is already converted (it has `koboSpan`),
   so it is left alone under the rule above. Any other collision leaves the
   document untouched (see [Which documents are converted](#which-documents-are-converted)).
Settled:

- **Items declared `text/html`** (5 books on the 2026-10-05 count). Converted
  when they parse as XML (Baris, 2026-10-09), so that ids match kepubify's.
- **Navigation document** (75 books, in the spine in 5). kepubify converts it
  whether or not it is in the spine *(oracle)*, and the converted `nav`
  validates (epubveri 0.24.0). kepubverto converts it too, as
  [Which documents are converted](#which-documents-are-converted) says.
