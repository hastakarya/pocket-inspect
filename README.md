# Pocket Inspect

A desktop app for debugging web pages on an Android phone, over Wi-Fi or a USB cable. Connect
the phone, pick a page, and Chrome DevTools opens for it on your computer.

Built with Tauri 2, Rust and Vue 3. Runs on macOS and Windows; Linux builds are set up but untested.

Download the installer for your computer from the
[Releases page](https://github.com/hastakarya/pocket-inspect/releases). The first launch needs one
extra step, because the installers aren't signed yet: see [Releasing installers](#releasing-installers).

![Pocket Inspect showing a connected phone's open pages: two Chrome tabs, one marked Active, and a page inside an app's WebView](docs/screenshots/connected.png)

## What it does

- **Pairs over Wi-Fi.** Scan a QR code from the phone's Wireless debugging screen, or type the
  pairing address and 6-digit code when the QR code can't be found on the network (common on
  office Wi-Fi). You pair once per computer.
- **Connects over a USB cable.** **Use a USB cable** walks through USB debugging and the phone's
  Allow prompt. A phone plugged in while a pair screen is open is picked up by itself: it opens the
  Connected screen, or the cable steps if it still needs Allow. No Wi-Fi or pairing code needed.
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

![The pair screen with a QR code, three steps for pairing an Android phone, and buttons to pair with a code, use a USB cable or set up an iPhone](docs/screenshots/pair.png)

**Connecting with a USB cable.** The app ticks off the first steps once the phone is on the cable,
then waits for you to tap Allow on the phone.

![The USB cable screen with the first two steps done, waiting for Allow on the phone](docs/screenshots/usb-cable.png)

**Mirror screen next to DevTools.** The mirror shows the whole phone screen; the element picked in
DevTools is highlighted there.

![The phone's mirrored screen beside a DevTools window with an element selected](docs/screenshots/mirror.png)

**iPhone setup on a Mac.** The app ticks off step 1 once the iPhone trusts the Mac.

![The iPhone setup screen with step 1 done and the iPhone found](docs/screenshots/iphone-setup.png)

## Requirements

- An Android phone with **Developer options** on, and either:
  - **Wireless debugging** on (Android 11 or later), on the same network as the computer, or
  - **USB debugging** on, and a USB cable that carries data. On Windows, some phones also need
    the USB driver from their maker.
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
   git tag v0.1.2 && git push origin v0.1.2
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
| `src/views/` | One Vue file per screen: pairing, USB cable, connected phone, iPhone setup, settings |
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
- **A phone on a USB cable doesn't show up:** check that USB debugging is on and that the
  cable carries data (some only charge), then unplug and plug it in again. If the phone asks
  whether to allow USB debugging, tap Allow. On Windows, install the USB driver from the
  phone's maker.
- **A Chrome extension's DevTools panel doesn't appear:** Inspect opens DevTools as a web page,
  where extensions can't add panels. Open the page from `chrome://inspect/#devices` instead, which
  uses Chrome's own DevTools window.

## Licenses

Pocket Inspect is released under the [MIT License](LICENSE).

The app bundles Android SDK Platform-Tools (adb) and scrcpy, both Apache-2.0, as separate
programs. Their license and notice files ship with the app in its `licenses` folder. Settings →
About → Open-source licenses lists every dependency. After adding or updating one, run
`pnpm notices`.
