#!/usr/bin/env python3
"""Run the browser regression tests against web/ or an existing STRUDEL_URL."""

import http.server
import os
import socket
import subprocess
import sys
import threading
from functools import partial
from pathlib import Path

HERE = Path(__file__).resolve().parent
WEB = HERE.parents[1] / "web"


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass


def start_server():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    handler = partial(QuietHandler, directory=str(WEB))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", port), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{port}/"


def resolve_file(arg):
    """Resolve a test file from the current directory or the test directory."""
    path = Path(arg)
    if path.is_file():
        return path.resolve()
    alt = HERE / arg
    if alt.is_file():
        return alt.resolve()
    return None


def main(argv):
    try:
        import playwright  # noqa: F401
    except ImportError:
        print("SKIP: Python Playwright is not installed.")
        print("Install it with: python3 -m pip install playwright")
        return 2
    if len(argv) > 1:
        files = []
        missing = []
        for arg in argv[1:]:
            resolved = resolve_file(arg)
            if resolved:
                files.append(resolved)
            else:
                missing.append(arg)
        if missing:
            print("Test file(s) not found: " + ", ".join(missing))
            return 1
    else:
        files = sorted(HERE.glob("test_*.py"))
    if not files:
        print("No browser test files found.")
        return 1
    try:
        timeout = float(os.environ.get("BROWSER_TEST_TIMEOUT", "900"))
    except ValueError:
        timeout = 900.0
    server = None
    url = os.environ.get("STRUDEL_URL")
    if not url:
        server, url = start_server()
        print(f"Serving {WEB} at {url}")
    else:
        print(f"Using server at {url}")
    env = dict(os.environ, STRUDEL_URL=url)
    failed = []
    for path in files:
        print(f"\n=== {path.name} ===", flush=True)
        try:
            rc = subprocess.call([sys.executable, str(path)], env=env, cwd=str(HERE), timeout=timeout)
        except subprocess.TimeoutExpired:
            print(f"TIMEOUT after {timeout:.0f}s", flush=True)
            rc = 124
        if rc != 0:
            failed.append(path.name)
    if server:
        server.shutdown()
    print("\n=== Browser test summary ===")
    if failed:
        print(f"FAILED ({len(failed)}): {', '.join(failed)}")
        return 1
    print(f"PASSED {len(files)} test file(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
