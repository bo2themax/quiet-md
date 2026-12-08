//! Quiet as the app a Markdown file opens in when double-clicked (设置 › 通用 › 默认 Markdown 应用).
//! macOS: the bundle says it edits Markdown (`CFBundleDocumentTypes`, scripts/release.sh), which
//! only puts it under 打开方式. The system asks the person before it changes a default (a
//! panel of its own, macOS 27), so `ask` starts that question and `state` tells its answer.
use objc::runtime::{BOOL, NO, Object};
use objc::{class, msg_send, sel, sel_impl};
use std::cell::Cell;
use std::time::{Duration, Instant};

// UTType
#[link(name = "UniformTypeIdentifiers", kind = "framework")]
unsafe extern "C" {}

/// Every Markdown extension the system knows (.md, .markdown, .mdown …) is this one type.
unsafe fn markdown() -> *mut Object {
    unsafe {
        let id: *mut Object = msg_send![class!(NSString), stringWithUTF8String: c"net.daringfireball.markdown".as_ptr()];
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

fn read() -> Option<bool> {
    unsafe {
        let (app, kind) = (bundle(), markdown());
        if app.is_null() || kind.is_null() { return None }
        let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
        let now: *mut Object = msg_send![workspace, URLForApplicationToOpenContentType: kind];
        if now.is_null() { return Some(false) }
        let path = |url: *mut Object| -> *mut Object { let real: *mut Object = msg_send![url, URLByResolvingSymlinksInPath]; msg_send![real, path] };
        let same: BOOL = msg_send![path(now), isEqualToString: path(app)];
        Some(same != NO)
    }
}

/// Whether Markdown files open in this app by default; None where that can't be (no bundle).
/// The settings page asks on every frame it draws, so an answer is kept for a moment.
pub fn state() -> Option<bool> {
    thread_local! { static LAST: Cell<Option<(Instant, Option<bool>)>> = const { Cell::new(None) }; }
    if let Some((_, state)) = LAST.get().filter(|(at, _)| at.elapsed() < Duration::from_millis(400)) { return state }
    let state = read();
    LAST.set(Some((Instant::now(), state)));
    state
}

/// Asks the system to open Markdown files in this app from now on. It answers later, after
/// asking the person: watch `state`.
pub fn ask() {
    unsafe {
        let (app, kind) = (bundle(), markdown());
        if app.is_null() || kind.is_null() { return }
        let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
        let none: *mut Object = std::ptr::null_mut();
        let _: () = msg_send![workspace, setDefaultApplicationAtURL: app toOpenContentType: kind completionHandler: none];
    }
}
