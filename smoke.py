"""Run under xvfb-run. Serve two local pages, observe JS and exercise native tabs."""
from http.server import BaseHTTPRequestHandler, HTTPServer
from queue import Queue
import os
import subprocess
import tempfile
import threading
import time

events = Queue()


class Page(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path.startswith("/ready/"):
            events.put(self.path)
            self.send_response(204)
            self.end_headers()
            return
        if self.path not in ("/one", "/two"):
            self.send_error(404)
            return
        body = f"""<!doctype html><title>{self.path}</title>
            <h1>Ternlight local page</h1>
            <script>fetch('/ready{self.path}')</script>""".encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def xdo(*args):
    return subprocess.check_output(["xdotool", *args], timeout=10, text=True).strip()


with HTTPServer(("127.0.0.1", 0), Page) as server, tempfile.TemporaryFile() as log:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    origin = f"http://127.0.0.1:{server.server_port}"
    app = subprocess.Popen(["build/ternlight", origin + "/one"], stderr=log,
                           env=dict(os.environ, TERNLIGHT_TRACE="1"))
    try:
        assert events.get(timeout=20) == "/ready/one"
        window = xdo("search", "--onlyvisible", "--name", "^Ternlight$").splitlines()[0]
        xdo("windowfocus", "--sync", window)
        xdo("key", "ctrl+t", "ctrl+t", "ctrl+w")
        time.sleep(0.3)
        xdo("key", "ctrl+l")
        xdo("type", "--delay", "10", origin + "/two")
        xdo("key", "Return")
        assert events.get(timeout=20) == "/ready/two"
        xdo("key", "ctrl+Tab", "ctrl+r")
        assert events.get(timeout=20) == "/ready/one"
        xdo("key", "ctrl+w", "ctrl+w")
        assert app.wait(timeout=10) == 0
    finally:
        if app.poll() is None:
            app.kill()
            app.wait()
        log.seek(0)
        trace = log.read().decode(errors="replace")
        print(trace)
    assert "tab_count=3" in trace and trace.count("view_created_us=") == 2
    print("PASS: local JavaScript, lazy tabs, tab switch, reload and close")
