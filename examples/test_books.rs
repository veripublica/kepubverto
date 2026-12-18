//! The release check of the family's RELEASING §4: convert, with the default
//! options, every book of a library read in place (epub-test-books at its
//! latest release), grade the input and the output with epubveri, and flag
//!
//! - a book whose verdict gets worse (valid < errors < fatal),
//! - a book where a character of the original becomes U+FFFD or disappears:
//!   a verdict alone passes a book whose `é` became U+FFFD and whose one error
//!   went away (ePubLift/epublift#81), and
//! - a book that gains a finding of an id, at any severity, usage included:
//!   this tool's own bar ("findings added = 0", AGENTS.md).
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
//! One line per flagged book, then `N books, M flagged`. Exit status 1 if any
//! book is flagged. A book that cannot be read at all is listed, not flagged:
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

/// How often each character occurs in the book's text entries, `skip` aside.
/// An entry the zip reader refuses is not counted.
fn characters(epub: &[u8], skip: &[String]) -> Result<BTreeMap<char, usize>, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(epub)).map_err(|e| format!("zip: {e}"))?;
    let mut counts = BTreeMap::new();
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
        for c in read_numeric_refs(&utf8_runs(&bytes)).nfc() {
            if !(c.is_control() && !matches!(c, '\t' | '\n' | '\r')) {
                *counts.entry(c).or_insert(0) += 1;
            }
        }
    }
    Ok(counts)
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

/// What is wrong with the conversion of `bytes`, if anything.
fn check(bytes: &[u8]) -> Result<Vec<String>, String> {
    let c = kepubverto::convert(bytes).map_err(|e| format!("convert: {e}"))?;
    let report_before = epubveri::validate_bytes(bytes.to_vec());
    let report_after = epubveri::validate_bytes(c.epub.clone());
    let (before, after) = (verdict(&report_before), verdict(&report_after));
    let chars_before = characters(bytes, &c.removed)?;
    let chars_after = characters(&c.epub, &[])?;

    let mut problems = Vec::new();
    if after > before {
        problems.push(format!(
            "verdict {} -> {}",
            VERDICT[before as usize], VERDICT[after as usize]
        ));
    }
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
    Ok(problems)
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
    let (mut books, mut flagged, mut unread) = (0usize, 0usize, 0usize);
    for p in collect_epubs(&root) {
        books += 1;
        let book = p.strip_prefix(&root).unwrap_or(&p).display().to_string();
        let result = std::fs::read(&p)
            .map_err(|e| format!("read: {e}"))
            .and_then(|b| check(&b));
        match result {
            Ok(problems) if problems.is_empty() => {}
            Ok(problems) => {
                flagged += 1;
                println!("{book}\t{}", problems.join("; "));
            }
            Err(e) => {
                unread += 1;
                println!("{book}\tnot converted: {e}");
            }
        }
    }
    println!("{books} books, {flagged} flagged, {unread} not converted");
    if flagged > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
