# The Prayer Book's texts

The BCP 1979's Psalter, canticles and collects, in KDL: the format of the services (`docs/services.md`), read by `src/texts.rs`.

- `psalter.kdl`: the 150 psalms (pp. 585–808), with their Latin titles and their parts (Psalm 119's twenty-two, the two of Psalms 18, 37, 78, 89, 105, 106 and 107)
- `canticles.kdl`: the canticles of Morning and Evening Prayer, 1–7 in Rite One (pp. 47–53) and 8–21 in Rite Two (pp. 85–96)
- `collects.kdl`: the contemporary collects of the church year and the Holy Days (pp. 211–246), each under its day's name (`advent-1`, `st-john`), with the alternatives printed "or this"; and of those for Various Occasions, At Baptism (p. 254), which Holy Baptism names (`at-baptism`)
- `collects-traditional.kdl`: the traditional collects (pp. 159–210), the same way and under the same names

A psalm or canticle is written as the book prints it: a line ending in `*` ends a verse's first half, indented lines are its second half, a psalm's verses begin with their numbers, and a blank line starts a new stanza.

## Where it comes from

The words are [Vittv/bcp](https://github.com/Vittv/bcp)'s (`src/lib/content/vendor/bcp1979/` at `21d1f9e`), from the public-domain *Book of Common Prayer (1979) E-text Edition* of 1993 (their `PROVENANCE.md`). Vittv's data is MIT licensed: `LICENSE-MIT-vittv` (© 2026 Vittv). Its notice is in `THIRD-PARTY-NOTICES.txt`, from `packaging/notices.txt`.

The E-text keeps the words but not the printed lines, so the layout (the asterisks and line breaks, the stanzas, the Latin titles, the psalms' parts and the canticles' sections) was taken from [bcponline.org](https://www.bcponline.org/), word for word where the two agree. `cargo xtask import` did this once; since then these files are the text, corrected by hand.

## How it's checked

`cargo xtask check` compares every text, word by word and line by line (and each service's own text, in `services/`, word by word), with two transcriptions of the printed book: Wikisource's (*Book of common prayer (TEC, 1979).pdf*, page by page) and bcponline's. It fetches them into `target/witnesses/` (they're never committed) and fails on any difference that isn't settled in `differences.kdl`, which lists where a witness is wrong and why. `--refresh` fetches them again; `--offline` never fetches.

In CI the pages are fetched only by the Texts workflow's scheduled run, twice a week (`cargo xtask fetch`), and saved to the Actions cache; pull requests and pushes check offline against the latest saved. A page that can't be fetched again keeps the copy saved before, with a warning (and a site that doesn't answer isn't asked for the rest of its pages): `fetch` fails only for a page with no copy at all, after fetching the rest. To check against fresh pages now: `gh workflow run texts.yml`. The pages of texts still to be written are fetched too (`COMING_WIKISOURCE` and `COMING_BCPONLINE` in `crates/xtask/src/check.rs`), so a new text's pull request is checked in CI with the rest.

Where the three disagree, the scans of the printed book on Wikisource settle it (the PDF's pages are the book's).

## Our corrections

Every one agreed by both witnesses or settled against the scans. Where the scans settled it, bcponline (and so our layout) was often wrong with the E-text: two transcriptions agreeing isn't proof.

- **Psalter, the E-text's words:** 9:7 "his throne" ("this"); 71:4 "from the clutches" ("from of"); 72:2 "with justice;"; 78:27 and 148:10 "wingèd birds"; 78:58 "They grieved" ("The"); 80:16 "the son of man" ("and"); 83:11 "Zeëb"; 89:19 "in a vision"; 91:13 "the lion and adder"; 105:9 "Isaac" ("Issac"); 116:6 "O my soul,"; 135:11 "the king of Bashan … the kingdoms of Canaan" (swapped); 150:3 "praise him with lyre". The E-text's headings ("Second Day: Morning Prayer", "Book Two") were taken off the verses they followed.
- **Psalter, against the scans:** 9:6 "ploughed"; 9:17 "peoples"; 22:26 "shall bow"; 35:13 "fasting;"; 38:13 "mute and do not open"; 42:4 "these things:"; 55:16 "alive into the grave"; 60:9 "into Edom"; 72:1 "the King's Son"; 78:58 "and provoked"; 86:9 "All nations"; 89:18 "the Holy One"; 106:48 "from everlasting and to everlasting"; 115:6 "ears, but"; 118:10 "the name of the LORD"; 118:25 "Hosannah, LORD, hosannah!"; 135:1 "servants of the LORD,". The Latin titles of Psalms 22, "Deus, Deus meus", and 109, "Deus, laudem". Line breaks in 7:9 and 88:16, and none in 48:2 and 56:12, where the book turns a long line over.
- **Canticles:** 1, three lines missing from section III; 2, "Blessed art thou" five times ("are") and "the Name of thy Majesty"; 6, "good will towards men" ("mean") and "Gloria in excelsis"; 9, "Sing the praises"; 12, "flakes of snow." and "Winter and summer"; 13, "your holy Name", "your temple" ("you"); 14, "Prayer of Manasseh, 1-2…"; 17, "Nunc dimittis"; 18, "Revelation 4:11; 5:9-10, 13"; 20, "the sin of the world;" and "the right hand of the Father;"; 21, "You are the Lord: we acclaim you;".
- **Collects:** the alternatives for Christmas Day, Easter Day, Ascension Day and Pentecost, missing from the E-text; Proper 2, "for ever. Amen."; Saint Andrew, "your holy Word"; the Holy Innocents, a doubled comma; "All Saints' Day".
- **Collects, traditional:** the same four days' alternatives, missing from the E-text; "All Saints' Day". bcponline's traditional collects are wrong in eighteen places the scans settle (`differences.kdl`).
- **Morning Prayer, Rite One** (`services/morning-prayer-1.kdl`), against the scans where both witnesses are wrong: "seek those things" (Colossians 3:1), "in spirit and in truth; for" (John 4:23), "sacrificed for us, *" (Christ our Passover).
- **Evening Prayer, Rite One** (`services/evening-prayer-1.kdl`), against the scans where both witnesses are wrong: "unto thee, and hast promised" (A Prayer of St. Chrysostom).
- **The Holy Eucharist, Rite Two** (`services/eucharist-2.kdl`, its Holy Communion in `services/parts/holy-communion-2.kdl`), against the scans where both witnesses are wrong: "offered himself in obedience" (Prayer A, p. 362), "Drink this, all of you. This is my Blood" (Prayer D, p. 374), "the source of light and life; you made us" (p. 377), "the multitude of your saints, you have surrounded us" (p. 380), "our great High Priest, in whom" (p. 381).
- **The Prayers of the People** (`services/parts/prayers-of-the-people.kdl`), against the scans where both witnesses are wrong: "the loving kindness of God" (Form I, p. 383).
- **The Burial of the Dead, Rite One** (`services/burial-1.kdl`), against the scans where both witnesses are wrong: "the saints in light through the merits" (the Additional Prayers, `services/parts/burial-prayers-1.kdl`, p. 489).
- **The Burial of the Dead, Rite Two** (`services/burial-2.kdl`), against the scans where both witnesses are wrong: "entrust *N.*, to your never-failing care" (p. 494), and *their* in "overwhelmed by *their* loss" a form, as the book's italics have it (p. 494); "everlasting glory, through Jesus Christ" (the Additional Prayers, `services/parts/burial-prayers-2.kdl`, p. 503).
