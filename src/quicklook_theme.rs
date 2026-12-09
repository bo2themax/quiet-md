//! Finder's Quick Look draws Quiet's files in the document theme chosen here (外观): the
//! extension (crates/quicklook) can't read the library's themes or the preferences, so the
//! app writes the theme's values (`html::quicklook_vars`) to `quicklook.css` in its data
//! folder whenever the theme, 文档字体 or 正文字号 changes (`themes::generation`), and the
//! extension lays them over its own look. A scripted run (`QUIET_MD_HOME`) writes into its
//! scratch data folder, so it never changes the previews of the installed app.
use std::sync::atomic::{AtomicU64, Ordering};

/// What crates/quicklook reads (`THEME_FILE` there).
const FILE: &str = "quicklook.css";

static WRITTEN: AtomicU64 = AtomicU64::new(u64::MAX);

/// Brings `quicklook.css` up to the theme drawn now; costs one load while nothing changed.
pub fn sync() {
    let generation = crate::themes::generation();
    if WRITTEN.swap(generation, Ordering::Relaxed) == generation { return }
    let css = crate::html::quicklook_vars(crate::themes::active());
    let dir = fdl_core::store::local_data_dir();
    let path = dir.join(FILE);
    if std::fs::read_to_string(&path).is_ok_and(|now| now == css) { return }
    // Whole or not at all: the extension may read it meanwhile.
    let tmp = dir.join(format!(".{FILE}.{}", std::process::id()));
    let written = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&tmp, &css)).and_then(|_| std::fs::rename(&tmp, &path));
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        eprintln!("quicklook theme: {e}");
    }
}
