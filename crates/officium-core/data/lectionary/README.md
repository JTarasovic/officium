# The Daily Office Lectionary

The BCP 1979's office lectionary (pp. 934–1001) as citations only: psalm numbers, book, chapter and verse, and no text of the Bible.

## Where it comes from

- `year-one.json`, `year-two.json`, `holy-days.json`: [Vittv/bcp](https://github.com/Vittv/bcp) `src/lib/content/vendor/bcp1979/dol/` at `21d1f9e`. Vittv corrected them from [Reuben Lillie's daily-office](https://github.com/reubenlillie/daily-office), and checked them against the printed book and two other transcriptions (their `PROVENANCE.md`).
- `civil-holy-days.json`: Independence Day and Thanksgiving Day, which neither source has. They're ours, written from BCP p. 996ff.

Both projects are MIT licensed: `LICENSE-MIT-lillie` (© 2018 Reuben L. Lillie) and `LICENSE-MIT-vittv` (© 2026 Vittv). Their notices are in `THIRD-PARTY-NOTICES.txt`, from `packaging/notices.txt`.

## Our corrections

Every change below was checked against the scans of the printed book on Wikisource (*Book of common prayer (TEC, 1979).pdf*).

- Year Two, Week of 7 Epiphany, Sunday: `2 Cor 5:11.21` → `2 Cor 5:11–21` (p. 949).
- Year One, Jan. 2: `John 6:35–41, 48–51` → `John 6:35–42, 48–51` (p. 940). bcponline has the same slip.
- **Alternative psalms**: where the book offers a choice, the tables had flattened it. The list now has an `"or"` between the two choices:
  - `[59, 60] or 118`, `[83] or 146, 147` (Year One and Two, 15 rows each), so the bracketed psalms, which complete the Psalter, aren't said along with the alternative
  - Easter Day evening, `113, 114, or 118`
  - Saint Mary the Virgin, `45, or 138, 149`, and Saint Michael, `34, 150, or 104` (evening; the tables had bracketed the alternative).

The tables are otherwise as Vittv left them, minified, one line each.
