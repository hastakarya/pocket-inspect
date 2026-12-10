# Pocket Inspect

A desktop app for debugging web pages on an Android phone over Wi-Fi, with no cable. Pair the
phone once, pick a page, and Chrome DevTools opens for it on your computer.

Built with Tauri 2, Rust and Vue 3. Runs on macOS and Windows; Linux builds are set up but untested.

![Pocket Inspect showing a connected phone's open pages: two Chrome tabs, one marked Active, and a page inside an app's WebView](docs/screenshots/connected.png)

## What it does

- **Pairs over Wi-Fi.** Scan a QR code from the phone's Wireless debugging screen, or type the
  pairing address and 6-digit code when the QR code can't be found on the network (common on
  office Wi-Fi). You pair once per computer.
- **Lists the open pages.** Chrome tabs and pages inside apps that use a WebView, grouped by app,
  with each site's icon. The page on the phone's screen right now is marked **Active**.
- **Opens DevTools.** **Inspect** opens Chrome DevTools for that page in Chrome on the computer.
- **Mirrors the phone's screen.** **Mirror screen** opens the phone's whole screen in its own
  window with [scrcpy](https://github.com/Genymobile/scrcpy). Click and type there to use the phone.
- **Handles several phones.** Every connected phone shows in the sidebar.
- **Guides iPhone setup (macOS only).** **Set up an iPhone** walks through trusting the Mac, Web
  Inspector and Wi-Fi debugging, then sends you to Safari's Develop menu, where Safari's Web
  Inspector does the debugging. The app spots an iPhone on a cable and whether it trusts the Mac;
  it can't check the other steps. Not yet tested with a real iPhone.

## Screens

The screens below come from the design file and show sample data.

**Pairing a phone.** Scan the QR code from the phone's Wireless debugging screen.

![The pair screen with a QR code and three steps for pairing an Android phone](docs/screenshots/pair.png)

**Mirror screen next to DevTools.** The mirror shows the whole phone screen; the element picked in
DevTools is highlighted there.

![The phone's mirrored screen beside a DevTools window with an element selected](docs/screenshots/mirror.png)

**iPhone setup on a Mac.** The app ticks off step 1 once the iPhone trusts the Mac.

![The iPhone setup screen with step 1 done and the iPhone found](docs/screenshots/iphone-setup.png)

## Requirements

- An Android 11 or later phone with **Developer options → Wireless debugging** on, on the same
  network as the computer.
- Google Chrome on the computer, for DevTools.
- Pages inside apps show up only if the app allows WebView debugging
  (`WebView.setWebContentsDebuggingEnabled(true)`).
- For an iPhone: a Mac with Safari, and iOS 16.4 or later for pages inside apps, which must set
  `isInspectable = true` on their web views.

adb and scrcpy come with the app, so neither needs installing. If adb is already installed, the
app uses that one, so two adb versions don't fight over the same port.

## Development

You need [Node.js](https://nodejs.org/), [pnpm](https://pnpm.io/) and
[Rust](https://www.rust-lang.org/tools/install).

```bash
pnpm install
```

```bash
pnpm tauri dev
```

The first run downloads adb (Android SDK Platform-Tools) and scrcpy into `src-tauri/binaries/`.
scrcpy is pinned to one release and checked against its SHA-256.

Before committing, run:

```bash
pnpm build
```

```bash
cd src-tauri && cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
```

### Building the app

```bash
pnpm tauri build --bundles app
```

On macOS this writes `src-tauri/target/release/bundle/macos/Pocket Inspect.app`. The build is
signed only for the Mac it was built on, so another Mac blocks it as an unidentified app.

### Releasing installers

`.github/workflows/release.yml` builds the installers on GitHub's macOS, Windows and Ubuntu
machines and attaches them to a draft GitHub Release:

| OS | Installers |
|---|---|
| macOS | `.dmg` for Apple Silicon and for Intel |
| Windows | `.exe` setup and `.msi` |
| Linux | `.AppImage`, `.deb` and `.rpm` (x86-64) |

To release:

1. Set the new version in `package.json`, `src-tauri/tauri.conf.json` and
   `src-tauri/Cargo.toml`, and commit.
2. Tag that commit with the same version and push the tag:

   ```bash
   git tag v0.1.0 && git push origin v0.1.0
   ```

3. When the workflow finishes, open the draft on the repo's Releases page, check it and publish.

The installers are not signed yet, so the first launch needs one extra step:

- **macOS:** the first launch says Apple could not verify "Pocket Inspect". Click Done (not Move
  to Trash), open System Settings → Privacy & Security, scroll to Security and click Open Anyway
  next to Pocket Inspect, then confirm. The button shows for about an hour after the blocked
  launch. Right-click → Open no longer skips this check on macOS 15 and later.
- **Windows:** SmartScreen says it protected the PC. Click More info, then Run anyway.

Signing needs an Apple Developer ID with notarization, and a Windows code-signing certificate,
stored as GitHub secrets for the workflow.

## Project layout

| Path | What's there |
|---|---|
| `src/views/` | One Vue file per screen: pairing, connected phone, iPhone setup, settings |
| `src/components/` | The pieces those screens are made of |
| `src/hooks/` | Composables that hold each screen's and component's logic |
| `src-tauri/src/` | Rust: adb, pairing, page lists, DevTools proxies, screen mirroring, iPhone detection |
| `scripts/` | Downloading adb and scrcpy, and writing the open-source licenses list |
| `design/pocket-inspect-ui.figcraft` | The UI design, macOS and Windows, opened with FigCraft |

## Troubleshooting

- **A phone on the same network won't pair or connect** ("No route to host", "protocol fault"):
  macOS may be blocking adb from the local network. Turn on Pocket Inspect (and Terminal, in
  development) in **System Settings → Privacy & Security → Local Network**, run
  `adb kill-server`, then pair again.
- **A Chrome extension's DevTools panel doesn't appear:** Inspect opens DevTools as a web page,
  where extensions can't add panels. Open the page from `chrome://inspect/#devices` instead, which
  uses Chrome's own DevTools window.

## Licenses

The app bundles Android SDK Platform-Tools (adb) and scrcpy, both Apache-2.0. Settings → About →
Open-source licenses lists every dependency. After adding or updating one, run `pnpm notices`.
