# Eye Break v1.0

The first public Rust release brings the focus timer, water tracker, and weekly history together in one desktop app.

![Eye Break reminder](../../docs/banner.png)

## Highlights

- Use English or Arabic and choose from four themes.
- Set separate displays and pointer behavior for eye breaks and hydration.
- Start with a translucent full-screen reminder or a rounded banner. The full-screen reminder can shrink after a delay.
- Wait for confirmation before starting the break countdown, or let it start automatically.
- Adjust reminder sounds, global shortcuts, and motion.

## Downloads

### [Windows x64](EyeBreak.exe)

Save the standalone executable in a permanent folder and open it. No installer or separate runtime download is required. This build has no publisher signature.

### [Linux x86-64 preview](EyeBreak-linux-x86_64.zip)

Use a graphical desktop with glibc 2.28 or newer and OpenGL support.

```sh
unzip EyeBreak-linux-x86_64.zip -d EyeBreak
cd EyeBreak
./eyebreak
```

For the full set of controls, use X11 with `xrandr` for monitor detection and `xdotool` for optional pointer movement. Wayland may restrict placement, shortcuts, and pointer movement. Use a StatusNotifier-compatible tray, `paplay` or `aplay` for sounds, and DejaVu Sans for Arabic. If your desktop has no tray, disable close-to-tray before closing the window.

### [macOS universal preview](EyeBreak-macOS-universal.zip)

Requires macOS 11 or later on Intel or Apple silicon. Extract the ZIP, move **EyeBreak.app** to Applications, and open it. The app is ad hoc signed without Developer ID or notarization. macOS may block it. You can [build from source](../../README.md#build-from-source) locally.

## Upgrading from the Python app

Quit the previous version from the tray before opening Eye Break. Both versions use the same local port. When no `rust.json` exists, the app looks for the previous `config.json` and imports available preferences and daily totals. Set launch at sign-in only after moving the app to its final folder.

## Verification

The Windows release passed 15 automated tests. Linux and macOS were cross-compiled on Windows and checked for binary format and archive permissions. They have not been run on their target desktops.

Compare your download with [SHA256SUMS](SHA256SUMS). Run the command for your system in the download folder.

| Platform | Command |
| --- | --- |
| Windows PowerShell | `Get-FileHash .\EyeBreak.exe -Algorithm SHA256` |
| Linux | `sha256sum EyeBreak-linux-x86_64.zip` |
| macOS | `shasum -a 256 EyeBreak-macOS-universal.zip` |

[Source and usage](../../README.md) · [GPL-3.0-only](../../LICENSE) · [Third-party notices](../../THIRD_PARTY_NOTICES.txt)
