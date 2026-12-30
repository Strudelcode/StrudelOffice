"""Shared helpers for the browser regression tests.

Set STRUDEL_URL to test an already running server. Without it the test files
use http://127.0.0.1:3000/. The runner starts its own server on a free port.
"""

import os
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = Path(__file__).resolve().parent / "fixtures"
URL = os.environ.get("STRUDEL_URL", "http://127.0.0.1:3000/")


def find_chrome():
    """Return a Chrome/Chromium binary, or None to use Playwright's browser."""
    candidates = [
        os.environ.get("CHROME"),
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        shutil.which("google-chrome"),
        shutil.which("google-chrome-stable"),
        shutil.which("chromium"),
        shutil.which("chromium-browser"),
    ]
    for candidate in candidates:
        if candidate and Path(candidate).exists():
            return candidate
    return None


def launch_args():
    """Playwright launch keyword arguments with a local browser if present."""
    args = {"headless": True, "args": ["--no-sandbox"]}
    chrome = find_chrome()
    if chrome:
        args["executable_path"] = chrome
    return args
