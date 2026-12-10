<img src="packaging/icons/officium-256.png" alt="" width="96">

# officium

Episcopal services for a given day, from the Book of Common Prayer (1979), to PDF and DOCX.

Work in progress: Morning and Evening Prayer, Rite I and II, Noonday, Compline, the Holy Eucharist, Rite I and II, Holy Baptism, the Burial of the Dead, Rite I and II (and An Order for Burial, a template to start from), the Celebration and Blessing of a Marriage and the Blessing of a Civil Marriage (and An Order for Marriage, a template to start from), so far. The plan: [#1](https://github.com/JTarasovic/officium/issues/1).

A parish can add services of its own, written in the same format as officium's: [Your own services](docs/services.md#your-own-services).

## Installing

Download the archive for your system from [Releases](https://github.com/JTarasovic/officium/releases) and unpack it (what's new in each: [CHANGELOG.md](CHANGELOG.md)). The builds aren't signed, so the first launch asks:

- **Windows:** SmartScreen says "Windows protected your PC": choose **More info**, then **Run anyway**.
  - If Smart App Control blocks it, there's no **Run anyway**, and unblocking the zip or building from source doesn't help. The only way to run it is to turn Smart App Control off (**Windows Security › App & browser control › Smart App Control settings › Off**), then go through the SmartScreen prompt. On older Windows 11 builds, turning it off can't be undone without resetting Windows. Signed builds will fix this ([#51](https://github.com/JTarasovic/officium/issues/51)).
- **macOS:** move `officium.app` to Applications and open it. macOS says it can't verify the app: choose **Done**, then in **System Settings › Privacy & Security** choose **Open Anyway** by the message about officium, and confirm.
- **Linux:** run `officium` from the unpacked folder. It needs fontconfig, which desktop systems have. To add it to the app menu, from that folder: `cp officium ~/.local/bin/ && cp -r icons ~/.local/share/ && cp officium.desktop ~/.local/share/applications/`.

## License

officium is yours to use, change and share, under MIT or Apache-2.0, whichever you prefer.

It wouldn't exist without the work of a lot of other people who shared theirs: the Rust crates it's built from, the transcriptions of the Prayer Book and the lectionary it draws on, and the fonts its PDFs are set in. They're all credited, with their licenses, in [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt), which the app's About dialog shows too.

The interface is built with [Slint](https://slint.dev), which is free to use in apps like this one as long as they show its badge:

<a href="https://slint.dev"><img src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png" alt="Made with Slint" width="160"></a>
