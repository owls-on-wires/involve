#!/usr/bin/env python3
"""
Fetch a page in a real (headless) Chromium and print its visible text.

    python3 tools/browse.py https://www.mcmaster.com/91239A128/
    python3 tools/browse.py URL --warm https://www.mcmaster.com/ --screenshot page.png

For sites a plain urllib request cannot read: pages rendered by JavaScript, and
sites that gate on a browser session. Chromium and Node come from shell.nix
(CHROMIUM_PATH, PLAYWRIGHT_NODEJS_PATH); pip's own Playwright binaries are linked
against the system glibc and fail in this shell.

Two things McMaster-Carr needs, found by testing, and likely true of other
vendors that sit behind bot management:

- A normal Chrome user agent. Headless Chromium announces itself as
  "HeadlessChrome", and McMaster answers every page with "please log in".
- A session. Going straight to a part page from a fresh browser also gets the
  login wall; loading the home page first sets the cookies that avoid it. So
  --warm defaults to the site's own root.
"""
import argparse
import os
import sys
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright

USER_AGENT = (
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 "
    "(KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36"
)


def fetch(url, warm=None, screenshot=None, settle_ms=8000):
    """Return the page's visible text, after optionally loading `warm` first."""
    exe = os.environ.get("CHROMIUM_PATH")
    if not exe or not os.environ.get("PLAYWRIGHT_NODEJS_PATH"):
        sys.exit("CHROMIUM_PATH / PLAYWRIGHT_NODEJS_PATH unset: run inside nix-shell")
    with sync_playwright() as p:
        browser = p.chromium.launch(
            executable_path=exe,
            headless=True,
            args=["--no-sandbox", "--disable-dev-shm-usage",
                  "--disable-blink-features=AutomationControlled"],
        )
        ctx = browser.new_context(user_agent=USER_AGENT, locale="en-US",
                                  viewport={"width": 1400, "height": 900})
        page = ctx.new_page()
        if warm:
            page.goto(warm, wait_until="domcontentloaded", timeout=60000)
            page.wait_for_timeout(settle_ms)
        page.goto(url, wait_until="domcontentloaded", timeout=60000)
        page.wait_for_timeout(settle_ms)
        text = page.inner_text("body")
        if screenshot:
            page.screenshot(path=screenshot, full_page=True)
        browser.close()
    return text


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("url")
    ap.add_argument("--warm", help="page to load first (default: the site root)")
    ap.add_argument("--no-warm", action="store_true", help="skip the warm-up page")
    ap.add_argument("--screenshot", help="save a full-page PNG here")
    a = ap.parse_args()
    root = "{0.scheme}://{0.netloc}/".format(urlsplit(a.url))
    warm = None if a.no_warm else (a.warm or root)
    if warm == a.url:
        warm = None
    text = fetch(a.url, warm=warm, screenshot=a.screenshot)
    print(text)
    if "please log in" in text.lower():
        print("\n[browse.py] login wall in the page text - the site did not accept"
              " this session", file=sys.stderr)
        sys.exit(2)


if __name__ == "__main__":
    main()
