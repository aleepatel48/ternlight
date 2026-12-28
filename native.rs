// Linux GTK 3 / WebKitGTK 4.1 ABI. Widgets are owned by their parent.
// All calls and signal handlers run on the GTK main thread.
use std::ffi::{c_char, c_void};
pub type P = *mut c_void;
pub type S = *const c_char;
extern "C" {
    pub fn intent(s: *const u8, n: usize) -> i32;
    pub fn next_tab(index: i32, count: i32, reverse: i32) -> i32;
    pub fn zoom_step(level: i32, direction: i32) -> i32;
    pub fn gtk_init_check(argc: P, argv: P) -> i32;
    pub fn gtk_main();
    pub fn gtk_main_quit();
    pub fn gtk_window_new(kind: i32) -> P;
    pub fn gtk_window_set_default_size(w: P, x: i32, y: i32);
    pub fn gtk_window_set_title(w: P, title: S);
    pub fn gtk_container_add(parent: P, child: P);
    pub fn gtk_container_set_border_width(w: P, n: u32);
    pub fn gtk_box_new(orientation: i32, spacing: i32) -> P;
    pub fn gtk_box_pack_start(b: P, w: P, expand: i32, fill: i32, pad: u32);
    pub fn gtk_button_new_with_label(s: S) -> P;
    pub fn gtk_widget_set_tooltip_text(w: P, s: S);
    pub fn gtk_label_new(s: S) -> P;
    pub fn gtk_label_set_text(w: P, s: S);
    pub fn gtk_label_set_markup(w: P, s: S);
    pub fn gtk_label_set_ellipsize(w: P, mode: i32);
    pub fn gtk_label_set_width_chars(w: P, n: i32);
    pub fn gtk_editable_set_position(w: P, n: i32);
    pub fn gtk_label_set_max_width_chars(w: P, n: i32);
    pub fn gtk_widget_show_all(w: P);
    pub fn gtk_widget_destroy(w: P);
    pub fn gtk_widget_grab_focus(w: P);
    pub fn gtk_widget_get_parent(w: P) -> P;
    pub fn gtk_widget_set_sensitive(w: P, on: i32);
    pub fn gtk_entry_new() -> P;
    pub fn gtk_entry_get_text(w: P) -> S;
    pub fn gtk_entry_set_text(w: P, s: S);
    pub fn gtk_entry_set_placeholder_text(w: P, s: S);
    pub fn gtk_entry_set_progress_fraction(w: P, f: f64);
    pub fn gtk_editable_select_region(w: P, a: i32, b: i32);
    pub fn gtk_notebook_new() -> P;
    pub fn gtk_notebook_set_scrollable(w: P, on: i32);
    pub fn gtk_notebook_append_page(w: P, page: P, label: P) -> i32;
    pub fn gtk_notebook_get_nth_page(w: P, index: i32) -> P;
    pub fn gtk_notebook_set_current_page(w: P, index: i32);
    pub fn gtk_notebook_get_current_page(w: P) -> i32;
    pub fn gtk_notebook_get_n_pages(w: P) -> i32;
    pub fn gtk_notebook_remove_page(w: P, index: i32);
    pub fn gtk_notebook_get_tab_label(w: P, page: P) -> P;
    pub fn g_object_set_data(w: P, key: S, value: P);
    pub fn g_object_get_data(w: P, key: S) -> P;
    pub fn g_object_unref(w: P);
    pub fn g_signal_connect_data(
        w: P,
        name: S,
        callback: *const c_void,
        data: P,
        destroy: P,
        flags: u32,
    ) -> u64;
    pub fn gdk_event_get_keyval(e: P, key: *mut u32) -> i32;
    pub fn gdk_event_get_state(e: P, mods: *mut u32) -> i32;
    pub fn gdk_keyval_to_lower(k: u32) -> u32;
    pub fn g_uri_parse(uri: S, flags: i32, error: P) -> P;
    pub fn g_uri_get_host(uri: P) -> S;
    pub fn g_uri_get_userinfo(uri: P) -> S;
    pub fn g_uri_unref(uri: P);
    pub fn webkit_web_context_new_ephemeral() -> P;
    pub fn webkit_web_context_set_sandbox_enabled(c: P, on: i32);
    pub fn webkit_web_context_get_sandbox_enabled(c: P) -> i32;
    pub fn webkit_web_view_new_with_context(c: P) -> P;
    pub fn webkit_web_view_load_uri(v: P, s: S);
    pub fn webkit_web_view_get_uri(v: P) -> S;
    pub fn webkit_web_view_get_title(v: P) -> S;
    pub fn webkit_web_view_reload(v: P);
    pub fn webkit_web_view_stop_loading(v: P);
    pub fn webkit_web_view_get_estimated_load_progress(v: P) -> f64;
    pub fn webkit_web_view_go_back(v: P);
    pub fn webkit_web_view_go_forward(v: P);
    pub fn webkit_web_view_can_go_back(v: P) -> i32;
    pub fn webkit_web_view_can_go_forward(v: P) -> i32;
    pub fn webkit_web_view_get_zoom_level(v: P) -> f64;
    pub fn webkit_web_view_set_zoom_level(v: P, f: f64);
    pub fn webkit_navigation_policy_decision_get_navigation_action(d: P) -> P;
    pub fn webkit_navigation_action_get_request(a: P) -> P;
    pub fn webkit_uri_request_get_uri(r: P) -> S;
    pub fn webkit_policy_decision_ignore(d: P);
}
