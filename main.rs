mod native;
use native::*;
use std::ffi::{CStr, CString};
use std::ptr::null_mut;
use std::time::Instant;

unsafe fn text(s: S) -> String {
    if s.is_null() {
        String::new()
    } else {
        CStr::from_ptr(s).to_string_lossy().into_owned()
    }
}
fn web_address(s: &str) -> bool {
    let prefix = s.split_once("://").map(|p| p.0).unwrap_or("");
    if !(prefix.eq_ignore_ascii_case("https") || prefix.eq_ignore_ascii_case("http"))
        || s.contains(['\\', '\0'])
        || s.chars().any(|c| {
            c.is_control()
                || c.is_whitespace()
                || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
    {
        return false;
    }
    let Ok(raw) = CString::new(s) else {
        return false;
    };
    unsafe {
        let uri = g_uri_parse(raw.as_ptr(), 0, null_mut());
        if uri.is_null() {
            return false;
        }
        let host = text(g_uri_get_host(uri));
        let ok = !host.is_empty()
            && !host.contains(['/', '@', '\\', ' '])
            && g_uri_get_userinfo(uri).is_null();
        g_uri_unref(uri);
        ok
    }
}
fn destination(input: &str) -> Option<String> {
    let s = input.trim();
    if s.is_empty() || s.len() > 8192 || s.chars().any(char::is_control) || s.contains('\\') {
        return None;
    }
    if s.contains("://") {
        return web_address(s).then(|| s.to_owned());
    }
    let authority = s.split(['/', '?', '#']).next()?;
    if let Some((name, port)) = authority.split_once(':') {
        if !(name.contains('.') || name == "localhost") || port.parse::<u16>().is_err() {
            return None;
        }
    }
    // Explicit lengths keep the Blood slice borrowed only during this call.
    match unsafe { intent(s.as_ptr(), s.len()) } {
        1 => {
            let url = format!("https://{s}");
            web_address(&url).then_some(url)
        }
        2 if authority == "localhost" || authority.starts_with("localhost:") => {
            let url = format!("https://{s}");
            web_address(&url).then_some(url)
        }
        2 => {
            let mut out = String::from("https://duckduckgo.com/?q=");
            for b in s.bytes() {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    out.push(b as char)
                } else {
                    out.push_str(&format!("%{b:02X}"))
                }
            }
            Some(out)
        }
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_to_https() {
        assert_eq!(
            destination(" example.org/a?b=c ").unwrap(),
            "https://example.org/a?b=c"
        );
    }
    #[test]
    fn explicit_loopback() {
        assert_eq!(
            destination("http://127.0.0.1:8000/").unwrap(),
            "http://127.0.0.1:8000/"
        );
    }
    #[test]
    fn encodes_search() {
        assert_eq!(
            destination("a & café").unwrap(),
            "https://duckduckgo.com/?q=a%20%26%20caf%C3%A9"
        );
    }
    #[test]
    fn rejects_unsafe_input() {
        for s in [
            "",
            "javascript:alert(1)",
            "data:text/html,test",
            "file:///tmp/test",
            "https://a@b.org",
            "me@example.org",
            "a\nb",
            "https://",
            "https://example.com:99999",
            "http://a\\b",
            "https://a.org/\u{202e}",
        ] {
            assert_eq!(destination(s), None, "{s}");
        }
    }
    #[test]
    fn blood_boundaries() {
        unsafe {
            assert_eq!(next_tab(0, 4, 1), 3);
            assert_eq!(zoom_step(100, -1), 90);
            assert_eq!(intent(b"ab".as_ptr(), 2), 2);
        }
    }
}

// This stack-owned state outlives gtk_main. Signals only borrow it immutably.
// GTK owns the widget tree. No callbacks retain Rust references to a closed tab.
struct Ui {
    win: P,
    tabs: P,
    bar: P,
    back: P,
    forward: P,
    status: P,
    context: P,
    started: Instant,
    trace: bool,
}
unsafe fn connect(w: P, name: &CStr, callback: *const std::ffi::c_void, data: P) {
    g_signal_connect_data(w, name.as_ptr(), callback, data, null_mut(), 0);
}
unsafe fn child(page: P, key: &CStr) -> P {
    if page.is_null() {
        null_mut()
    } else {
        g_object_get_data(page, key.as_ptr())
    }
}
unsafe fn view(page: P) -> P {
    child(page, c"view")
}
unsafe fn page(ui: &Ui) -> P {
    gtk_notebook_get_nth_page(ui.tabs, gtk_notebook_get_current_page(ui.tabs))
}
unsafe fn focus(ui: &Ui) {
    gtk_widget_grab_focus(ui.bar);
    gtk_editable_select_region(ui.bar, 0, -1);
}
unsafe fn status(ui: &Ui, s: &CStr) {
    gtk_label_set_text(ui.status, s.as_ptr())
}
unsafe fn sync_bar(ui: &Ui, pg: P) {
    let v = view(pg);
    let mut addr = c"".as_ptr();
    if !v.is_null() {
        let uri = webkit_web_view_get_uri(v);
        if !uri.is_null() {
            addr = uri
        }
    }
    gtk_entry_set_text(ui.bar, addr);
    gtk_editable_set_position(ui.bar, 0);
    gtk_widget_set_sensitive(
        ui.back,
        (!v.is_null() && webkit_web_view_can_go_back(v) != 0) as i32,
    );
    gtk_widget_set_sensitive(
        ui.forward,
        (!v.is_null() && webkit_web_view_can_go_forward(v) != 0) as i32,
    );
    let progress = if v.is_null() {
        0.0
    } else {
        webkit_web_view_get_estimated_load_progress(v)
    };
    gtk_entry_set_progress_fraction(ui.bar, if progress >= 1.0 { 0.0 } else { progress });
    status(
        ui,
        if text(addr).starts_with("http://") {
            c"HTTP · Unencrypted"
        } else {
            c"Temporary session"
        },
    );
}
unsafe extern "C" fn switched(_: P, pg: P, _: u32, data: P) {
    sync_bar(&*(data as *const Ui), pg)
}
unsafe extern "C" fn changed(v: P, _: P, data: P) {
    let ui = &*(data as *const Ui);
    let pg = gtk_widget_get_parent(v);
    if !pg.is_null() && pg == page(ui) {
        sync_bar(ui, pg)
    }
}
unsafe extern "C" fn progress(v: P, _: P, data: P) {
    let ui = &*(data as *const Ui);
    if view(page(ui)) == v {
        let n = webkit_web_view_get_estimated_load_progress(v);
        gtk_entry_set_progress_fraction(ui.bar, if n >= 1.0 { 0.0 } else { n });
    }
}
unsafe extern "C" fn titled(v: P, _: P, data: P) {
    let ui = &*(data as *const Ui);
    let pg = gtk_widget_get_parent(v);
    if pg.is_null() || gtk_widget_get_parent(pg) != ui.tabs {
        return;
    }
    let label = gtk_notebook_get_tab_label(ui.tabs, pg);
    let title = webkit_web_view_get_title(v);
    if !label.is_null() && !title.is_null() {
        let name: String = text(title)
            .chars()
            .filter(|c| !c.is_control())
            .take(96)
            .collect();
        if let Ok(name) = CString::new(name) {
            gtk_label_set_text(label, name.as_ptr())
        }
    }
}
unsafe extern "C" fn policy(_: P, decision: P, kind: i32, _: P) -> i32 {
    // Response decisions belong to WebKit. Block popup windows and non-web navigation.
    if kind == 2 {
        return 0;
    }
    if kind == 0 {
        let action = webkit_navigation_policy_decision_get_navigation_action(decision);
        let req = webkit_navigation_action_get_request(action);
        let uri = text(webkit_uri_request_get_uri(req));
        if uri == "about:blank" || web_address(&uri) {
            return 0;
        }
    }
    webkit_policy_decision_ignore(decision);
    1
}
unsafe extern "C" fn loaded(v: P, event: i32, data: P) {
    let ui = &*(data as *const Ui);
    if event == 3 {
        if ui.trace {
            eprintln!("load_finished_us={}", ui.started.elapsed().as_micros())
        }
        if v == view(page(ui)) {
            gtk_widget_set_sensitive(ui.back, webkit_web_view_can_go_back(v));
            gtk_widget_set_sensitive(ui.forward, webkit_web_view_can_go_forward(v));
            gtk_entry_set_progress_fraction(ui.bar, 0.0);
        }
    }
}
unsafe extern "C" fn failed(v: P, _: i32, _: S, _: P, data: P) -> i32 {
    let ui = &*(data as *const Ui);
    if v == view(page(ui)) {
        status(ui, c"Load failed")
    }
    0
}
unsafe extern "C" fn crashed(v: P, _: i32, data: P) {
    let ui = &*(data as *const Ui);
    if v == view(page(ui)) {
        status(ui, c"Page stopped · Reload")
    }
}
unsafe fn new_tab(ui: &Ui) {
    let pg = gtk_box_new(1, 0);
    let label = gtk_label_new(c"New tab".as_ptr());
    gtk_label_set_ellipsize(label, 3);
    gtk_label_set_max_width_chars(label, 24);
    gtk_label_set_width_chars(label, 17);
    let start = gtk_label_new(null_mut());
    gtk_label_set_markup(start,c"<span size='32000' weight='bold' foreground='#3584e4'>Ternlight</span>\n\nType a web address or search with DuckDuckGo\n\nCtrl+L   Address      Ctrl+T   New tab      Ctrl+W   Close tab".as_ptr());
    g_object_set_data(pg, c"start".as_ptr(), start);
    gtk_box_pack_start(pg, start, 1, 1, 0);
    gtk_widget_show_all(pg);
    let idx = gtk_notebook_append_page(ui.tabs, pg, label);
    gtk_notebook_set_current_page(ui.tabs, idx);
    if ui.trace {
        eprintln!("tab_count={}", gtk_notebook_get_n_pages(ui.tabs))
    }
    focus(ui);
}
unsafe fn navigate(ui: &Ui, input: &str) {
    let Some(url) = destination(input) else {
        status(ui, c"Invalid address");
        return;
    };
    let pg = page(ui);
    let mut v = view(pg);
    if v.is_null() {
        let data = ui as *const Ui as P;
        v = webkit_web_view_new_with_context(ui.context);
        g_object_set_data(pg, c"view".as_ptr(), v);
        gtk_widget_destroy(child(pg, c"start"));
        gtk_box_pack_start(pg, v, 1, 1, 0);
        connect(v, c"notify::uri", changed as _, data);
        connect(v, c"notify::title", titled as _, data);
        connect(v, c"notify::estimated-load-progress", progress as _, data);
        connect(v, c"decide-policy", policy as _, data);
        connect(v, c"load-changed", loaded as _, data);
        connect(v, c"load-failed", failed as _, data);
        connect(v, c"web-process-terminated", crashed as _, data);
        gtk_widget_show_all(v);
        if ui.trace {
            eprintln!("view_created_us={}", ui.started.elapsed().as_micros())
        }
    }
    gtk_widget_grab_focus(v);
    webkit_web_view_load_uri(v, CString::new(url).unwrap().as_ptr());
}
unsafe extern "C" fn submit(_: P, data: P) {
    let ui = &*(data as *const Ui);
    navigate(ui, &text(gtk_entry_get_text(ui.bar)));
}
unsafe fn action(ui: &Ui, cmd: i32) {
    if ui.trace {
        eprintln!(
            "action={cmd} current_tab={} tabs={}",
            gtk_notebook_get_current_page(ui.tabs),
            gtk_notebook_get_n_pages(ui.tabs)
        );
    }
    let v = view(page(ui));
    match cmd {
        1 if !v.is_null() => webkit_web_view_go_back(v),
        2 if !v.is_null() => webkit_web_view_go_forward(v),
        3 if !v.is_null() => webkit_web_view_reload(v),
        4 => new_tab(ui),
        5 => {
            if gtk_notebook_get_n_pages(ui.tabs) == 1 {
                gtk_main_quit()
            } else {
                gtk_notebook_remove_page(ui.tabs, gtk_notebook_get_current_page(ui.tabs))
            }
        }
        6 => focus(ui),
        7 | 8 => gtk_notebook_set_current_page(
            ui.tabs,
            next_tab(
                gtk_notebook_get_current_page(ui.tabs),
                gtk_notebook_get_n_pages(ui.tabs),
                cmd - 7,
            ),
        ),
        9 if !v.is_null() => webkit_web_view_stop_loading(v),
        10..=12 if !v.is_null() => {
            let level = (webkit_web_view_get_zoom_level(v) * 100.0).round() as i32;
            webkit_web_view_set_zoom_level(v, zoom_step(level, cmd - 11) as f64 / 100.0)
        }
        _ => (),
    }
}
unsafe extern "C" fn clicked(button: P, data: P) {
    action(&*(data as *const Ui), child(button, c"command") as i32)
}
unsafe extern "C" fn key(_: P, e: P, data: P) -> i32 {
    let (mut k, mut m) = (0, 0);
    gdk_event_get_keyval(e, &mut k);
    gdk_event_get_state(e, &mut m);
    let k = gdk_keyval_to_lower(k);
    let cmd = match (m & 13, k) {
        (4, 108) => 6,
        (4, 116) => 4,
        (4, 119) => 5,
        (4, 114) | (0, 0xffc2) => 3,
        (8, 0xff51) => 1,
        (8, 0xff53) => 2,
        (4, 0xff09) => 7,
        (5, 0xfe20) | (5, 0xff09) => 8,
        (0, 0xff1b) => 9,
        (4, 45) => 10,
        (4, 48) => 11,
        (4, 61) | (5, 43) | (4, 43) => 12,
        _ => return 0,
    };
    action(&*(data as *const Ui), cmd);
    1
}
unsafe extern "C" fn quit(_: P, _: P) {
    gtk_main_quit()
}
unsafe fn button(row: P, name: &CStr, tip: &CStr, id: usize) -> P {
    let b = gtk_button_new_with_label(name.as_ptr());
    gtk_widget_set_tooltip_text(b, tip.as_ptr());
    g_object_set_data(b, c"command".as_ptr(), id as P);
    gtk_box_pack_start(row, b, 0, 0, 0);
    b
}
fn main() {
    let started = Instant::now();
    let trace = std::env::var_os("TERNLIGHT_TRACE").is_some();
    unsafe {
        if gtk_init_check(null_mut(), null_mut()) == 0 {
            eprintln!("A graphical desktop is required.");
            std::process::exit(1)
        }
        let context = webkit_web_context_new_ephemeral();
        webkit_web_context_set_sandbox_enabled(context, 1);
        if webkit_web_context_get_sandbox_enabled(context) == 0 {
            eprintln!("WebKit sandbox unavailable");
            std::process::exit(1)
        }
        let win = gtk_window_new(0);
        gtk_window_set_default_size(win, 1100, 740);
        gtk_window_set_title(win, c"Ternlight".as_ptr());
        let layout = gtk_box_new(1, 0);
        gtk_container_add(win, layout);
        let row = gtk_box_new(0, 6);
        gtk_container_set_border_width(row, 8);
        gtk_box_pack_start(layout, row, 0, 0, 0);
        let back = button(row, c"←", c"Back (Alt+Left)", 1);
        let forward = button(row, c"→", c"Forward (Alt+Right)", 2);
        let reload = button(row, c"↻", c"Reload (Ctrl+R)", 3);
        let bar = gtk_entry_new();
        gtk_entry_set_placeholder_text(bar, c"Address or DuckDuckGo search".as_ptr());
        gtk_box_pack_start(row, bar, 1, 1, 0);
        let status = gtk_label_new(c"Temporary session".as_ptr());
        gtk_box_pack_start(row, status, 0, 0, 4);
        let add = button(row, c"+", c"New tab (Ctrl+T)", 4);
        let close = button(row, c"×", c"Close tab (Ctrl+W)", 5);
        let tabs = gtk_notebook_new();
        gtk_notebook_set_scrollable(tabs, 1);
        gtk_box_pack_start(layout, tabs, 1, 1, 0);
        let ui = Ui {
            win,
            tabs,
            bar,
            back,
            forward,
            status,
            context,
            started,
            trace,
        };
        let data = &ui as *const Ui as P;
        for b in [back, forward, reload, add, close] {
            connect(b, c"clicked", clicked as _, data)
        }
        connect(win, c"destroy", quit as _, data);
        connect(win, c"key-press-event", key as _, data);
        connect(bar, c"activate", submit as _, data);
        connect(tabs, c"switch-page", switched as _, data);
        new_tab(&ui);
        gtk_widget_show_all(ui.win);
        focus(&ui);
        if trace {
            eprintln!("shell_shown_us={}", started.elapsed().as_micros())
        }
        if let Some(url) = std::env::args_os()
            .nth(1)
            .and_then(|s| s.into_string().ok())
        {
            navigate(&ui, &url)
        }
        gtk_main();
        g_object_unref(context);
    }
}
