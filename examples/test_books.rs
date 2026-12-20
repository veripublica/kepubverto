//! The release check of the family's RELEASING §4: convert, with the default
//! options, every book of a library read in place (epub-test-books at its
//! latest release), grade the input and the output with epubveri, and flag
//!
//! - a book whose verdict gets worse (valid < errors < fatal),
//! - a book where a character of the original becomes U+FFFD or disappears:
//!   a verdict alone passes a book whose `é` became U+FFFD and whose one error
//!   went away (ePubLift/epublift#81), and
//! - a book that gains a finding of an id, at any severity, usage included:
//!   this tool's own bar ("findings added = 0", AGENTS.md),
//! - a book where an attribute value of the original changes or goes, or an
//!   attribute appears that the conversion does not write (RELEASING §4,
//!   2026-12-19, from epubsana#11: a fix that turned `&lang=` in an `href`
//!   into U+2329 left the text alone), and
//! - a book whose output holds a character that is nowhere in the original
//!   and is not one kepubverto writes itself (`OWN_TEXT`).
//!
//! Attributes are read from every markup entry by a scanner of tags, not a
//! parser, so a document that is not well-formed is compared too. Allowed:
//! the attributes of the elements the conversion adds (`ADDED_ATTRIBUTES`),
//! and a value rewritten to another spelling of the same file name (the same
//! after references and percent escapes are read; docs/SPANS.md, "File names
//! in the table of contents").
//!
//! Characters are counted over every text entry of the book (markup, package,
//! NCX, CSS), after NFC and after numeric character references are read. The
//! spans, divs and rules a conversion adds only add characters. A byte that is
//! not UTF-8 does not count, nor do control characters (the NULs of a UTF-16
//! file read as bytes): what a transcode would do to them shows as U+FFFD or as
//! a lost character of its own. The entries the conversion removes
//! (`Conversion::removed`, a Mac archiver's leftovers) are not the book's text.
//!
//!   cargo run --release --example test_books -- <dir>
//!
//! One line per flagged book, one per book whose verdict goes from invalid to
//! valid (listed, not flagged), then `N books, M flagged, …`. Exit status 1 if
//! any book is flagged. A book that cannot be read at all is listed, not flagged:
//! the library ships some broken on purpose, and such a book is refused whole.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use epubveri::report::{Report, Severity};
use unicode_normalization::UnicodeNormalization;

/// 0 valid, 1 errors, 2 fatal.
fn verdict(r: &Report) -> u8 {
    let has = |s| r.messages.iter().any(|m| m.severity == s);
    if has(Severity::Fatal) {
        2
    } else if has(Severity::Error) {
        1
    } else {
        0
    }
}

const VERDICT: [&str; 3] = ["valid", "errors", "fatal"];

/// How often each finding id occurs.
fn finding_ids(r: &Report) -> BTreeMap<String, usize> {
    let mut ids = BTreeMap::new();
    for m in &r.messages {
        *ids.entry(m.id.to_string()).or_insert(0) += 1;
    }
    ids
}

fn is_text_entry(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        ".xhtml", ".html", ".htm", ".opf", ".ncx", ".svg", ".css", ".xml", ".smil",
    ]
    .iter()
    .any(|ext| lower.ends_with(ext))
}

/// `text` with every `&#…;` reference read as its character.
fn read_numeric_refs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("&#") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let decoded = after.find(';').and_then(|end| {
            let body = &after[..end];
            let n = match body.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok(),
                None => body.parse().ok(),
            }?;
            Some((char::from_u32(n)?, end))
        });
        match decoded {
            Some((c, end)) => {
                out.push(c);
                rest = &after[end + 1..];
            }
            None => {
                out.push_str("&#");
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The UTF-8 runs of `bytes`; a byte that is not UTF-8 is dropped.
fn utf8_runs(bytes: &[u8]) -> String {
    bytes.utf8_chunks().map(|c| c.valid()).collect()
}

/// The book's text entries, `skip` aside, as their UTF-8 runs. An entry the
/// zip reader refuses is left out.
fn text_entries(epub: &[u8], skip: &[String]) -> Result<BTreeMap<String, String>, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(epub)).map_err(|e| format!("zip: {e}"))?;
    let mut out = BTreeMap::new();
    for i in 0..zip.len() {
        let Ok(mut entry) = zip.by_index(i) else {
            continue;
        };
        let Ok(name) = entry.name().map(|n| n.to_string()) else {
            continue;
        };
        if !is_text_entry(&name) || skip.contains(&name) {
            continue;
        }
        let mut bytes = Vec::new();
        if entry.read_to_end(&mut bytes).is_err() {
            continue;
        }
        out.insert(name, utf8_runs(&bytes));
    }
    Ok(out)
}

/// How often each character occurs in the book's text entries.
fn characters(entries: &BTreeMap<String, String>) -> BTreeMap<char, usize> {
    let mut counts = BTreeMap::new();
    for text in entries.values() {
        for c in read_numeric_refs(text).nfc() {
            if !(c.is_control() && !matches!(c, '\t' | '\n' | '\r')) {
                *counts.entry(c).or_insert(0) += 1;
            }
        }
    }
    counts
}

/// Everything the conversion writes with the default options, as text: the
/// span tag, the wrapper divs, the style elements and their rules, a twin's
/// ` > div > div`, and the percent escapes and references of a rewritten file
/// name (docs/SPANS.md). A character of these that is new to a book is ours.
const OWN_TEXT: &[&str] = &[
    r#"<span class="koboSpan" id="kobo.0123456789.">"#,
    "</span>",
    r#"<div id="book-columns"><div id="book-inner">"#,
    "</div></div>",
    r#"<style class="kobostylehacks">div#book-inner { margin-top: 0; margin-bottom: 0;}</style>"#,
    r#"<style type="text/css">"#,
    "div#book-columns, div#book-inner { color: inherit; font-family: inherit; \
     font-size: inherit; font-style: inherit; font-variant: inherit; font-weight: inherit; \
     letter-spacing: inherit; line-height: inherit; text-align: inherit; text-indent: inherit; \
     text-transform: inherit; white-space: inherit; word-spacing: inherit }",
    " > div > div",
    "%0123456789ABCDEF",
    "&amp;&quot;&#39;",
    "<![CDATA[]]>",
    "\n",
];

/// The attributes of the elements the conversion adds: (element, attribute,
/// value), where a value ending in `*` stands for any digits and dots after.
const ADDED_ATTRIBUTES: &[(&str, &str, &str)] = &[
    ("span", "class", "koboSpan"),
    ("span", "id", "kobo.*"),
    ("div", "id", "book-columns"),
    ("div", "id", "book-inner"),
    ("style", "class", "kobostylehacks"),
    ("style", "type", "text/css"),
];

fn is_added_attribute(key: &(String, String, String)) -> bool {
    ADDED_ATTRIBUTES.iter().any(|&(e, a, v)| {
        key.0 == e
            && key.1 == a
            && match v.strip_suffix('*') {
                Some(prefix) => key.2.strip_prefix(prefix).is_some_and(|rest| {
                    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit() || c == '.')
                }),
                None => key.2 == v,
            }
    })
}

fn is_markup_entry(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    !lower.ends_with(".css")
}

/// Every (element, attribute, value) of the start tags in `text`, as written:
/// comments, CDATA sections, processing instructions and declarations are
/// skipped. A tag that does not scan is dropped from where it stops.
fn attributes(text: &str) -> Vec<(String, String, String)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let find = |from: usize, pat: &str| text[from..].find(pat).map(|k| from + k);
    let is_name =
        |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b':' | b'-' | b'.') || c >= 0x80;
    while let Some(lt) = find(i, "<") {
        let rest = &text[lt..];
        let skip_to = |end: &str| find(lt, end).map_or(b.len(), |k| k + end.len());
        if rest.starts_with("<!--") {
            i = skip_to("-->");
        } else if rest.starts_with("<![CDATA[") {
            i = skip_to("]]>");
        } else if rest.starts_with("<?") {
            i = skip_to("?>");
        } else if rest.starts_with("<!") {
            // A DOCTYPE with an internal subset closes after its `]`.
            let close = find(lt, ">").unwrap_or(b.len());
            i = match find(lt, "[") {
                Some(open) if open < close => find(open, "]").map_or(b.len(), |k| k + 1),
                _ => close,
            };
        } else if b
            .get(lt + 1)
            .is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_' || c >= 0x80)
        {
            let mut j = lt + 1;
            while j < b.len() && is_name(b[j]) {
                j += 1;
            }
            let element = text[lt + 1..j].to_string();
            loop {
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j >= b.len() || b[j] == b'>' || b[j] == b'/' || !is_name(b[j]) {
                    break;
                }
                let start = j;
                while j < b.len() && is_name(b[j]) {
                    j += 1;
                }
                let name = text[start..j].to_string();
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                if b.get(j) != Some(&b'=') {
                    out.push((element.clone(), name, String::new()));
                    continue;
                }
                j += 1;
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                let value = match b.get(j) {
                    Some(&q) if q == b'"' || q == b'\'' => {
                        let end = text[j + 1..].find(q as char).map_or(b.len(), |k| j + 1 + k);
                        let v = &text[j + 1..end];
                        j = (end + 1).min(b.len());
                        v
                    }
                    _ => {
                        let start = j;
                        while j < b.len() && !b[j].is_ascii_whitespace() && b[j] != b'>' {
                            j += 1;
                        }
                        &text[start..j]
                    }
                };
                out.push((element.clone(), name, value.to_string()));
            }
            i = j.max(lt + 1);
        } else {
            i = lt + 1;
        }
    }
    out
}

/// A file name with its references and percent escapes read.
fn spelled(value: &str) -> String {
    let text = read_numeric_refs(value)
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |k: usize| b.get(k).and_then(|&c| (c as char).to_digit(16));
        match (b[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (c, _, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

type Attr = (String, String, String);

/// What changed in the attributes of one entry, past what the conversion
/// writes: values gone, and values that are new.
fn attribute_changes(before: &str, after: &str) -> (Vec<Attr>, Vec<Attr>) {
    let mut counts: BTreeMap<Attr, isize> = BTreeMap::new();
    for a in attributes(before) {
        *counts.entry(a).or_insert(0) += 1;
    }
    for a in attributes(after) {
        *counts.entry(a).or_insert(0) -= 1;
    }
    let mut gone = Vec::new();
    let mut new = Vec::new();
    for (a, n) in counts {
        for _ in 0..n.max(0) {
            gone.push(a.clone());
        }
        if n < 0 && !is_added_attribute(&a) {
            for _ in 0..-n {
                new.push(a.clone());
            }
        }
    }
    // A file name rewritten to another spelling of itself.
    gone.retain(|g| {
        let k = new
            .iter()
            .position(|n| n.0 == g.0 && n.1 == g.1 && spelled(&n.2) == spelled(&g.2));
        match k {
            Some(k) => {
                new.remove(k);
                false
            }
            None => true,
        }
    });
    (gone, new)
}

fn collect_epubs(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let Ok(kind) = e.file_type() else { continue };
            let p = e.path();
            if kind.is_dir() {
                stack.push(p);
            } else if kind.is_file() && p.extension().is_some_and(|x| x == "epub") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// What is wrong with the conversion of `bytes`, if anything, and whether
/// its verdict went from invalid to valid (`Some((before, after))`).
type Outcome = (Vec<String>, Option<(u8, u8)>);

fn check(bytes: &[u8]) -> Result<Outcome, String> {
    let c = kepubverto::convert(bytes).map_err(|e| format!("convert: {e}"))?;
    let report_before = epubveri::validate_bytes(bytes.to_vec());
    let report_after = epubveri::validate_bytes(c.epub.clone());
    let (before, after) = (verdict(&report_before), verdict(&report_after));
    let entries_before = text_entries(bytes, &c.removed)?;
    let entries_after = text_entries(&c.epub, &[])?;
    let chars_before = characters(&entries_before);
    let chars_after = characters(&entries_after);

    let mut problems = Vec::new();
    if after > before {
        problems.push(format!(
            "verdict {} -> {}",
            VERDICT[before as usize], VERDICT[after as usize]
        ));
    }
    let improved = (before > 0 && after == 0).then_some((before, after));
    let (ids_before, ids_after) = (finding_ids(&report_before), finding_ids(&report_after));
    let added: Vec<String> = ids_after
        .iter()
        .filter_map(|(id, &n)| {
            let had = ids_before.get(id).copied().unwrap_or(0);
            (n > had).then(|| format!("{id} +{}", n - had))
        })
        .collect();
    if !added.is_empty() {
        problems.push(format!("findings added: {}", added.join(", ")));
    }
    let count = |m: &BTreeMap<char, usize>, c| m.get(&c).copied().unwrap_or(0);
    let fffd = (
        count(&chars_before, '\u{FFFD}'),
        count(&chars_after, '\u{FFFD}'),
    );
    if fffd.1 > fffd.0 {
        problems.push(format!("U+FFFD {} -> {}", fffd.0, fffd.1));
    }
    let lost: Vec<String> = chars_before
        .keys()
        .filter(|&&ch| count(&chars_after, ch) == 0)
        .map(|ch| format!("U+{:04X}", *ch as u32))
        .collect();
    if !lost.is_empty() {
        problems.push(format!("lost {}", lost.join(" ")));
    }
    let own: String = OWN_TEXT.concat();
    let new_chars: Vec<String> = chars_after
        .keys()
        .filter(|&&ch| ch != '\u{FFFD}' && count(&chars_before, ch) == 0 && !own.contains(ch))
        .map(|ch| format!("U+{:04X}", *ch as u32))
        .collect();
    if !new_chars.is_empty() {
        problems.push(format!("new {}", new_chars.join(" ")));
    }
    let show = |a: &Attr| format!("{}@{}=\"{}\"", a.0, a.1, a.2);
    for (name, text) in &entries_before {
        if !is_markup_entry(name) {
            continue;
        }
        let Some(out) = entries_after.get(name) else {
            continue;
        };
        if out == text {
            continue;
        }
        let (gone, new) = attribute_changes(text, out);
        if !gone.is_empty() || !new.is_empty() {
            let mut parts: Vec<String> = gone
                .iter()
                .take(3)
                .map(|a| format!("-{}", show(a)))
                .collect();
            parts.extend(new.iter().take(3).map(|a| format!("+{}", show(a))));
            problems.push(format!(
                "attributes in {name}: {} gone, {} new ({})",
                gone.len(),
                new.len(),
                parts.join(" ")
            ));
        }
    }
    Ok((problems, improved))
}

fn main() -> ExitCode {
    let Some(root) = std::env::args().nth(1) else {
        eprintln!("usage: test_books <dir>");
        return ExitCode::FAILURE;
    };
    let root = PathBuf::from(root);
    println!(
        "kepubverto {} / epubveri {}",
        env!("CARGO_PKG_VERSION"),
        epubveri::VERSION
    );
    let (mut books, mut flagged, mut unread, mut improved) = (0usize, 0usize, 0usize, 0usize);
    for p in collect_epubs(&root) {
        books += 1;
        let book = p.strip_prefix(&root).unwrap_or(&p).display().to_string();
        let result = std::fs::read(&p)
            .map_err(|e| format!("read: {e}"))
            .and_then(|b| check(&b));
        if let Ok((_, Some((before, after)))) = &result {
            improved += 1;
            println!(
                "{book}\tinvalid to valid: {} -> {}",
                VERDICT[*before as usize], VERDICT[*after as usize]
            );
        }
        match result {
            Ok((problems, _)) if problems.is_empty() => {}
            Ok((problems, _)) => {
                flagged += 1;
                println!("{book}\t{}", problems.join("; "));
            }
            Err(e) => {
                unread += 1;
                println!("{book}\tnot converted: {e}");
            }
        }
    }
    println!(
        "{books} books, {flagged} flagged, {unread} not converted, {improved} invalid to valid"
    );
    if flagged > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
