<img src="packaging/icons/officium-256.png" alt="" width="96">

# officium

Episcopal services for a given day, from the Book of Common Prayer (1979), to PDF and DOCX.

Work in progress: Morning Prayer, Rite II first. The plan: [#1](https://github.com/JTarasovic/officium/issues/1).

## Installing

Download the archive for your system from [Releases](https://github.com/JTarasovic/officium/releases) and unpack it. The builds aren't signed, so the first launch asks:

- **Windows:** SmartScreen says "Windows protected your PC": choose **More info**, then **Run anyway**.
- **macOS:** move `officium.app` to Applications and open it. macOS says it can't verify the app: choose **Done**, then in **System Settings › Privacy & Security** choose **Open Anyway** by the message about officium, and confirm.
- **Linux:** run `officium` from the unpacked folder. It needs fontconfig, which desktop systems have. To add it to the app menu, from that folder: `cp officium ~/.local/bin/ && cp -r icons ~/.local/share/ && cp officium.desktop ~/.local/share/applications/`.

## License

MIT or Apache-2.0, at your option. What officium is built from, and its licenses: `THIRD-PARTY-NOTICES.txt`, also in the app's About dialog.

The UI is built with [Slint](https://slint.dev), under its royalty-free license; this badge is its attribution:

<a href="https://slint.dev"><img src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png" alt="Made with Slint" width="160"></a>
