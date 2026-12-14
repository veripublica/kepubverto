//! "Never make a book worse": valid books stay valid. Each fixture is graded
//! by epubveri before and after the conversion. Only the tests validate;
//! the conversion never does (docs/SPANS.md).

use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// A 1×1 PNG.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

/// The bodies every fixture book carries: the shapes the rules treat
/// differently.
const BODIES: &[&str] = &[
    "<h1>Chapter one</h1><p>One. Two! Three? “Four.” Five</p><p>3.14 is pi. Mr. Smith.</p>",
    "<div><p>In a div. <b>Bold.</b> <i>Italic</i> tail.</p> <p/> <p></p></div>",
    "<p><img src=\"../Images/i.png\" alt=\"\"/></p><p>a<img src=\"../Images/i.png\" alt=\"\"/>b</p>",
    "<ul><li>x. y</li><li><p>nested. p</p></li></ul><ol><li>one</li></ol>",
    "<table><tr><td>c. d</td><td> </td></tr></table>",
    "<blockquote><p>Quoted. Text.</p></blockquote><pre>pre. text</pre>",
    "<p>a<!-- c. d -->b<br/>c. d</p><dl><dt>t</dt><dd>d. e</dd></dl>",
    "<p><a href=\"c0.xhtml\">link. text</a> more. <span>inner</span></p>",
    "<p>abc<![CDATA[x. y & <z>. w]]>def. <b><![CDATA[b. ]]></b></p><p><![CDATA[]]></p>",
];

/// Shapes only EPUB 3 has. An `img` whose caption stands in for `alt` (issue
/// #2): epubveri reports a missing `alt` from 0.39.0 on.
const EPUB3_BODIES: &[&str] = &[
    "<figure>\n<figcaption>Figure 1. A caption.</figcaption>\n<img src=\"../Images/i.png\"/>\n</figure><p>After it.</p>",
    // An `option` takes a span only without `label` outside a `datalist`
    // (HTML's content model; epubveri reports both other cases from 0.50.0).
    "<p><select name=\"s\"><option>One. Two.</option><optgroup label=\"g\"><option>Three.</option></optgroup><option label=\"L\">Four. Five.</option></select> <input list=\"d\" name=\"i\"/><datalist id=\"d\"><option>Six. Seven.</option></datalist></p>",
    // A `time` without `datetime` holds text only (epubveri 0.55.0 reports a
    // span there). So does `rp`, which has a usage finding of its own in any
    // book, so `tests/convert.rs` holds that case.
    "<p>On <time>2020-01-02</time>, or <time datetime=\"2020-01-02\">Jan. 2</time>. <ruby>漢<rt>kan</rt>字<rt>ji</rt></ruby></p>",
];

/// Rules the wrapper divs break (docs/SPANS.md, "The book's CSS through the
/// wrapper"), in CSS2, so that both versions take them.
const STYLESHEET: &str = "body > h1:first-child { text-align: center }\nbody.x > p, h1 { margin: 0 }\ndiv { font-weight: bold }\n@media print { body > ul { margin: 0 } }\n";

fn bodies(epub3: bool) -> Vec<&'static str> {
    let extra = if epub3 { EPUB3_BODIES } else { &[] };
    BODIES.iter().chain(extra).copied().collect()
}

fn epub3_page(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"en\" lang=\"en\">\n<head>\n<title>T</title>\n<link rel=\"stylesheet\" type=\"text/css\" href=\"../Styles/s.css\"/>\n<style>body > p:first-child {{ text-indent: 0 }}</style>\n</head>\n<body>\n{body}\n</body>\n</html>\n"
    )
}

fn epub2_page(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.1//EN\" \"http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd\">\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xml:lang=\"en\">\n<head>\n<title>T</title>\n<link rel=\"stylesheet\" type=\"text/css\" href=\"../Styles/s.css\"/>\n<style type=\"text/css\">body > p:first-child {{ text-indent: 0 }}</style>\n</head>\n<body>\n{body}\n<p>Entities&nbsp;too. &ldquo;Quoted.&rdquo; Done</p>\n</body>\n</html>\n"
    )
}

fn book(epub3: bool) -> Vec<u8> {
    let mut items = String::new();
    let mut spine = String::new();
    for i in 0..bodies(epub3).len() {
        items.push_str(&format!(
            r#"<item id="c{i}" href="Text/c{i}.xhtml" media-type="application/xhtml+xml"/>"#
        ));
        spine.push_str(&format!(r#"<itemref idref="c{i}"/>"#));
    }
    items.push_str(r#"<item id="img" href="Images/i.png" media-type="image/png"/>"#);
    items.push_str(r#"<item id="css" href="Styles/s.css" media-type="text/css"/>"#);
    let opf = if epub3 {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:0b2cbd9c-5f30-4d5c-9a35-2a7e3b9f3c11</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language><meta property="dcterms:modified">2026-01-01T00:00:00Z</meta></metadata><manifest>{items}<item id="nav" href="Text/nav.xhtml" media-type="application/xhtml+xml" properties="nav"/></manifest><spine>{spine}</spine></package>"#
        )
    } else {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf"><dc:identifier id="id">urn:uuid:0b2cbd9c-5f30-4d5c-9a35-2a7e3b9f3c11</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest>{items}<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/></manifest><spine toc="ncx">{spine}</spine></package>"#
        )
    };
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    z.start_file("mimetype", stored).unwrap();
    z.write_all(b"application/epub+zip").unwrap();
    z.start_file("META-INF/container.xml", deflated).unwrap();
    z.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
    z.start_file("OEBPS/content.opf", deflated).unwrap();
    z.write_all(opf.as_bytes()).unwrap();
    z.start_file("OEBPS/Styles/s.css", deflated).unwrap();
    z.write_all(STYLESHEET.as_bytes()).unwrap();
    z.start_file("OEBPS/Images/i.png", stored).unwrap();
    z.write_all(PNG).unwrap();
    for (i, body) in bodies(epub3).iter().enumerate() {
        let page = if epub3 {
            epub3_page(body)
        } else {
            epub2_page(body)
        };
        z.start_file(format!("OEBPS/Text/c{i}.xhtml"), deflated)
            .unwrap();
        z.write_all(page.as_bytes()).unwrap();
    }
    if epub3 {
        z.start_file("OEBPS/Text/nav.xhtml", deflated).unwrap();
        z.write_all(epub3_page(r#"<nav epub:type="toc"><h1>Contents</h1><ol><li><a href="c0.xhtml">Chapter one. Start</a></li></ol></nav>"#).as_bytes()).unwrap();
    } else {
        z.start_file("OEBPS/toc.ncx", deflated).unwrap();
        z.write_all(br#"<?xml version="1.0" encoding="utf-8"?><ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head><meta name="dtb:uid" content="urn:uuid:0b2cbd9c-5f30-4d5c-9a35-2a7e3b9f3c11"/><meta name="dtb:depth" content="1"/><meta name="dtb:totalPageCount" content="0"/><meta name="dtb:maxPageNumber" content="0"/></head><docTitle><text>T</text></docTitle><navMap><navPoint id="n1" playOrder="1"><navLabel><text>One</text></navLabel><content src="Text/c0.xhtml"/></navPoint></navMap></ncx>"#).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// Every finding, at every severity down to usage: a user reads the total, so
/// a usage finding the conversion adds is a book made worse too.
fn findings(epub: &[u8]) -> Vec<String> {
    let report = epubveri::validate_bytes(epub.to_vec());
    report
        .messages
        .iter()
        .map(|m| format!("{} {:?} {} [{:?}]", m.id, m.severity, m.text, m.location))
        .collect()
}

fn stays_valid(epub3: bool, options: kepubverto::Options) -> kepubverto::Conversion {
    let input = book(epub3);
    assert_eq!(
        findings(&input),
        Vec::<String>::new(),
        "the fixture itself must have no finding"
    );
    let c = kepubverto::convert_with(&input, &options).unwrap();
    assert!(c.complete());
    assert!(
        c.spans() > 40,
        "the fixture exercises the rules ({} spans)",
        c.spans()
    );
    assert_eq!(findings(&c.epub), Vec::<String>::new());
    c
}

#[test]
fn a_valid_epub3_stays_valid() {
    let _ = stays_valid(true, Default::default());
}

#[test]
fn a_valid_epub2_stays_valid() {
    let _ = stays_valid(false, Default::default());
}

/// Every `--hyphens` value, in both versions: the added CSS and its
/// `<style>` element add no finding either. EPUB 2 gets none (CSS2 has no
/// `hyphens`), and says so.
#[test]
fn hyphens_keeps_a_valid_book_valid() {
    for epub3 in [true, false] {
        for h in [kepubverto::Hyphens::Auto, kepubverto::Hyphens::None] {
            let c = stays_valid(
                epub3,
                kepubverto::Options {
                    hyphens: Some(h),
                    ..Default::default()
                },
            );
            assert_eq!(c.hyphens_skipped, !epub3);
        }
    }
}

/// `--css` with what a user might write, markup characters in its text
/// included, in both versions: the element and its CSS add no finding.
/// EPUB 2 takes CSS2 only, so its values use CSS2's syntax.
#[test]
fn css_keeps_a_valid_book_valid() {
    let css = |epub3: bool| {
        let (before, media) = if epub3 {
            ("::before", "@media (max-width: 600px)")
        } else {
            (":before", "@media print")
        };
        vec![
            "p { text-indent: 1.5em; margin: 0 }".to_string(),
            format!(r#"blockquote{before} {{ content: "<< & >>" }} /* a & b < c */"#),
            format!("{media} {{ h1 {{ font-size: 1.2em !important }} }}"),
        ]
    };
    for epub3 in [true, false] {
        let _ = stays_valid(
            epub3,
            kepubverto::Options {
                hyphens: Some(kepubverto::Hyphens::Auto),
                css: css(epub3),
                ..Default::default()
            },
        );
    }
}

/// `--wrapper-style-fixes` (the default), in both versions: the twins in the stylesheet and
/// in `<style>`, and the inherit rule, add no finding.
#[test]
fn wrapper_style_fixes_keep_a_valid_book_valid() {
    for epub3 in [true, false] {
        let c = stays_valid(epub3, kepubverto::Options::default());
        let in_sheet = c.twins.iter().find(|(p, _)| p == "OEBPS/Styles/s.css");
        assert_eq!(in_sheet.map(|t| t.1), Some(3), "{:?}", c.twins);
        assert!(c.twins.len() > 1, "the <style> elements too: {:?}", c.twins);
        // Off: the book's CSS as it is, as kepubify leaves it.
        let off = stays_valid(
            epub3,
            kepubverto::Options {
                wrapper_style_fixes: false,
                ..Default::default()
            },
        );
        assert!(off.twins.is_empty());
    }
}
