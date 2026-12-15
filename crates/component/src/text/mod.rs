//! Text helpers. Rich Markdown/HTML text lives behind the default `rich-text` feature.

#[cfg(feature = "rich-text")]
mod compat;
#[cfg(feature = "rich-text")]
mod frontmatter;
#[cfg(feature = "rich-text")]
mod rich;
#[cfg(feature = "rich-text")]
mod style;
#[cfg(all(test, feature = "rich-text"))]
mod window_selection;

#[cfg(feature = "rich-text")]
pub use compat::{
    Text, TextView, TextViewLayoutState, TextViewPlugin, TextViewPrepaintState, html, markdown,
};
#[cfg(feature = "rich-text")]
pub use frontmatter::FrontmatterPlugin;
#[cfg(feature = "rich-text")]
pub use gpui_base::text::{
    CaretAffinity, InlineElement, InlineRenderContext, MarkdownBlockParserFn,
    MarkdownBlockRenderFn, MarkdownExtensions, MarkdownNode, MarkdownParseContext, MarkdownPlugin,
    RangeHighlight, RangeHighlightError, RenderedText, SelectionFormat, SourceHit, TableData,
    TaskToggleEvent, TextViewMotion, TextViewState, markdown_ast,
};
#[cfg(feature = "rich-text")]
pub use style::TextViewStyle;

#[cfg(feature = "rich-text")]
pub(crate) use rich::{base_text_view_style, install_text_view_defaults};
#[cfg(all(feature = "rich-text", any(feature = "tree-sitter", feature = "syntect")))]
pub(crate) use rich::shared_code_block_highlighter;

#[cfg(not(feature = "rich-text"))]
mod plain;
#[cfg(not(feature = "rich-text"))]
pub use plain::*;
