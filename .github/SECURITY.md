# Security Policy

Armory Schema Tracker is an unofficial, non-commercial community tool (see the
README disclaimer). It is not affiliated with or endorsed by Bungie, Inc.

It is a local desktop app and a static WebAssembly page:

- Desktop reads bundled assets from disk and writes tracker progress to a local
  state file (`%APPDATA%\armory-schema-tracker\state.json` on Windows,
  `$HOME/.local/share/armory-schema-tracker/state.json` on macOS/Linux;
  override with `ARMORY_TRACKER_STATE`).
- Web runs entirely in the browser and stores progress in `localStorage` under
  `armory-schema-tracker-state`.
- There is no backend, no account system, no telemetry, no analytics, no ads
  and no third-party network calls at runtime.

- Report security issues in the issue tracker using the bug report template. Do
  not include secrets or personal data in a report. Expect no fix timeline
  guarantee.
- The project is largely AI-agent generated and human reviewed; treat any patch
  or release archive as ordinary code and inspect it before you run it.
- Verified reports are credited in the release notes or the issue thread unless
  you ask to stay anonymous.
