//! WebAssembly bindings for [`kepubverto`]: convert an EPUB to a KEPUB in the
//! browser. The bytes never leave the page.
//!
//! ```js
//! import init, { convert } from "kepubverto-wasm";
//! await init();
//! const r = convert(new Uint8Array(await file.arrayBuffer()));
//! r.documents.filter((d) => d.outcome === "left_alone"); // and why, in d.reason
//! const kepub = r.epub; // Uint8Array → download <name>.kepub.epub
//! convert(bytes, "auto"); // the CLI's --hyphens auto ("none" turns it off)
//! convert(bytes, undefined, ["p { text-indent: 1.5em }"]); // the CLI's --css
//! convert(bytes, undefined, undefined, false); // --wrapper-style-fixes off
//! ```

use serde::Serialize;
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

/// The crate version, with the git hash it was built from.
#[wasm_bindgen]
pub fn version() -> String {
    kepubverto::VERSION.to_string()
}

/// One content document and what became of it.
#[derive(Serialize, Tsify)]
pub struct Document {
    pub path: String,
    /// `"converted"`, `"already_converted"`, `"nothing_to_do"` or `"left_alone"`.
    pub outcome: String,
    /// The `koboSpan` elements added (0 unless converted).
    pub spans: usize,
    /// Why a document was left alone, for a person to read.
    #[tsify(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// For a document left alone: the code the CLI's `--format json` gives
    /// it (`"RSC-016"`, `"KEPUB-003"`, …), epubcheck's where it has one.
    #[tsify(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// For a document left alone: that code's severity, `"fatal"` or
    /// `"error"`.
    #[tsify(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
}

#[derive(Serialize, Tsify)]
pub struct Conversion {
    #[serde(with = "serde_bytes_as_array")]
    #[tsify(type = "Uint8Array")]
    pub epub: Vec<u8>,
    pub documents: Vec<Document>,
    /// Every content document is converted (now, or before this run).
    pub complete: bool,
    /// The entries removed from the container: files a Mac's archiver adds
    /// (`__MACOSX/…`, `.DS_Store`) that the book does not list.
    pub removed: Vec<String>,
    /// `hyphens` was given and not applied: the book is EPUB 2, whose style
    /// sheets are CSS2, which has no `hyphens` property.
    pub hyphens_skipped: bool,
    /// The selector twins the wrapper style fixes added, in all files (0 when
    /// they are off).
    pub twins: usize,
}

/// Convert an EPUB. `hyphens` mirrors the CLI's `--hyphens`: `"auto"` or
/// `"none"` adds CSS that turns hyphenation on or off; leave it out to let the
/// book decide. An EPUB 2 book gets none (`hyphens_skipped`). `css` mirrors `--css`, one string per value: CSS added to
/// every converted document, after kepubverto's own. Throws on any other
/// `hyphens` value, on a refused `css` value (the message says why, prefixed
/// `extra CSS:`, plus `value N` when there are several), and when the book
/// cannot be read at all. `wrapper_style_fixes` mirrors
/// `--wrapper-style-fixes`: on unless it is `false`, which leaves the book's
/// CSS as it is, as kepubify does.
#[wasm_bindgen]
pub fn convert(
    epub: &[u8],
    hyphens: Option<String>,
    css: Option<Vec<String>>,
    wrapper_style_fixes: Option<bool>,
) -> Result<Ts<Conversion>, JsError> {
    Ok(Ts::from_rust(&conversion(
        epub,
        hyphens,
        css,
        wrapper_style_fixes,
    )?)?)
}

// The body of `convert`, kept apart so a native test can read what it returns:
// a `Ts<…>` holds a JavaScript value, which a native test cannot build. The
// documentation is on `convert`, since that is what reaches the `.d.ts`.
fn conversion(
    epub: &[u8],
    hyphens: Option<String>,
    css: Option<Vec<String>>,
    wrapper_style_fixes: Option<bool>,
) -> Result<Conversion, JsError> {
    let hyphens = match hyphens.as_deref() {
        None => None,
        Some("auto") => Some(kepubverto::Hyphens::Auto),
        Some("none") => Some(kepubverto::Hyphens::None),
        Some(h) => {
            return Err(JsError::new(&format!(
                "invalid value '{h}' for hyphens; supported values: auto, none"
            )));
        }
    };
    let css = css.unwrap_or_default();
    let several = css.len() > 1;
    let options = kepubverto::Options {
        hyphens,
        css,
        wrapper_style_fixes: wrapper_style_fixes.unwrap_or(true),
    };
    let c = kepubverto::convert_with(epub, &options).map_err(|e| match e {
        // The page names the field, not the CLI flag.
        kepubverto::Error::Css(e) if several => {
            JsError::new(&format!("extra CSS, value {}: {}", e.value, e.reason))
        }
        kepubverto::Error::Css(e) => JsError::new(&format!("extra CSS: {}", e.reason)),
        e => JsError::new(&e.to_string()),
    })?;
    let complete = c.complete();
    let epub3 = c.epub3;
    let removed = c.removed;
    let hyphens_skipped = c.hyphens_skipped;
    let twins = c.twins.iter().map(|(_, n)| n).sum();
    let documents = c
        .documents
        .into_iter()
        .map(|d| {
            let (outcome, spans, reason) = match d.outcome {
                kepubverto::Outcome::Converted { spans } => ("converted", spans, None),
                kepubverto::Outcome::AlreadyConverted => ("already_converted", 0, None),
                kepubverto::Outcome::NothingToDo => ("nothing_to_do", 0, None),
                kepubverto::Outcome::LeftAlone(r) => ("left_alone", 0, Some(r)),
            };
            let code = reason.as_ref().map(|r| r.code_for(&d.media_type, epub3));
            Document {
                path: d.path,
                outcome: outcome.to_string(),
                spans,
                reason: reason.map(|r| r.to_string()),
                code: code.map(|(c, _)| c.to_string()),
                severity: code.map(|(_, s)| s.as_str().to_string()),
            }
        })
        .collect();
    Ok(Conversion {
        epub: c.epub,
        documents,
        complete,
        removed,
        hyphens_skipped,
        twins,
    })
}

/// serde-wasm-bindgen turns a `Vec<u8>` into a JS array of numbers; this sends
/// it as bytes, which arrive as a `Uint8Array`.
mod serde_bytes_as_array {
    pub fn serialize<S: serde::Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bytes(v)
    }
}
