//! What a page carries that no one meant to bring along: edit links, empty anchors, copy buttons, dead citations.
//! Its handlers are asked first, before the marks', the tables' and the dispatcher's.

use htmd::HtmlToMarkdownBuilder;

/// The noise's handlers, asked before every other: what they drop, no one else reads.
pub(super) fn hooked(builder: HtmlToMarkdownBuilder) -> HtmlToMarkdownBuilder {
    builder
}
