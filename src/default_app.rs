//! Quiet as the app a file opens in when double-clicked (设置 › 通用 › 默认应用), one kind at a
//! time: Markdown, DocxXML documents, 画板 or 数据表 (`Kind`). macOS: the bundle says it edits
//! them (`CFBundleDocumentTypes`, scripts/release.sh), which only puts it under 打开方式. The
//! system asks the person before it changes a default (a panel of its own, macOS 27), so `ask`
//! starts that question and `state` tells its answer. `.xml` and `.sqlite` are other programs'
//! too: made the default, every such file opens in Quiet (`local_files::open_paths` says which
//! aren't Quiet's), as the row warns.
use objc::runtime::{BOOL, NO, Object};
use objc::{class, msg_send, sel, sel_impl};
use std::cell::Cell;
use std::time::{Duration, Instant};

// UTType
#[link(name = "UniformTypeIdentifiers", kind = "framework")]
unsafe extern "C" {}

/// A kind of file Quiet can be the default app for, in the row's menu order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Markdown, Doc, Board, Table }

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Markdown, Kind::Doc, Kind::Board, Kind::Table];

    /// The type the system knows the files by. Every Markdown extension (.md, .markdown,
    /// .mdown …) is the one type; the board's and the table's are declared by the bundle
    /// (`UTImportedTypeDeclarations`, scripts/release.sh).
    fn uti(self) -> &'static std::ffi::CStr {
        match self { Kind::Markdown => c"net.daringfireball.markdown", Kind::Doc => c"public.xml", Kind::Board => c"com.excalidraw.excalidraw", Kind::Table => c"org.sqlite.sqlite3" }
    }
}

unsafe fn content_type(kind: Kind) -> *mut Object {
    unsafe {
        let id: *mut Object = msg_send![class!(NSString), stringWithUTF8String: kind.uti().as_ptr()];
        msg_send![class!(UTType), typeWithIdentifier: id]
    }
}

/// The `.app` this runs from; nil for a bare binary (`cargo run`), which the system can't open files with.
unsafe fn bundle() -> *mut Object {
    unsafe {
        let main: *mut Object = msg_send![class!(NSBundle), mainBundle];
        let id: *mut Object = msg_send![main, bundleIdentifier];
        if id.is_null() { return std::ptr::null_mut() }
        msg_send![main, bundleURL]
    }
}

fn read(kind: Kind) -> Option<bool> {
    unsafe {
        let (app, uti) = (bundle(), content_type(kind));
        if app.is_null() || uti.is_null() { return None }
        let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
        let now: *mut Object = msg_send![workspace, URLForApplicationToOpenContentType: uti];
        if now.is_null() { return Some(false) }
        let path = |url: *mut Object| -> *mut Object { let real: *mut Object = msg_send![url, URLByResolvingSymlinksInPath]; msg_send![real, path] };
        let same: BOOL = msg_send![path(now), isEqualToString: path(app)];
        Some(same != NO)
    }
}

/// Whether files of `kind` open in this app by default; None where that can't be (no bundle,
/// or a system that doesn't know the type). The settings page asks on every frame it draws, so
/// an answer is kept for a moment.
pub fn state(kind: Kind) -> Option<bool> {
    thread_local! { static LAST: Cell<Option<(Kind, Instant, Option<bool>)>> = const { Cell::new(None) }; }
    if let Some((_, _, state)) = LAST.get().filter(|(k, at, _)| *k == kind && at.elapsed() < Duration::from_millis(400)) { return state }
    let state = read(kind);
    LAST.set(Some((kind, Instant::now(), state)));
    state
}

/// Asks the system to open files of `kind` in this app from now on. It answers later, after
/// asking the person: watch `state`.
pub fn ask(kind: Kind) {
    unsafe {
        let (app, uti) = (bundle(), content_type(kind));
        if app.is_null() || uti.is_null() { return }
        let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
        let none: *mut Object = std::ptr::null_mut();
        let _: () = msg_send![workspace, setDefaultApplicationAtURL: app toOpenContentType: uti completionHandler: none];
    }
}
