//! The book's CSS through the wrapper divs (`--wrapper-style-fixes`;
//! docs/SPANS.md, "The book's CSS through the wrapper").
//!
//! Two additions, both CSS2, so that the book's rules keep their effect once
//! `<body>`'s children sit inside `div#book-columns > div#book-inner`:
//! a twin after each selector that names a child of `body`, and one rule that
//! makes the wrapper inherit the text properties a book's `div` rule would
//! otherwise give it.

use styloria::{
    BlockItem, Combinator, ComplexSelector, QualifiedName, Rule, SimpleSelector, Spanned,
};

pub use crate::content::WRAPPER_INHERIT as INHERIT_RULE;

/// What goes between a `body` compound and the `>` after it in a twin.
const THROUGH: &str = " > div > div";

/// `css` with a twin after each selector that names a child of `body`, and
/// how many were added; `None` when there are none. Every other byte is
/// `css`'s. A twin is added only where its own text draws no epubveri finding
/// under the book's version (`epub3`), and not where the list holds it
/// already, so converting twice adds nothing.
pub(crate) fn add_twins(css: &str, epub3: bool) -> Option<(String, usize)> {
    let inserts = twin_inserts(css, epub3);
    if inserts.is_empty() {
        return None;
    }
    let count = inserts.len();
    let mut out =
        String::with_capacity(css.len() + inserts.iter().map(|i| i.1.len()).sum::<usize>());
    let mut from = 0;
    for (at, text) in &inserts {
        out.push_str(&css[from..*at]);
        out.push_str(text);
        from = *at;
    }
    out.push_str(&css[from..]);
    Some((out, count))
}

/// The twins [`add_twins`] adds, as (byte offset in `css`, text to insert
/// there), in source order.
pub(crate) fn twin_inserts(css: &str, epub3: bool) -> Vec<(usize, String)> {
    let (sheet, _) = styloria::parse_stylesheet(css);
    let mut inserts: Vec<(usize, String)> = Vec::new();
    for rule in &sheet.rules {
        rule_twins(css, rule, epub3, &mut inserts);
    }
    inserts
}

fn rule_twins(css: &str, rule: &Spanned<Rule<'_>>, epub3: bool, out: &mut Vec<(usize, String)>) {
    match &rule.node {
        Rule::Qualified(q) => {
            // A list that does not parse is dropped by every reader: left
            // alone. Rules nested in a style rule are not looked into.
            let Ok(list) = styloria::parse_selector_list(&q.prelude) else {
                return;
            };
            let written: Vec<&str> = list
                .selectors
                .iter()
                .map(|s| css[s.span.start..s.span.end].trim())
                .collect();
            let twins: Vec<Option<String>> =
                list.selectors.iter().map(|s| twin_of(css, s)).collect();
            for (i, sel) in list.selectors.iter().enumerate() {
                let Some(twin) = &twins[i] else {
                    continue;
                };
                // Already there, or this selector is itself another's twin
                // (a book converted before): nothing to add.
                let is_a_twin = twins.iter().flatten().any(|t| t == written[i]);
                if is_a_twin || written.contains(&twin.as_str()) || !clean(twin, epub3) {
                    continue;
                }
                out.push((sel.span.end, format!(", {twin}")));
            }
        }
        // `@media`, `@supports` and the like hold style rules in their block.
        Rule::At(at) => {
            if let Some(block) = &at.block {
                for item in &block.node {
                    if let BlockItem::Rule(r) = item {
                        rule_twins(css, r, epub3, out);
                    }
                }
            }
        }
    }
}

/// The twin of `sel`: the same text, with ` > div > div` after the first
/// compound that has the type selector `body` and is followed by `>`.
fn twin_of(css: &str, sel: &Spanned<ComplexSelector<'_>>) -> Option<String> {
    let c = &sel.node;
    let i = (0..c.combinators.len()).find(|&i| {
        c.combinators[i] == Combinator::Child && is_body(&c.compounds[i].node.simples)
    })?;
    let cut = c.compounds[i].span.end;
    Some(format!(
        "{}{THROUGH}{}",
        &css[sel.span.start..cut],
        &css[cut..sel.span.end]
    ))
}

/// The compound has the type selector `body`, with no namespace prefix.
/// Case matters: an XHTML document's `body` is lower case.
fn is_body(simples: &[Spanned<SimpleSelector<'_>>]) -> bool {
    simples.iter().any(|s| {
        matches!(&s.node, SimpleSelector::Type(QualifiedName { namespace: None, local })
            if local.node == "body")
    })
}

/// The twin, as a rule of its own, draws no finding under the book's version.
fn clean(twin: &str, epub3: bool) -> bool {
    crate::css::clean(&format!("{twin} {{ color: inherit }}"), epub3)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn twins(css: &str) -> Option<(String, usize)> {
        add_twins(css, true)
    }

    #[test]
    fn a_body_child_selector_gets_a_twin_after_it() {
        assert_eq!(
            twins("body.titleleaf>p { text-align: center }").unwrap(),
            (
                "body.titleleaf>p, body.titleleaf > div > div>p { text-align: center }".into(),
                1
            )
        );
        assert_eq!(
            twins("h1, body > h1.x:first-child, p { margin: 0 }")
                .unwrap()
                .0,
            "h1, body > h1.x:first-child, body > div > div > h1.x:first-child, p { margin: 0 }"
        );
    }

    #[test]
    fn only_the_child_combinator_after_body_counts() {
        for css in [
            "body p { margin: 0 }",
            "div > p { margin: 0 }",
            ".titleleaf > p { margin: 0 }",
            "BODY > p { margin: 0 }",
            "body + p { margin: 0 }",
            "p { margin: 0 }",
        ] {
            assert_eq!(twins(css), None, "{css}");
        }
        assert_eq!(
            twins("html > body > p { margin: 0 }").unwrap().0,
            "html > body > p, html > body > div > div > p { margin: 0 }"
        );
    }

    #[test]
    fn inside_media_too_and_every_other_byte_is_kept() {
        let css = "/* a */ @media screen {\n  body > p{margin:0}\n}\np { color: red }";
        assert_eq!(
            twins(css).unwrap().0,
            "/* a */ @media screen {\n  body > p, body > div > div > p{margin:0}\n}\np { color: red }"
        );
    }

    #[test]
    fn converting_twice_adds_nothing() {
        let (once, _) = twins("body > p { margin: 0 }").unwrap();
        assert_eq!(twins(&once), None);
    }

    #[test]
    fn a_list_that_does_not_parse_is_left_alone() {
        assert_eq!(twins("body > p, p:: { margin: 0 }"), None);
    }

    #[test]
    fn a_twin_that_would_draw_a_finding_is_not_added() {
        // EPUB 2 takes CSS2: `::before` is CSS-008 there, so no second one.
        assert_eq!(
            add_twins("body > p::before { content: \"x\" }", false),
            None
        );
        assert!(add_twins("body > p::before { content: \"x\" }", true).is_some());
        assert!(add_twins("body > p:before { content: \"x\" }", false).is_some());
    }

    #[test]
    fn the_inherit_rule_draws_no_finding() {
        assert!(crate::css::clean(INHERIT_RULE, true));
        assert!(crate::css::clean(INHERIT_RULE, false));
    }
}
