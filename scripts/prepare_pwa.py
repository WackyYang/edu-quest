#!/usr/bin/env python3
"""Inject PWA head tags/service-worker registration and build the precache manifest.

Usage:
  python3 scripts/prepare_pwa.py <public_dir>   # prepare the built Pages artifact
  python3 scripts/prepare_pwa.py --check        # validate source PWA files in CI
"""

from __future__ import annotations

import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PWA_DIR = ROOT / "crates" / "web" / "pwa"
MANIFEST_PATH = PWA_DIR / "manifest.webmanifest"
SW_PATH = PWA_DIR / "service-worker.js"
ICON_DIR = PWA_DIR / "icons"

VIEWPORT_TAG = '<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />'

PWA_HEAD_TAGS = """    <meta name="theme-color" content="#58cc02" />
    <meta name="mobile-web-app-capable" content="yes" />
    <meta name="apple-mobile-web-app-capable" content="yes" />
    <meta name="apple-mobile-web-app-status-bar-style" content="default" />
    <meta name="apple-mobile-web-app-title" content="蓁宝学堂" />
    <link rel="manifest" href="./manifest.webmanifest" />
    <link rel="apple-touch-icon" sizes="180x180" href="./icons/apple-touch-icon.png" />
    <link rel="icon" type="image/png" sizes="192x192" href="./icons/icon-192.png" />
    <style>html,body{margin:0;background:#f7f9fc}</style>
"""

SW_REGISTER = """<script>
if ("serviceWorker" in navigator) {
  window.addEventListener("load", function () {
    navigator.serviceWorker.register("./service-worker.js").catch(function () {});
  });
}
</script>
"""

SKIP_DIRS = {"audio", "hanzi", "curriculum"}
SKIP_FILES = {"index.html", "404.html", "service-worker.js", "precache-manifest.json"}


def png_size(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"{path} is not a PNG")
    if data[12:16] != b"IHDR":
        raise ValueError(f"{path} has no IHDR chunk")
    return struct.unpack(">II", data[16:24])


def _insert_before(html: str, close_tag: str, block: str) -> str:
    match = re.search(rf"{close_tag}\s*>", html, re.I)
    if not match:
        return html + "\n" + block
    return html[: match.start()] + block + html[match.start():]


def inject_html(html: str) -> str:
    if re.search(r'<html[^>]*\blang="[^"]*"', html, re.I):
        html = re.sub(
            r'(<html[^>]*\blang=")[^"]*(")',
            r"\1zh-CN\2",
            html,
            count=1,
            flags=re.I,
        )
    elif re.search(r"<html\b", html, re.I):
        html = re.sub(r"<html\b", '<html lang="zh-CN"', html, count=1, flags=re.I)

    viewport_re = re.compile(
        r'<meta\s+[^>]*name=["\']viewport["\'][^>]*>',
        re.I,
    )
    if viewport_re.search(html):
        html = viewport_re.sub(VIEWPORT_TAG, html, count=1)
    else:
        html = _insert_before(html, "</head", "    " + VIEWPORT_TAG + "\n")

    if 'rel="manifest"' not in html:
        html = _insert_before(html, "</head", PWA_HEAD_TAGS)

    if "service-worker.js" not in html:
        html = _insert_before(html, "</body", SW_REGISTER)

    return html


def build_precache_manifest(public: Path) -> list[str]:
    entries: list[str] = []
    for path in sorted(public.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(public)
        if any(part in SKIP_DIRS for part in rel.parts[:-1]):
            continue
        if rel.name in SKIP_FILES or rel.name.startswith("."):
            continue
        entries.append("./" + rel.as_posix())
    return entries


def prepare(public: Path) -> None:
    index = public / "index.html"
    if not index.exists():
        raise SystemExit(f"missing {index}; did `dx bundle` run?")
    html = index.read_text(encoding="utf-8")
    html = inject_html(html)
    index.write_text(html, encoding="utf-8")
    (public / "404.html").write_text(html, encoding="utf-8")

    entries = build_precache_manifest(public)
    (public / "precache-manifest.json").write_text(
        json.dumps(entries, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )

    for required in ("manifest.webmanifest", "service-worker.js", "icons/icon-192.png",
                     "icons/icon-512.png", "icons/icon-maskable-512.png",
                     "icons/apple-touch-icon.png"):
        if not (public / required).exists():
            raise SystemExit(f"missing PWA asset in public: {required}")

    manifest_linked = 'rel="manifest"' in html
    sw_registered = "service-worker.js" in html
    print(f"PWA prepared: {len(entries)} precache entries, manifest={entries.count('./manifest.webmanifest')}")
    print(f"wasm precached: {sum(1 for e in entries if e.endswith('.wasm'))}")
    print(f"manifest link injected: {manifest_linked}")
    print(f"sw registered: {sw_registered}")


def check() -> None:
    if not MANIFEST_PATH.exists():
        raise SystemExit(f"missing {MANIFEST_PATH}")
    manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
    required = ["name", "short_name", "start_url", "display", "theme_color",
                "background_color", "icons"]
    for key in required:
        if key not in manifest:
            raise SystemExit(f"manifest missing key: {key}")
    if manifest["name"] != "蓁宝学堂" or manifest["short_name"] != "蓁宝学堂":
        raise SystemExit("manifest name/short_name mismatch")
    if manifest["start_url"] != "./" or manifest["display"] != "standalone":
        raise SystemExit("manifest start_url/display mismatch")
    if not re.fullmatch(r"#[0-9a-fA-F]{6}", manifest["theme_color"]):
        raise SystemExit("manifest theme_color is not a hex color")

    icons = {i.get("sizes"): i for i in manifest["icons"]}
    if "192x192" not in icons or "512x512" not in icons:
        raise SystemExit("manifest must declare 192x192 and 512x512 icons")
    if not any(i.get("purpose") == "maskable" for i in manifest["icons"]):
        raise SystemExit("manifest must declare a maskable icon")
    expected_sizes = {
        "icon-192.png": (192, 192),
        "icon-512.png": (512, 512),
        "icon-maskable-512.png": (512, 512),
        "apple-touch-icon.png": (180, 180),
    }
    for name, size in expected_sizes.items():
        path = ICON_DIR / name
        if not path.exists():
            raise SystemExit(f"missing icon {path}")
        actual = png_size(path)
        if actual != size:
            raise SystemExit(f"{name} is {actual}, expected {size}")
        if path.stat().st_size > 256 * 1024:
            raise SystemExit(f"{name} is unexpectedly large")

    sw = SW_PATH.read_text(encoding="utf-8")
    for needle in ['addEventListener("install"', 'addEventListener("activate"',
                   'addEventListener("fetch"', '"__CACHE_VERSION__"',
                   "precache-manifest.json", "caches.match", "skipWaiting"]:
        if needle not in sw:
            raise SystemExit(f"service worker missing: {needle}")

    pages = (ROOT / ".github" / "workflows" / "pages.yml").read_text(encoding="utf-8")
    if "prepare_pwa.py" not in pages or "crates/web/pwa" not in pages:
        raise SystemExit("pages.yml does not prepare PWA assets")

    sample = (
        '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width, initial-scale=1">'
        "<title>explore</title></head><body><div id=\"main\"></div></body></html>"
    )
    injected = inject_html(sample)
    checks = [
        'lang="zh-CN"',
        "viewport-fit=cover",
        'rel="manifest"',
        "theme-color",
        "service-worker.js",
        "apple-touch-icon",
    ]
    for needle in checks:
        if needle not in injected:
            raise SystemExit(f"HTML injection check failed: {needle}")
    again = inject_html(injected)
    if again.count('rel="manifest"') != 1 or again.count("service-worker.js") != 1:
        raise SystemExit("HTML injection is not idempotent")
    print("PWA assets OK (manifest, icons, service worker, pages workflow, HTML injection)")


def main() -> None:
    if len(sys.argv) >= 2 and sys.argv[1] == "--check":
        check()
        return
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    public = Path(sys.argv[1])
    prepare(public)


if __name__ == "__main__":
    main()
