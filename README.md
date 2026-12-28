# Ternlight

A small, keyboard-friendly Linux browser built with Rust, Blood and WebKitGTK.

Open a few blank tabs. Each starts as a native GTK label. Only the first navigation in a tab creates a WebKit view. The start screen makes no search request and loads no remote assets. Loaded tabs keep their views until closed.

**Experimental preview · Linux x86-64 only.** Use test pages while evaluating it. This project has no independent security audit, automatic updates, extension system, password manager, download UI or persistent profile. It is not ready for sensitive browsing.

## Run it

[Download the tested Linux x86-64 build](https://github.com/aleepatel48/ternlight/actions/runs/52326442181/artifacts/18063266847) · [View the passing run](https://github.com/aleepatel48/ternlight/actions/runs/52326442181)

GitHub Actions downloads require sign-in and expire. Rebuild from source if the artifact is unavailable. The [Linux check](https://github.com/aleepatel48/ternlight/actions/workflows/linux.yml) uploads an executable only after the browser smoke test succeeds. For an Ubuntu 22.04 x86-64 desktop with current system updates, install the runtime libraries, extract the artifact and run in the extracted directory.

```sh
sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0
chmod +x ternlight
./ternlight
```

### Build from source

Use Clang 18 (see the workflow for Ubuntu 22.04 installation). Install a recent stable [Rust compiler](https://rustup.rs/) and [Blood](https://blood-lang.org/) 0.0.25. The workflow includes the exact Linux toolchain URL and verified SHA-256. Development used Rust 1.101.0, Clang 19 and Debian 13. The build invokes rustc directly and uses no Cargo dependencies.

```sh
sudo apt install git libwebkit2gtk-4.1-0 libgtk-3-0
git clone https://github.com/aleepatel48/ternlight.git
cd ternlight
BLOOD_CC=clang-18 sh build.sh
./build/ternlight https://example.org
```

Use a normal desktop session as a non-root user. WebKit needs working system sandbox support. If it cannot start, check the distribution's WebKit and bubblewrap packages and system logs. Keep the sandbox enabled.

## Controls

| Task | Shortcut |
| --- | --- |
| Select address | Ctrl+L |
| Open or close tab | Ctrl+T / Ctrl+W |
| Cycle tabs | Ctrl+Tab / Ctrl+Shift+Tab |
| Back or forward | Alt+Left / Alt+Right |
| Reload or stop | Ctrl+R or F5 / Escape |
| Zoom in, out, reset | Ctrl+Plus / Ctrl+Minus / Ctrl+0 |

Enter a dotted host to use HTTPS, or an explicit HTTP or HTTPS URL. Use an explicit URL for intranet names. Plain text is sent to DuckDuckGo on submission. Never paste secrets into the address field. The input classifier is a convenience heuristic.

Tabs share one ephemeral WebKit context per session. Cookies can be shared between tabs. This is not anonymity. Remote servers and network operators can still observe activity. The application asks WebKit to enable its sandbox before creating a view and leaves certificate validation to WebKit. It blocks new-window navigation and rejects non-web address input. Some login flows and links requiring popups will not work.

## How to verify it

```sh
sudo apt install python3 xvfb xauth xdotool dbus-x11
dbus-run-session -- xvfb-run -a python3 smoke.py
TERNLIGHT_TRACE=1 ./build/ternlight
```

The build runs three Blood and five Rust tests. The smoke test serves two loopback pages. JavaScript signals readiness, then simulated keystrokes open and close tabs, switch tabs and reload the selected page. It checks that only two web views were created for three tabs.

### Performance notes

The initial Debian x86-64 release build was 338,480 bytes, excluding GTK, WebKit and other shared libraries. In ten consecutive blank launches under Xvfb, the median time from Rust main to GTK's show request was 115.6 ms (109.4–181.0 ms). Three blank tabs created zero web views. Trace times are cumulative microseconds from main. The load-finished event can also follow a failed navigation.

These measurements exclude dynamic loader startup and do not establish time to visible paint, total memory consumption or website performance. No competing browser was benchmarked. For comparisons, use identical hardware, runtime versions, profiles, cache state and workloads. Include all child processes when reporting memory.

The development container lacks /sys/block, preventing WebKit's sandbox from launching a page there. A separate local-only test variant rendered both fixtures without that sandbox. That variant is excluded from this repository. The published release build passed the sandboxed smoke test on Ubuntu 22.04 using Xvfb. Its executable measured 338,816 bytes. The Ubuntu 24.04 hosted runner denied bubblewrap permission to set up its UID map. Desktop compatibility on that release remains unverified. Only local fixtures were used for rendering tests.

## Design and review

- [main.rs](main.rs) owns the window, tab lifecycle, URL validation and signal callbacks.
- [native.rs](native.rs) declares the GTK, GLib, WebKit and Blood C interfaces. This is unsafe Rust. Review callback signatures and widget lifetimes before changing the UI.
- [policy.blood](policy.blood) classifies input and computes tab wrapping and zoom. It is linked as a native static library. It never handles TLS.
- [smoke.py](smoke.py) is test-only. Python is not a browser runtime dependency.

References: [WebKitGTK API](https://webkitgtk.org/reference/webkit2gtk/stable/), [GTK 3](https://docs.gtk.org/gtk3/), [Blood](https://github.com/anomalyco/blood).
