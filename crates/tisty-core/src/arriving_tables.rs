//! Tables a pasted or imported page holds: spreadsheets, Word, Docs and the web, said as the language's tables.
//! Until a handler is added here, htmd's own reads every `table`.

use htmd::HtmlToMarkdownBuilder;

/// The tables' handlers, asked after the noise's and the marks' and before the dispatcher's.
pub(super) fn hooked(builder: HtmlToMarkdownBuilder) -> HtmlToMarkdownBuilder {
    builder
}
