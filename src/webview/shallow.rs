//! Mail nested deeper than a web view draws.
//!
//! Some mail programs put another bare `<div>` around the message at every reply. WebKit
//! draws nothing below some 512 elements, so in a long conversation the newest text, which
//! is the deepest, was a blank space.

use std::borrow::Cow;

use scraper::{Html, Node};

/// How many `<div>`s deep an email may be before its bare ones are taken out: far more than
/// any layout needs, and far enough under WebKit's limit for what else is around the text.
const DEEPEST: usize = 200;

/// Elements that start on a line of their own, with or without a `<div>` around them.
const BLOCKS: &[&str] = &[
    "address",
    "article",
    "blockquote",
    "center",
    "div",
    "dl",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "main",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "ul",
];

/// `html`, without the `<div>`s that change nothing (`is_bare`) when it is nested too deep
/// to be drawn. Any other mail is left as the sender wrote it, and is not even parsed.
pub(crate) fn shallow(html: &str) -> Cow<'_, str> {
    if divs_deep(html) <= DEEPEST {
        return Cow::Borrowed(html);
    }
    let mut page = Html::parse_document(html);
    let bare: Vec<_> = page
        .tree
        .nodes()
        .filter(|node| is_bare(*node))
        .map(|node| node.id())
        .collect();
    for id in bare {
        let Some(mut div) = page.tree.get_mut(id) else {
            continue;
        };
        while let Some(child) = div.first_child().map(|child| child.id()) {
            div.insert_id_before(child);
        }
        div.detach();
    }
    Cow::Owned(page.html())
}

/// How deep `<div>`s are nested in `html`, counted from its tags alone. One in a comment
/// counts too, which at worst has a mail parsed that needn't be.
fn divs_deep(html: &str) -> usize {
    let bytes = html.as_bytes();
    let (mut depth, mut deepest) = (0usize, 0);
    for (at, _) in html.match_indices('<') {
        let closing = bytes.get(at + 1) == Some(&b'/');
        let tag = &bytes[at + 1 + usize::from(closing)..];
        let is_div = tag.len() > 3
            && tag[..3].eq_ignore_ascii_case(b"div")
            && matches!(tag[3], b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' | b'/' | b'>');
        if is_div && closing {
            depth = depth.saturating_sub(1);
        } else if is_div {
            depth += 1;
            deepest = deepest.max(depth);
        }
    }
    deepest
}

/// A `<div>` with no attributes, in the body or another `<div>`, holding only blocks: they
/// are laid out the same without it.
fn is_bare(node: ego_tree::NodeRef<Node>) -> bool {
    node.value()
        .as_element()
        .is_some_and(|e| e.name() == "div" && e.attrs().next().is_none())
        && node
            .parent()
            .and_then(|parent| parent.value().as_element())
            .is_some_and(|e| matches!(e.name(), "div" | "body"))
        && node.has_children()
        && node.children().all(|child| match child.value() {
            Node::Text(text) => text.chars().all(|c| c.is_ascii_whitespace()),
            Node::Element(e) => BLOCKS.contains(&e.name()),
            _ => true,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nested(times: usize, inside: &str) -> String {
        format!(
            "{}{inside}{}",
            "<div>\n".repeat(times),
            "</div>\n".repeat(times)
        )
    }

    /// The most elements around any text of the page.
    fn depth(html: &str) -> usize {
        Html::parse_document(html)
            .tree
            .nodes()
            .filter(|node| node.value().is_text())
            .map(|node| node.ancestors().count())
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn text_nested_too_deep_is_brought_up_in_order() {
        let html = nested(750, "<p>Thank you!</p>\n<p>Linda</p>") + "<p>From: Ada</p>";
        assert!(depth(&html) > 750);
        let page = shallow(&html);
        assert!(depth(&page) < 10, "{}", depth(&page));
        let at = |text| page.find(text).unwrap();
        assert!(at("Thank you!") < at("Linda") && at("Linda") < at("From: Ada"));
    }

    #[test]
    fn text_after_each_level_stays_in_order() {
        // Each reply's own text beside the block that holds the ones before it.
        let html = "<div>".repeat(600) + "<p>first</p>" + &"<p>next</p></div>".repeat(600);
        let page = shallow(&html);
        assert!(depth(&page) < 10);
        assert_eq!(page.matches("<p>next</p>").count(), 600);
        assert!(page.find("first") < page.find("next"));
    }

    #[test]
    fn a_div_that_does_something_stays() {
        let inside = "<div style=\"color:red\"><p>a</p></div><div>b</div><div>c <p>d</p></div>";
        assert!(shallow(&nested(750, inside)).contains(inside));
    }

    #[test]
    fn other_mail_is_left_as_it_was_written() {
        for html in [
            nested(50, "<P>Hi</P>"),
            "<DIV><p>Hi</p></DIV>".repeat(1000),
            "<divider>".repeat(1000),
            "a < b <".into(),
            "<div".into(),
        ] {
            assert!(matches!(shallow(&html), Cow::Borrowed(same) if same == html));
        }
    }
}
