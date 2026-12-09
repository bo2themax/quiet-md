//! A file Quiet opens as the page Finder's Quick Look shows (space bar, the preview column):
//! Markdown, a DocxXML document, a 画板 (`.excalidraw`) or a 数据表 (`.sqlite`), read the way
//! the app reads it and written as plain tags (`clip_html`) under a stylesheet in the
//! document's look, light or dark with the system. The look is the document theme chosen in
//! the app: it writes that theme's values to `quicklook.css` in its data folder (src/quicklook_theme.rs),
//! laid over `CSS`, which is the craft look the page has without it. A `.xml` that is not
//! DocxXML shows as its text; another program's database has no page. Code blocks are coloured
//! by the app's lexer (`fdl_core::highlight`) and a Mermaid block is its diagram, drawn by the
//! app's renderer (pele-rs) in the app's colours, light and dark; the page ends in a line
//! naming Quiet. The extension that asks is packaging/macos/quicklook/PreviewProvider.swift; it
//! runs sandboxed, with no network.

use fdl_core::model::*;
use fdl_core::store::DocKind;
use std::cell::Cell;
use std::path::{Path, PathBuf};

/// A longer file is not previewed (Quick Look then shows the file's icon).
const TEXT_LIMIT: u64 = 16 * 1024 * 1024;
/// Pictures are inlined up to this much each and in all: the page is handed over as one piece of data.
const IMAGE_LIMIT: u64 = 10 * 1024 * 1024;
const IMAGES_LIMIT: u64 = 48 * 1024 * 1024;
/// A 数据表's rows shown, each table: the preview is a glance, not the whole file.
const ROWS_LIMIT: usize = 500;
/// The theme's values the app writes (`THEME_FILE` in its data folder): one `:root` of the
/// variables below, and its dark twin. Anything longer is not one.
pub const THEME_FILE: &str = "quicklook.css";
const THEME_LIMIT: u64 = 64 * 1024;
/// A diagram is laid out for the text column (`body`'s 820 less its padding), in the app's label size.
const COLUMN: f64 = 740.;
const DIAGRAM_SIZE: f64 = 14.;
/// The fonts a diagram names: the system's, as the web view finds them and `measure` measures them.
const DIAGRAM_FONT: &str = "-apple-system, system-ui, \"PingFang SC\", sans-serif";
const DIAGRAM_MONO: &str = "Menlo, \"PingFang SC\", monospace";

/// The page's look: craft's colours and sizes (`CSS` in src/html.rs), the dark ones that look in
/// the dark (`theme::adapt`), read off the app. Every value a theme sets is a variable, which
/// the app's `quicklook.css` overrides (src/html.rs, `quicklook_vars`).
const CSS: &str = r#"
:root { color-scheme: light dark; --text: #1f2225; --page: #fff; --muted: #737477; --line: rgba(0,0,0,0.09); --soft: #f8f8f8; --soft-line: #e2e3e3; --pre: #fbfbfb; --pre-line: #eaebeb; --pre-text: #4c4d50; --code: #f8f8f8; --code-line: #e2e3e3; --code-text: inherit; --th: #f8f8f8; --link: #0f5492; --quote: rgba(31,34,37,0.82); --quote-text: inherit; --marker: inherit; --strong: inherit;
  --font: -apple-system, "SF Pro Text", "PingFang SC", sans-serif; --mono: ui-monospace, "SF Mono", Menlo, monospace; --size: 15px; --lh: 22px; --gap: 13px; --pre-size: 13px; --pre-lh: 20px; --table-size: 14px; --table-lh: 20px;
  --title-size: 21px; --title-lh: 27px; --title-weight: 700; --h1-size: 21px; --h1-lh: 27px; --h1-weight: 700; --h1-mt: 48px; --h1-mb: 16px; --h2-size: 19px; --h2-lh: 25px; --h2-weight: 700; --h2-mt: 36px; --h2-mb: 16px;
  --h3-size: 18px; --h3-lh: 24px; --h3-weight: 600; --h3-mt: 28px; --h3-mb: 12px; --h4-size: 16px; --h4-lh: 25px; --h4-weight: 600; --h4-mt: 16px; --h4-mb: 16px; --h5-size: 15px; --h5-weight: 600;
  /* code blocks' colours and a diagram's, as the app writes them for craft (src/html.rs, `quicklook_vars`) */
  --syn-comment:#8d9096;--syn-keyword:#b2565c;--syn-tag:#b2565c;--syn-literal:#9759b3;--syn-number:#9759b3;--syn-string:#89713a;--syn-type:#3878b1;--syn-attr:#3878b1;--syn-function:#5f7e43;--mm-bg:#fbfbfb;--mm-fg:#1f2225;--mm-muted:#737477;--mm-line:#737477;--mm-surface:#ecf2fb;--mm-surface-alt:#f7f7f7;--mm-border:#9bc0f9;--mm-accent:#3a85f7;--mm-critical:#e7000b;--mm-s1:#5f93de;--mm-f1:#bedbff;--mm-s2:#52c99c;--mm-f2:#a4f4cf;--mm-s3:#ffb454;--mm-f3:#ffd6a8;--mm-s4:#9a6bff;--mm-f4:#ddd6ff;--mm-s5:#f7677a;--mm-f5:#ffc9c9;--mm-s6:#fcd743;--mm-f6:#fff085;--mm-s7:#737477;--mm-f7:#b7b8b9;--mm-s8:#59aebd;--mm-f8:#b1e8e7; }
@media (prefers-color-scheme: dark) { :root { --text: #dcdddd; --page: #1c1c1e; --muted: #8e8f92; --line: rgba(255,255,255,0.12); --soft: #262628; --soft-line: #343436; --pre: #262628; --pre-line: #343436; --pre-text: #c4c5c7; --code: #262628; --code-line: #343436; --th: #262628; --link: #6cb1f5; --quote: rgba(220,221,221,0.82);
  --syn-comment:#6d7076;--syn-keyword:#c4666b;--syn-tag:#c4666b;--syn-literal:#a668c3;--syn-number:#a668c3;--syn-string:#9d854e;--syn-type:#4c8cc6;--syn-attr:#4c8cc6;--syn-function:#749458;--mm-bg:#1f1f1f;--mm-fg:#dee2e6;--mm-muted:#a1a1a1;--mm-line:#a1a1a1;--mm-surface:#212731;--mm-surface-alt:#222222;--mm-border:#2d528b;--mm-accent:#3a85f7;--mm-critical:#f5231f;--mm-s1:#3563ad;--mm-f1:#2d4563;--mm-s2:#269b70;--mm-f2:#499877;--mm-s3:#bb7315;--mm-f3:#775429;--mm-s4:#5a45ac;--mm-f4:#3f3859;--mm-s5:#ad2935;--mm-f5:#64393a;--mm-s6:#ebc531;--mm-f6:#ddce62;--mm-s7:#a1a1a1;--mm-f7:#606060;--mm-s8:#2d7f8e;--mm-f8:#3b6f6d; } }
* { box-sizing: border-box; }
html { background: var(--page); }
body { margin: 0 auto; padding: 28px 40px 74px; max-width: 820px; color: var(--text); font: var(--size)/var(--lh) var(--font); word-wrap: break-word; -webkit-text-size-adjust: 100%; }
p, ul, ol, blockquote, pre, table { margin: var(--gap) 0; }
h1, h2, h3, h4, h5, h6 { font-weight: var(--h5-weight); }
h1.title { font-size: var(--title-size); line-height: var(--title-lh); font-weight: var(--title-weight); margin: 0 0 16px; padding-bottom: 16px; border-bottom: 1px solid var(--line); }
h1 { font-size: var(--h1-size); line-height: var(--h1-lh); font-weight: var(--h1-weight); margin: var(--h1-mt) 0 var(--h1-mb); }
h2 { font-size: var(--h2-size); line-height: var(--h2-lh); font-weight: var(--h2-weight); margin: var(--h2-mt) 0 var(--h2-mb); }
h3 { font-size: var(--h3-size); line-height: var(--h3-lh); font-weight: var(--h3-weight); margin: var(--h3-mt) 0 var(--h3-mb); }
h4 { font-size: var(--h4-size); line-height: var(--h4-lh); font-weight: var(--h4-weight); margin: var(--h4-mt) 0 var(--h4-mb); }
h5, h6 { font-size: var(--h5-size); margin: var(--gap) 0; }
body > :first-child { margin-top: 0; }
ul, ol { padding-left: 25px; }
li { margin: 6px 0; }
li::marker { color: var(--marker); }
li > ul, li > ol { margin: 6px 0; }
li:has(> input[type=checkbox]) { list-style: none; margin-left: -21px; }
li > input[type=checkbox] { margin: 0 4px 0 0; vertical-align: -1px; }
b, strong { color: var(--strong); }
blockquote { margin-left: 0; margin-right: 0; padding-left: 12px; border-left: 4px solid var(--quote); color: var(--quote-text); }
blockquote > :first-child { margin-top: 0; } blockquote > :last-child { margin-bottom: 0; }
pre { padding: 12px 16px; background: var(--pre); border: 1px solid var(--pre-line); border-radius: 6px; color: var(--pre-text); font: var(--pre-size)/var(--pre-lh) var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; }
code { font-family: var(--mono); font-size: 0.875em; background: var(--code); border: 1px solid var(--code-line); border-radius: 3px; padding: 0 3.5px; color: var(--code-text); }
pre code { font-size: inherit; background: none; border: none; padding: 0; color: inherit; }
pre.front, pre.source { color: var(--muted); margin-top: 0; }
pre.source { background: none; border: none; padding: 0; }
hr { border: none; height: 1px; margin: 16px 0; background: var(--line); }
img { max-width: 100%; height: auto; vertical-align: top; border-radius: 5px; }
table { border: none; border-collapse: collapse; max-width: 100%; }
/* width: a Markdown table's columns carry the editor's starting width, not one somebody set */
td, th { width: auto; border: 1px solid var(--line); padding: 9px 10px; font-size: var(--table-size); line-height: var(--table-lh); vertical-align: top; text-align: left; }
td > :first-child, th > :first-child { margin-top: 0; } td > :last-child, th > :last-child { margin-bottom: 0; }
th { background: var(--th); font-weight: 600; }
caption { margin-bottom: 6px; font-size: 13px; color: var(--muted); }
a { color: var(--link); text-underline-offset: 2px; }
.callout-block { margin: 16px 0; border-radius: 4px; color: #1f2225; }
.callout-block > :first-child { margin-top: 0; } .callout-block > :last-child { margin-bottom: 0; }
.more { color: var(--muted); font-size: 13px; }
.tk-comment { color: var(--syn-comment); font-style: italic; } .tk-keyword { color: var(--syn-keyword); } .tk-tag { color: var(--syn-tag); } .tk-literal { color: var(--syn-literal); } .tk-number { color: var(--syn-number); }
.tk-string { color: var(--syn-string); } .tk-type { color: var(--syn-type); } .tk-attr { color: var(--syn-attr); } .tk-function { color: var(--syn-function); }
.diagram { padding: 12px 16px; background: var(--mm-bg); border: 1px solid var(--pre-line); border-radius: 6px; text-align: center; }
.diagram img { border-radius: 0; }
/* whose page this is: one line that stays at the foot of the preview */
footer { position: fixed; left: 0; right: 0; bottom: 0; padding: 5px 16px 6px; text-align: center; font: 500 11px/15px var(--font); letter-spacing: 0.02em; color: var(--muted); color: color-mix(in srgb, var(--text) 50%, transparent); background: var(--page); background: color-mix(in srgb, var(--page) 82%, transparent); -webkit-backdrop-filter: blur(14px); border-top: 1px solid var(--line); }
"#;

fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

/// The library a file is in: the nearest folder above it holding `.quiet` (a document's
/// pictures and 数据表 are named from there), else the file's own folder.
fn library_of(file: &Path) -> Option<PathBuf> {
    let dir = file.parent()?;
    Some(dir.ancestors().find(|d| d.join(".quiet").is_dir()).unwrap_or(dir).to_path_buf())
}

/// What the page can't read for itself, made part of it: pictures (`inline_images`), a
/// 画板 as its SVG, a 数据表 named by its full path (`clip_html` lays out its grid).
fn settle(blocks: &mut [Block], root: Option<&Path>, left: &mut u64) {
    use base64::Engine;
    for b in blocks {
        settle(&mut b.children, root, left);
        match &mut b.kind {
            BlockKind::Table(t) => for cell in t.rows.iter_mut().flatten() { settle(&mut cell.blocks, root, left); },
            BlockKind::Board(bd) => {
                let svg = bd.svg_in(root.unwrap_or(Path::new("/nonexistent")));
                let src = format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(svg));
                b.kind = BlockKind::Image { src_kind: "src".into(), src, width: None, height: None, caption: None, crop: None };
            }
            BlockKind::DataTable(t) => if let Some(r) = root && !Path::new(&t.src).is_absolute() { t.src = r.join(&t.src).to_string_lossy().into_owned(); },
            _ => {}
        }
        inline_image(b, root, left);
    }
}

/// A picture beside the file (or in its library) as a data URI: the preview's web view reads no
/// files. What isn't a picture, or is past the limits, is left out by `clip_html` (it sits in
/// no library folder).
fn inline_image(b: &mut Block, root: Option<&Path>, left: &mut u64) {
    use base64::Engine;
    let BlockKind::Image { src, .. } = &mut b.kind else { return };
    if src.contains("://") || src.starts_with("data:") { return }
    let path = match root { Some(r) if !Path::new(src.as_str()).is_absolute() => r.join(src.as_str()), _ => PathBuf::from(src.as_str()) };
    let Ok(bytes) = fdl_core::store::read_bounded(&path, IMAGE_LIMIT.min(*left)) else { return };
    let Some(mime) = fdl_core::data_images::image_mime(&bytes) else { return };
    *left -= bytes.len() as u64;
    *src = format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes));
}

/// The value of `--name` in the page's sheets, the app's `theme` over `CSS`, as the page reads it
/// on a light or a dark system: what is drawn before the web view (a diagram) takes it here.
fn var<'a>(theme: &'a str, dark: bool, name: &str) -> Option<&'a str> {
    let key = format!("--{name}:");
    let find = |part: &'a str| { let v = &part[part.rfind(&key)? + key.len()..]; Some(v[..v.find([';', '}'])?].trim()) };
    [theme, CSS].into_iter().find_map(|sheet| {
        let (light, night) = sheet.split_once("@media").unwrap_or((sheet, ""));
        dark.then(|| find(&night[..night.find("} }").or(night.rfind('}')).unwrap_or(0)])).flatten().or_else(|| find(light))
    })
}

/// A colour from the sheets as it goes into a diagram's configuration: nothing that could end a string.
fn colour(v: &str) -> &str { if v.chars().all(|c| c.is_ascii_alphanumeric() || "#%.,()- ".contains(c)) { v } else { "" } }

/// The width of `text` in the system's font, as the web view will draw it.
struct Measurer;

impl pele_rs::TextMeasurer for Measurer {
    fn width(&self, text: &str, size: f64, style: pele_rs::Style) -> f64 {
        use pele_rs::Style as S;
        // (sub- and superscripts are drawn `smaller`, as pele's own measurer takes them)
        let drawn = if style.has(S::SUB | S::SUP) { size / 1.2 } else { size };
        measure::width(text, drawn, style.has(S::BOLD), style.has(S::ITALIC), style.has(S::MONO)).unwrap_or_else(|| pele_rs::MetricsMeasurer.width(text, size, style))
    }
}

/// CoreText, which the web view draws with: the system font is a name only it knows.
#[cfg(target_os = "macos")]
mod measure {
    use std::ffi::c_void;
    type Ref = *const c_void;
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFTypeDictionaryKeyCallBacks: c_void;
        static kCFTypeDictionaryValueCallBacks: c_void;
        fn CFStringCreateWithBytes(alloc: Ref, bytes: *const u8, len: isize, encoding: u32, external: u8) -> Ref;
        fn CFDictionaryCreate(alloc: Ref, keys: *const Ref, values: *const Ref, n: isize, key_calls: *const c_void, value_calls: *const c_void) -> Ref;
        fn CFAttributedStringCreate(alloc: Ref, string: Ref, attributes: Ref) -> Ref;
        fn CFRelease(r: Ref);
    }
    #[link(name = "CoreText", kind = "framework")]
    unsafe extern "C" {
        static kCTFontAttributeName: Ref;
        fn CTFontCreateUIFontForLanguage(ui: u32, size: f64, language: Ref) -> Ref;
        fn CTFontCreateWithName(name: Ref, size: f64, matrix: *const c_void) -> Ref;
        fn CTFontCreateCopyWithSymbolicTraits(font: Ref, size: f64, matrix: *const c_void, value: u32, mask: u32) -> Ref;
        fn CTLineCreateWithAttributedString(string: Ref) -> Ref;
        fn CTLineGetTypographicBounds(line: Ref, ascent: *mut f64, descent: *mut f64, leading: *mut f64) -> f64;
    }
    const UTF8: u32 = 0x0800_0100;
    /// kCTFontUIFontSystem, kCTFontUIFontEmphasizedSystem; kCTFontItalicTrait, kCTFontBoldTrait
    const SYSTEM: u32 = 2;
    const EMPHASIZED: u32 = 3;
    const ITALIC: u32 = 1;
    const BOLD: u32 = 2;

    fn string(s: &str) -> Option<Ref> {
        let r = unsafe { CFStringCreateWithBytes(std::ptr::null(), s.as_ptr(), s.len() as isize, UTF8, 0) };
        (!r.is_null()).then_some(r)
    }

    pub fn width(text: &str, size: f64, bold: bool, italic: bool, mono: bool) -> Option<f64> {
        if text.is_empty() { return Some(0.) }
        unsafe {
            let mut font = if mono {
                let name = string("Menlo")?;
                let f = CTFontCreateWithName(name, size, std::ptr::null());
                CFRelease(name);
                f
            } else {
                CTFontCreateUIFontForLanguage(if bold { EMPHASIZED } else { SYSTEM }, size, std::ptr::null())
            };
            if font.is_null() { return None }
            let traits = if italic { ITALIC } else { 0 } | if bold && mono { BOLD } else { 0 };
            if traits != 0 {
                let styled = CTFontCreateCopyWithSymbolicTraits(font, 0., std::ptr::null(), traits, traits);
                if !styled.is_null() { CFRelease(font); font = styled; }
            }
            let Some(s) = string(text) else { CFRelease(font); return None };
            let attributes = CFDictionaryCreate(std::ptr::null(), &kCTFontAttributeName, &font, 1, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
            let attributed = CFAttributedStringCreate(std::ptr::null(), s, attributes);
            let line = CTLineCreateWithAttributedString(attributed);
            let w = CTLineGetTypographicBounds(line, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            for r in [line, attributed, attributes, s, font] { CFRelease(r); }
            w.is_finite().then_some(w)
        }
    }
}
#[cfg(not(target_os = "macos"))]
mod measure {
    pub fn width(_: &str, _: f64, _: bool, _: bool, _: bool) -> Option<f64> { None }
}

/// A Mermaid block's `source` as its diagram, the way the app draws it (src/mermaid.rs): one
/// picture for a light system and one for a dark, in the colours the app wrote. None when it
/// doesn't draw (the block then shows its code) or the page's pictures are past `left`.
fn diagram(source: &str, theme: &str, left: &Cell<u64>) -> Option<String> {
    use base64::Engine;
    let config = pele_rs::RenderOptions::default();
    let today = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0., |d| (d.as_secs() / 86_400 * 86_400_000) as f64);
    let one = |dark: bool| -> Option<(String, f64, f64)> {
        let v = |name: &str| var(theme, dark, &format!("mm-{name}")).map(colour).unwrap_or_default().to_string();
        let (lines, fills): ([String; 8], [String; 8]) = (std::array::from_fn(|i| v(&format!("s{}", i + 1))), std::array::from_fn(|i| v(&format!("f{}", i + 1))));
        // The fills once more as Mermaid's theme variables, as in the app (`series_config`).
        let vars: Vec<String> = fills.iter().zip(&lines).enumerate().map(|(i, (f, l))| format!("\"pie{}\":\"{f}\",\"git{i}\":\"{l}\",\"cScale{i}\":\"{f}\"", i + 1)).collect();
        let mut options = pele_rs::RenderOptions {
            font_family: Some(DIAGRAM_FONT.into()),
            font_family_mono: Some(DIAGRAM_MONO.into()),
            font_size: Some(DIAGRAM_SIZE),
            max_width: Some(COLUMN),
            links: false,
            images: false,
            now: Some(today),
            config: Some(format!("{{\"themeVariables\":{{{},\"xyChart\":{{\"plotColorPalette\":\"{}\"}}}}}}", vars.join(","), lines.join(","))),
            palette: Some(pele_rs::Palette { bg: v("bg"), fg: v("fg"), muted: v("muted"), line: v("line"), surface: v("surface"), surface_alt: v("surface-alt"), border: v("border"), accent: v("accent"), critical: v("critical"), series: lines }),
            measurer: Some(Box::new(pele_rs::CachingMeasurer::new(Measurer, 4096))),
            ..Default::default()
        };
        let parsed = pele_rs::parse(source, &pele_rs::ParseOptions { limits: config.limits, config: options.config.clone() }).ok()?;
        let mut r = parsed.render(&options).ok()?;
        // As in the app: what runs across and would shrink under 80 % runs down.
        if r.width > 1.25 * COLUMN && matches!(parsed.kind(), pele_rs::DiagramKind::Flowchart | pele_rs::DiagramKind::Class | pele_rs::DiagramKind::GitGraph) {
            options.direction_breakpoint = Some(f64::MAX);
            if let Ok(down) = parsed.render(&options) && down.width < r.width { r = down; }
        }
        (r.width.is_finite() && r.height.is_finite() && r.width > 0. && r.height > 0.).then_some((r.svg, r.width, r.height))
    };
    let ((light, w, h), (dark, ..)) = (one(false)?, one(true)?);
    let size = (light.len() + dark.len()) as u64 * 4 / 3;
    left.set(left.get().checked_sub(size)?);
    let uri = |svg: String| format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(svg));
    Some(format!("<p class=\"diagram\"><picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"{}\"><img src=\"{}\" width=\"{}\" height=\"{}\"></picture></p>", uri(dark), uri(light), w.round(), h.round()))
}

/// A code block's text with what the app colours in a `<span>` of that kind (`.tk-*`).
fn code(lang: &str, text: &str) -> String {
    use fdl_core::highlight::Tok;
    let (mut out, mut at) = (String::new(), 0);
    for (r, t) in fdl_core::highlight::tokens(lang, text) {
        if r.start < at || r.end > text.len() { continue }
        let kind = match t { Tok::Comment => "comment", Tok::Keyword => "keyword", Tok::Tag => "tag", Tok::Literal => "literal", Tok::Number => "number", Tok::String => "string", Tok::Type => "type", Tok::Attr => "attr", Tok::BuiltIn | Tok::Title => "function" };
        out += &format!("{}<span class=\"tk-{kind}\">{}</span>", esc(&text[at..r.start]), esc(&text[r.clone()]));
        at = r.end;
    }
    out + &esc(&text[at..])
}

/// The blocks the page draws itself (`clip_html::Over`): a code block coloured, a Mermaid one
/// as its diagram unless it is switched to its code.
fn own(b: &Block, theme: &str, left: &Cell<u64>) -> Option<String> {
    let BlockKind::Code { lang, show_code, .. } = &b.kind else { return None };
    if lang == "Mermaid" && !show_code && let Some(d) = diagram(&b.text.text, theme, left) { return Some(d) }
    let class = if lang.eq_ignore_ascii_case("plain text") { String::new() } else { format!(" class=\"language-{}\"", esc(&lang.to_lowercase().replace(' ', "")).replace('"', "&quot;")) };
    Some(format!("<pre><code{class}>{}</code></pre>", code(lang, &b.text.text)))
}

/// `body` as one self-contained page under `CSS` and then `theme` (the app's values). Scripts
/// never run in it, and a picture on the web is not fetched (the extension has no network).
fn wrap(body: &str, theme: &str) -> String {
    // `</style` can't close the sheet early: the theme file is the app's, but read from disk.
    let theme = theme.replace("</", "<\\/");
    format!("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:\"><style>{CSS}{theme}</style></head><body>{body}<footer>Quiet</footer></body></html>\n")
}

/// Blocks as the page's body. A folder that is not there: nothing counts as a library file, so no `file:` URL is written.
fn body_of(blocks: &mut [Block], root: Option<&Path>, theme: &str) -> String {
    let mut left = IMAGES_LIMIT;
    settle(blocks, root, &mut left);
    let left = Cell::new(left);
    fdl_core::clip_html::blocks_to_html_with(blocks, Path::new("/nonexistent"), &|b| own(b, theme, &left))
}

/// The Markdown `text` of a file in folder `base`, as the page's body.
fn markdown_body(text: &str, base: Option<&Path>, theme: &str) -> String {
    let mut doc = fdl_core::markdown::parse_file(text, "", base);
    let front = doc.props.as_deref().map(str::trim).filter(|f| !f.is_empty()).map(|f| format!("<pre class=\"front\">{}</pre>", esc(f))).unwrap_or_default();
    front + &body_of(&mut doc.blocks, base, theme)
}

/// A `.xml`: DocxXML under its title, anything else as its text.
fn xml_body(text: &str, root: Option<&Path>, theme: &str) -> String {
    match fdl_core::shown::docxml_head(text.as_bytes()).then(|| fdl_core::docxml::parse(text).ok()).flatten() {
        Some(mut doc) => {
            let title = doc.title.text.trim();
            let head = if title.is_empty() { String::new() } else { format!("<h1 class=\"title\">{}</h1>", esc(title)) };
            head + &body_of(&mut doc.blocks, root, theme)
        }
        None => format!("<pre class=\"source\">{}</pre>", esc(text)),
    }
}

/// A 数据表 file: each table's first view as the app lists it, under the table's name when
/// there are several; None for another program's database.
fn table_body(path: &Path) -> Option<String> {
    use fdl_core::table::{csv, query, sqlite, Doc};
    if !sqlite::is_table_file(path) { return None }
    let base = Doc::new(sqlite::load(path).ok()?).base;
    let mut out = String::new();
    for t in &base.tables {
        let Some(v) = t.views.first() else { continue };
        let records = query::run(&base, t, v).records;
        let grid = csv::export(&base, t, v, &records[..records.len().min(ROWS_LIMIT)]);
        if base.tables.len() > 1 { out += &format!("<h3>{}</h3>", esc(&t.name)); }
        out += "<table>";
        for (i, row) in grid.iter().enumerate() {
            out += "<tr>";
            for cell in row { out += &format!("<{0}>{1}</{0}>", if i == 0 { "th" } else { "td" }, esc(cell).replace('\n', "<br>")); }
            out += "</tr>";
        }
        out += "</table>";
        if records.len() > ROWS_LIMIT { out += &format!("<p class=\"more\">+ {}</p>", records.len() - ROWS_LIMIT); }
    }
    Some(out)
}

/// The Markdown `text` of a file in folder `base` as one self-contained page, in the built-in look.
pub fn page(text: &str, base: Option<&Path>) -> String { wrap(&markdown_body(text, base, ""), "") }

/// `page` for the file at `path`, whichever kind of Quiet's it is, in the look `theme` gives
/// (the app's `quicklook.css`, or ""); None when it can't be read or is not Quiet's.
pub fn page_of_in(path: &Path, theme: &str) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let (kind, markdown) = fdl_core::shown::kind_of_name(name)?;
    let text = || fdl_core::store::read_bounded(path, TEXT_LIMIT).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
    let body = match kind {
        DocKind::Doc if markdown => markdown_body(&text()?, path.parent(), theme),
        DocKind::Doc => xml_body(&text()?, library_of(path).as_deref(), theme),
        DocKind::Board => {
            let text = text()?;
            let mut doc = fdl_core::whiteboard::parse_file(&text, "").ok()?;
            body_of(&mut doc.blocks, library_of(path).as_deref(), theme)
        }
        DocKind::Table => table_body(path)?,
    };
    Some(wrap(&body, theme))
}

/// `page_of_in` in the theme the app last wrote (`theme`).
pub fn page_of(path: &Path) -> Option<String> { page_of_in(path, &theme()) }

/// The theme's values the app wrote, in the real home's data folder: inside the sandbox
/// `$HOME` is the extension's container, so the home is the account's.
fn theme() -> String {
    let Some(home) = account_home() else { return String::new() };
    let file = home.join("Library/Application Support/quiet-md").join(THEME_FILE);
    fdl_core::store::read_bounded(&file, THEME_LIMIT).ok().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn account_home() -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    unsafe {
        let pw = libc::getpwuid(libc::getuid());
        if pw.is_null() || (*pw).pw_dir.is_null() { return None }
        Some(PathBuf::from(std::ffi::OsStr::from_bytes(std::ffi::CStr::from_ptr((*pw).pw_dir).to_bytes())))
    }
}
#[cfg(not(target_os = "macos"))]
fn account_home() -> Option<PathBuf> { None }

/// For the extension: the page for the file at the UTF-8 `path` (NUL-terminated), its length
/// in `len`. Null when there is none; otherwise hand it back to `quiet_ql_free`.
///
/// # Safety
/// `path` is a NUL-terminated string and `len` a place for one `usize`, both valid for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn quiet_ql_html(path: *const std::ffi::c_char, len: *mut usize) -> *mut u8 {
    if path.is_null() || len.is_null() { return std::ptr::null_mut() }
    let path = unsafe { std::ffi::CStr::from_ptr(path) }.to_string_lossy().into_owned();
    // A panic must not cross into Swift.
    let Ok(Some(html)) = std::panic::catch_unwind(|| page_of(Path::new(&path))) else { return std::ptr::null_mut() };
    let bytes = html.into_bytes().into_boxed_slice();
    unsafe { *len = bytes.len() };
    Box::into_raw(bytes) as *mut u8
}

/// Frees what `quiet_ql_html` returned.
///
/// # Safety
/// `page` and `len` are one `quiet_ql_html` result, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn quiet_ql_free(page: *mut u8, len: usize) {
    if !page.is_null() { drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(page, len)) }); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_markdown_file_becomes_a_page() {
        let h = page("---\ntags: [a]\n---\n# Title\n\nSome **bold** and `code`.\n\n- [x] done\n- [ ] open\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n```rust\nfn main() {}\n```\n\n<script>alert(1)</script>\n", None);
        for part in ["<pre class=\"front\">tags: [a]</pre>", "<h1>Title</h1>", "<b>bold</b>", "<code>code</code>", "type=\"checkbox\" disabled checked", "<th width", "<pre><code class=\"language-rust\"><span class=\"tk-keyword\">fn</span> <span class=\"tk-function\">main</span>() {}</code></pre>", "default-src 'none'", "<footer>Quiet</footer></body>"] {
            assert!(h.contains(part), "{part} is missing from {h}");
        }
        assert!(!h.contains("<script"), "{h}");
    }

    #[test]
    fn pictures_beside_the_file_are_inlined_and_other_files_never_are() {
        let dir = std::env::temp_dir().join(format!("quiet-quicklook-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("img")).unwrap();
        // a 1×1 PNG
        let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, b'I', b'H', b'D', b'R', 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89];
        std::fs::write(dir.join("img/a.png"), png).unwrap();
        std::fs::write(dir.join("secret.txt"), "not a picture").unwrap();
        std::fs::write(dir.join("page.md"), "![a](img/a.png)\n\n![s](secret.txt)\n\n![w](https://example.com/w.png)\n").unwrap();
        let h = page_of(&dir.join("page.md")).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(h.contains("<img src=\"data:image/png;base64,iVBORw0KGgo"), "{h}");
        assert!(!h.contains("secret") && !h.contains("file:"), "{h}");
        assert!(h.contains("https://example.com/w.png"), "{h}");
    }

    /// A Mermaid block is its diagram, once for a light system and once for a dark, in the
    /// colours the app wrote; one switched to its code, or that doesn't draw, is its code.
    #[test]
    fn a_mermaid_block_is_its_diagram() {
        use base64::Engine;
        let svgs = |h: &str| -> Vec<String> {
            h.split("data:image/svg+xml;base64,").skip(1).map(|r| String::from_utf8(base64::engine::general_purpose::STANDARD.decode(&r[..r.find('"').unwrap()]).unwrap()).unwrap()).collect()
        };
        let src = "```mermaid\nflowchart TD\n    A[开始 Start] --> B{Ready?}\n    B -- yes --> C[Ship]\n```\n\n> ```mermaid\n> pie\n>     \"a\": 1\n>     \"b\": 2\n> ```\n";
        let h = page(src, None);
        let s = svgs(&h);
        assert_eq!(s.len(), 4, "{h}");
        assert!(h.contains("<picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"data:image/svg+xml;base64,") && !h.contains("language-mermaid"), "{h}");
        assert!(s[0].contains("开始 Start") && s[0].contains("#1f1f1f") && s[1].contains("#fbfbfb"), "{}", s[0]);
        assert!(s.iter().all(|s| s.starts_with("<svg") && !s.contains("var(")), "{}", s[0]);
        assert!(s[3].contains("#bedbff") && s[2].contains("#2d4563"), "{}", s[3]);
        // the app's theme over the look
        let dir = scratch("diagram");
        std::fs::write(dir.join("a.md"), src).unwrap();
        let h = page_of_in(&dir.join("a.md"), ":root{--mm-bg:#f7f6f3;--mm-fg:\"x\"}\n@media (prefers-color-scheme: dark){:root{--mm-bg:#191919}}\n").unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let s = svgs(&h);
        assert!(s[0].contains("#191919") && s[1].contains("#f7f6f3") && !s[1].contains("\"x\""), "{}", s[1]);

        let h = page("```mermaid\nflowchart TD\n    A[ -->\n```\n", None);
        assert!(h.contains("<pre><code class=\"language-mermaid\">flowchart TD") && !h.contains("<picture>"), "{h}");
    }

    #[test]
    fn values_come_from_the_theme_then_the_look() {
        let theme = ":root{--mm-bg:#111111;--syn-keyword:#222222}\n@media (prefers-color-scheme: dark){:root{--mm-bg:#333333}}\n";
        assert_eq!([var(theme, false, "mm-bg"), var(theme, true, "mm-bg"), var(theme, true, "syn-keyword")], [Some("#111111"), Some("#333333"), Some("#222222")]);
        assert_eq!([var("", false, "mm-fg"), var("", true, "mm-fg"), var("", true, "size"), var("", false, "nothing")], [Some("#1f2225"), Some("#dee2e6"), Some("15px"), None]);
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("quiet-quicklook-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// DocxXML under its title, its pictures named from the library; another `.xml` as its text.
    #[test]
    fn every_kind_quiet_opens_has_a_page() {
        let lib = scratch("kinds");
        std::fs::create_dir_all(lib.join(".quiet")).unwrap();
        std::fs::create_dir_all(lib.join(".assets")).unwrap();
        std::fs::create_dir_all(lib.join("Work")).unwrap();
        let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, b'I', b'H', b'D', b'R', 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89];
        std::fs::write(lib.join(".assets/a.png"), png).unwrap();
        std::fs::write(lib.join("Work/周报.xml"), "<title>周报</title>\n<h1>本周</h1>\n<p>Some <b>bold</b>.</p>\n<img href=\".assets/a.png\"/>\n").unwrap();
        let h = page_of_in(&lib.join("Work/周报.xml"), "").unwrap();
        for part in ["<h1 class=\"title\">周报</h1>", "<h1>本周</h1>", "<b>bold</b>", "data:image/png;base64,"] { assert!(h.contains(part), "{part} is missing from {h}"); }

        std::fs::write(lib.join("pom.xml"), "<?xml version=\"1.0\"?>\n<project><a>&</a></project>\n").unwrap();
        let h = page_of_in(&lib.join("pom.xml"), "").unwrap();
        assert!(h.contains("<pre class=\"source\">&lt;?xml version=\"1.0\"?&gt;\n&lt;project&gt;&lt;a&gt;&amp;&lt;/a&gt;"), "{h}");

        std::fs::write(lib.join("画板.excalidraw"), include_str!("../../core/tests/fixtures/board/all-elements.excalidraw")).unwrap();
        let h = page_of_in(&lib.join("画板.excalidraw"), "").unwrap();
        assert!(h.contains("<img src=\"data:image/svg+xml;base64,"), "{h}");

        fdl_core::table::sqlite::create(&lib.join("任务.sqlite"), &fdl_core::table::sample::demo(1_700_000_000_000)).unwrap();
        let h = page_of_in(&lib.join("任务.sqlite"), "").unwrap();
        assert!(h.contains("<th>任务名称</th>") && h.contains("<td>"), "{h}");
        assert!(!lib.join("任务.sqlite-journal").exists());

        std::fs::write(lib.join("other.sqlite"), "SQLite format 3\0 but not ours").unwrap();
        assert!(page_of_in(&lib.join("other.sqlite"), "").is_none());
        assert!(page_of_in(&lib.join("a.txt"), "").is_none());
        std::fs::remove_dir_all(&lib).unwrap();
    }

    /// The app's theme comes after the built-in look, so its values win; it can't close the sheet.
    #[test]
    fn the_theme_the_app_wrote_is_laid_over_the_look() {
        let dir = scratch("theme");
        std::fs::write(dir.join("a.md"), "# A\n").unwrap();
        let h = page_of_in(&dir.join("a.md"), ":root{--text:#37352f}</style><script>x</script>").unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let (look, theme) = (h.find("--text: #1f2225").unwrap(), h.find("--text:#37352f").unwrap());
        assert!(look < theme, "{h}");
        assert!(!h.contains("</style><script>"), "{h}");
    }

    #[test]
    fn the_page_crosses_to_c_and_back() {
        let path = std::env::temp_dir().join(format!("quiet-quicklook-c-{}.md", std::process::id()));
        std::fs::write(&path, "# 你好\n").unwrap();
        let c = std::ffi::CString::new(path.to_str().unwrap()).unwrap();
        let mut len = 0;
        let p = unsafe { quiet_ql_html(c.as_ptr(), &mut len) };
        std::fs::remove_file(&path).unwrap();
        assert!(!p.is_null());
        assert!(std::str::from_utf8(unsafe { std::slice::from_raw_parts(p, len) }).unwrap().contains("<h1>你好</h1>"));
        unsafe { quiet_ql_free(p, len) };
        assert!(unsafe { quiet_ql_html(c"/nonexistent/x.md".as_ptr(), &mut len) }.is_null());
    }
}
