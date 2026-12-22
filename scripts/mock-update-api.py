#!/usr/bin/env python3
"""Mock of the GitHub releases API for manually testing the desktop self-update flow.

Answers the routes the updater uses:
  GET /repos/{owner}/{repo}/releases            -> a GitHub-shaped release listing (JSON)
  GET /repos/{owner}/{repo}/releases/tags/{tag} -> one release object (the pinned path)
  GET /files/{asset}                            -> the asset bytes

Point the app at it with the update CLI or GUI flag:

  python scripts/mock-update-api.py --port 8080
  armory-schema-tracker update --check --repo-url http://127.0.0.1:8080/testowner/testrepo

Each release publishes both the real release zip and the raw Windows exe used by
the self-updater. The zip is listed first as a decoy so tests prove the updater
picks `armory-schema-tracker-<tag>-<triple>.exe`, never the zip.
"""

import argparse
import json
import platform
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

REPO_OWNER = "testowner"
REPO_NAME = "testrepo"

TRIPLES = {
    ("win32", "AMD64"): "x86_64-pc-windows-msvc",
    ("linux", "x86_64"): "x86_64-unknown-linux-gnu",
    ("darwin", "arm64"): "aarch64-apple-darwin",
}


def detect_triple():
    key = (sys.platform, platform.machine())
    if key in TRIPLES:
        return TRIPLES[key]
    print(f"unknown platform {key}, pass --triple explicitly", file=sys.stderr)
    raise SystemExit(2)


class Handler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        print(f"{self.address_string()} {fmt % args}")

    def send(self, status, body, content_type):
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Connection", "close")
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        path = self.path.split("?", 1)[0]
        server = self.server
        releases = f"/repos/{REPO_OWNER}/{REPO_NAME}/releases"
        tag_route = f"{releases}/tags/"
        if path == releases:
            self.send(200, json.dumps(server.listing).encode(), "application/json")
        elif path.startswith(tag_route):
            tag = path.removeprefix(tag_route)
            release = next((r for r in server.listing if r["tag_name"] == tag), None)
            if release is None:
                self.send(404, b'{"message":"Not Found"}', "application/json")
            else:
                self.send(200, json.dumps(release).encode(), "application/json")
        elif path.startswith("/files/"):
            name = path.removeprefix("/files/")
            if name in server.assets:
                self.send(200, server.assets[name], "application/octet-stream")
            else:
                self.send(404, b'{"message":"Not Found"}', "application/json")
        else:
            print(f"  note: armory-schema-tracker asked an unexpected route {path!r}")
            self.send(404, b'{"message":"Not Found"}', "application/json")


def build_listing(port, versions, body, triple):
    listing = []
    assets = {}
    for index, version in enumerate(versions):
        exe_asset = f"armory-schema-tracker-v{version}-{triple}.exe"
        zip_asset = f"armory-schema-tracker-v{version}-{triple}.zip"
        assets[exe_asset] = body
        assets[zip_asset] = b"ZIP-DECOY-NOT-AN-EXE"
        listing.append(
            {
                "tag_name": f"v{version}",
                "name": f"v{version}",
                "body": f"## v{version}\n\n{body_note(body, version)}",
                "created_at": f"2026-11-{max(20 - index, 1):02d}T10:00:00Z",
                "html_url": f"http://127.0.0.1:{port}/releases/tag/v{version}",
                "assets": [
                    {"id": index * 2 + 1, "name": zip_asset, "url": f"http://127.0.0.1:{port}/files/{zip_asset}"},
                    {"id": index * 2 + 2, "name": exe_asset, "url": f"http://127.0.0.1:{port}/files/{exe_asset}"},
                ],
            }
        )
    return listing, assets


def body_note(payload, version):
    if version.endswith(".1"):
        return "- mock release: the changelog shows every release newer than you"
    if "-" in version:
        return "- mock prerelease: the updater must not offer it to a stable install"
    return "- mock release: click the update button in the topbar to install it"


def version_key(version):
    core, _, pre = version.strip().removeprefix("v").partition("-")
    numbers = [int(part) if part.isdigit() else 0 for part in core.split(".")]
    return (numbers, pre)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--port", type=int, default=8080)
    parser.add_argument("--version", default="9.9.9", help="newest mocked release version")
    parser.add_argument("--extra-version", default="0.4.0", help="an older mocked release, for the changelog")
    parser.add_argument(
        "--prerelease",
        default=None,
        help="a prerelease version above the newest stable one, e.g. 9.9.10-rc.1",
    )
    parser.add_argument("--asset", help="file served as the new exe (default: target/debug/armory-schema-tracker.exe)")
    parser.add_argument("--triple", default=None, help="target triple of the asset name")
    parser.add_argument("--host", default="127.0.0.1")
    args = parser.parse_args()

    triple = args.triple or detect_triple()
    asset_path = args.asset or "target/debug/armory-schema-tracker.exe"
    try:
        with open(asset_path, "rb") as handle:
            payload = handle.read()
    except OSError as error:
        print(f"cannot read the asset {asset_path!r}: {error}", file=sys.stderr)
        raise SystemExit(2)

    versions = {args.version.strip().removeprefix("v"), args.extra_version.strip().removeprefix("v")}
    if args.prerelease:
        versions.add(args.prerelease.strip().removeprefix("v"))
    versions = sorted(versions, key=version_key, reverse=True)
    listing, assets = build_listing(args.port, versions, payload, triple)

    server = ThreadingHTTPServer((args.host, args.port), Handler)
    server.listing = listing
    server.assets = assets

    print(f"mock github api on http://{args.host}:{args.port}")
    print(f"  repo url for armory-schema-tracker: http://{args.host}:{args.port}/{REPO_OWNER}/{REPO_NAME}")
    print(f"  releases: {', '.join('v' + v for v in versions)}, exe from {asset_path} ({len(payload)} bytes)")
    print("  Ctrl-C stops it")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
