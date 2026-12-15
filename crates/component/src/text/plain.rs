//! Plain-text fallbacks used when the `rich-text` feature is disabled.

use gpui::{AnyElement, IntoElement, Rems, SharedString};

/// Either a plain string or a rich text view. Without `rich-text` only plain
/// strings are available.
#[derive(Clone)]
pub enum Text {
    String(SharedString),
}

impl IntoElement for Text {
    type Element = AnyElement;

    fn into_element(self) -> Self::Element {
        match self {
            Self::String(value) => value.into_any_element(),
        }
    }
}

impl From<SharedString> for Text {
    fn from(value: SharedString) -> Self {
        Self::String(value)
    }
}

impl From<String> for Text {
    fn from(value: String) -> Self {
        Self::String(value.into())
    }
}

impl From<&str> for Text {
    fn from(value: &str) -> Self {
        Self::String(value.to_string().into())
    }
}

impl Text {
    /// Kept for source compatibility; rich-text styling is unavailable.
    pub fn style(self, _: TextViewStyle) -> Self {
        self
    }

    pub(crate) fn get_text(&self, _cx: &gpui::App) -> SharedString {
        match self {
            Self::String(value) => value.clone(),
        }
    }
}

/// Rich-text style placeholder so callers compiling against the plain-text
/// feature keep building without pulling the Markdown/HTML parsers.
#[derive(Default, Clone)]
pub struct TextViewStyle;

impl TextViewStyle {
    pub fn paragraph_gap(self, _: Rems) -> Self {
        self
    }
}

/// No rich-text defaults are installed in plain-text builds.
pub(crate) fn install_text_view_defaults(_: &crate::Theme, _: &mut gpui::App) {}
