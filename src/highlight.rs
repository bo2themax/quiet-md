//! Code block syntax colouring: the ranges of `fdl_core::highlight`'s lexer,
//! coloured with a light code palette (muted red keywords, olive names,
//! ochre strings, blue types, violet numbers). Unknown languages (and
//! Plain Text) stay uncoloured.

use crate::theme::c;
use gpui::Hsla;
use fdl_core::highlight::Tok;
use std::ops::Range;

/// A coloured range; `true` = italic (comments).
pub type Span = (Range<usize>, Hsla, bool);

/// The theme's `.token.*` colours (the light code palette by default).
fn color(t: Tok) -> Hsla {
    let key = match t {
        Tok::Comment => "syntax.comment",
        Tok::Keyword => "syntax.keyword",
        Tok::Tag => "syntax.tag",
        Tok::Literal => "syntax.literal",
        Tok::Number => "syntax.number",
        Tok::String => "syntax.string",
        Tok::Type => "syntax.type",
        Tok::Attr => "syntax.attr",
        Tok::BuiltIn | Tok::Title => "syntax.function",
    };
    crate::editor_theme::style().color(key).unwrap_or_else(|| c(0x8d9096))
}

pub fn spans(lang: &str, text: &str) -> Vec<Span> {
    fdl_core::highlight::tokens(lang, text).into_iter().map(|(r, t)| (r, color(t), t == Tok::Comment)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(lang: &str, text: &str) -> Vec<(String, u32)> {
        spans(lang, text)
            .into_iter()
            .map(|(r, h, _)| {
                let rgb: gpui::Rgba = h.into();
                let v = ((rgb.r * 255.).round() as u32) << 16 | ((rgb.g * 255.).round() as u32) << 8 | (rgb.b * 255.).round() as u32;
                (text[r].to_string(), v)
            })
            .collect()
    }

    #[test]
    fn rust() {
        let k = kinds("Rust", "fn main() {\n    println!(\"hi\"); // x\n    let n: u8 = 3;\n}");
        assert_eq!(
            k,
            vec![
                ("fn".into(), 0xb2565c),
                ("main".into(), 0x5f7e43),
                ("println!".into(), 0x5f7e43),
                ("\"hi\"".into(), 0x89713a),
                ("// x".into(), 0x8d9096),
                ("let".into(), 0xb2565c),
                ("u8".into(), 0x3878b1),
                ("3".into(), 0x9759b3),
            ]
        );
    }

    #[test]
    fn markup_tags() {
        let k = kinds("HTML", "<a href=\"x\">t</a>");
        assert_eq!(k[0], ("a".into(), 0xb2565c));
        assert_eq!(k[1], ("href".into(), 0x3878b1));
        assert_eq!(k[2], ("\"x\"".into(), 0x89713a));
        assert_eq!(k[3], ("a".into(), 0xb2565c));
    }

    #[test]
    fn python_strings() {
        let k = kinds("Python", "x = f\"a{b}\"\n\"\"\"l1\nl2\"\"\"");
        assert_eq!(k, vec![("f\"a{b}\"".into(), 0x89713a), ("\"\"\"l1\nl2\"\"\"".into(), 0x89713a)]);
    }

    #[test]
    fn plain_is_uncoloured() {
        assert!(spans("Plain Text", "fn main() {}").is_empty());
    }
}
