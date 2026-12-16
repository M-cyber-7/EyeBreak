<h1 align="center">Eye Break</h1>

<p align="center">
  A desktop timer for eye breaks and water reminders.<br>
  <span dir="rtl" lang="ar">مؤقّت لاستراحة العين والتذكير بشرب الماء</span>
</p>

<p align="center">
  <a href="#download">Download v1.0</a> ·
  <a href="#your-first-break">Getting started</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

![The Today dashboard with a focus countdown, water tracker, and weekly activity](docs/dashboard.png)

## Download

| Platform | Version 1.0 | Getting started |
| --- | --- | --- |
| Windows x64 | [EyeBreak.exe](release/V1.0/EyeBreak.exe) | Save the standalone EXE and double-click it. No installer. |
| Linux x86-64 | [Linux ZIP](release/V1.0/EyeBreak-linux-x86_64.zip) | Extract and run `./eyebreak` on a graphical desktop with glibc 2.28 or newer. |
| macOS 11+ | [Universal ZIP](release/V1.0/EyeBreak-macOS-universal.zip) | Extract and move **EyeBreak.app** to Applications. Supports Intel and Apple silicon. |

Linux and macOS are preview builds. Both were cross-compiled and checked on Windows. Native desktop testing is still needed. The Mac app is ad hoc signed and has no Apple notarization.

[Release notes and platform requirements](release/V1.0/relese.md) · [SHA-256 checksums](release/V1.0/SHA256SUMS)

## Your first break

1. On **Today**, choose **Start focus** or press **Space**. The default cycle is 20 minutes of focus followed by a 20-second break.
2. To finish a thought before the countdown begins, enable **Settings → Timers → Wait for me to start each break**. The timer waits until you press **Start break**.
3. Try **Preview popup** in **Settings → Reminders** to check the position without recording a break. Use **Break now** to take a real break early.

<p align="center">
  <img src="docs/banner.png" width="540" alt="Rounded reminder with Start break and Skip break buttons">
</p>

**Water reminders** run independently every 45 minutes, even while focus is paused. Log a glass to restart the water timer. Hover over a day on the dashboard to see completed breaks, skipped breaks, and glasses of water.

Closing the window keeps reminders running in the tray by default. Choose **Quit Eye Break** from the tray menu to exit.

## Make it your own

| In Settings | What you can change |
| --- | --- |
| Timers | Set focus and rest lengths, water intervals, glass size, and daily goal. |
| Reminders | Choose a display for each reminder, or use all screens. Start with a translucent full-screen overlay or a rounded banner at the top center. Set a delay to shrink the overlay automatically. |
| Reminders → Mouse | Leave the pointer where it is, move it to the reminder once, or let clicks pass through. Start and Resume stay clickable. |
| Themes | Pick Forest, Ocean, Sunset, or Midnight. |
| General | Set shortcuts, reduce motion, or launch at sign-in. |

| Theme picker | Arabic dashboard |
| :---: | :---: |
| [![Midnight theme and four color choices](docs/themes.png)](docs/themes.png) | [![واجهة التطبيق باللغة العربية](docs/arabic.png)](docs/arabic.png) |

Switch between **English** and **العربية** at the bottom of the Settings sidebar. Eye Break remembers your choice.

<p dir="rtl" lang="ar">لتغيير اللغة، افتح الإعدادات واختر <strong>العربية</strong> أسفل القائمة الجانبية. يمكنك تخصيص الشاشة وطريقة ظهور التنبيهات من <a href="docs/arabic-reminders.png">إعدادات التذكير</a>.</p>

<p align="center"><img src="docs/banner-ar.png" width="540" alt="تنبيه استراحة العين باللغة العربية"></p>

## Privacy

Eye Break works offline. It has no account, analytics, or cloud sync. It reserves the local address `127.0.0.1:47653` to prevent a second copy from starting.

Settings and daily counts are stored on your computer.

| Platform | Local file |
| --- | --- |
| Windows | `%APPDATA%\EyeBreak\rust.json` |
| Linux | `~/.config/EyeBreak/rust.json` |
| macOS | `~/Library/Application Support/EyeBreak/rust.json` |

On first launch, Eye Break can import an existing `config.json` from the same folder. If startup fails, check for `error.log` there. Review logs for local paths before sharing them.

## Build from source

Install stable Rust and the native build tools for your platform. Run these commands from the repository root.

**Windows** · Use PowerShell with Visual Studio C++ Build Tools or MinGW-w64 GCC for the GNU toolchain. The script runs the tests and writes `release\V1.0\EyeBreak.exe`.

```powershell
.\build-rust.ps1
```

**Linux and macOS** · Use a C compiler and the desktop development libraries for your system. On macOS, install the Xcode Command Line Tools.

```sh
cargo test --locked
cargo build --release --locked
./target/release/eyebreak
```

## License

Eye Break is licensed under the [GNU General Public License version 3 only](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES.txt) for dependencies and bundled fonts.
