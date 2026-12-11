# The Bible

The text of the lessons when there's no API.bible key, or when the Bible chosen on API.bible doesn't have them: shipped in the app, so a service can be made offline. Read by `src/bible/`.

- `rv/`: the Revised Version with the Apocrypha (NT 1881, OT 1885, Apocrypha 1895), a USFM file a book (`ISA.usfm`), the 80 books eBible has
- `asv/`: the American Standard Version (1901), the 66 books of the Old and New Testaments. It has no Apocrypha: the source "ASV, then RV" reads those lessons from the RV, labeled as fallen back ("Baruch 3:1–8 (RV)")

The KJV isn't shipped: in the United Kingdom its rights are vested in the Crown, and the Crown's patentee, Cambridge University Press, asks for permission for anything beyond liturgical use of up to 500 verses. Shipping the whole text is beyond that, and a download from GitHub can't be kept out of the UK.

## Where it comes from

- [eBible.org's `eng-rv`](https://ebible.org/eng-rv/), `eng-rv_usfm.zip` from source files dated 2026-12-07. In the public domain: "This work is in the Public Domain. You may copy and use it freely."
- [eBible.org's `eng-asv`](https://ebible.org/eng-asv/), `eng-asv_usfm.zip` from source files dated 2026-12-07. In the public domain.

`cargo xtask import rv` (or `asv`) downloads it and cuts each book down to its text: the chapters, the verses, the paragraphs (`\p`, `\m`; an indented paragraph, `\pi1`, becomes `\p`), the lines of poetry (`\q1`, `\q2`; `\q3` becomes `\q2`) and the breaks between stanzas (`\b`). It leaves out the Strong's numbers on the words, the notes and cross references, the headings (the ASV's Hebrew letters in Psalm 119 among them), the psalms' titles, the introductions and the front matter. The markers for words supplied in translation (italic in print), Selah, a book's title, the name of God and the words of Jesus come off, and their words stay. Run it again to take a new release from eBible.

eBible's RV keeps few of the printed book's paragraphs: most chapters are one paragraph. Poetry is set out in lines chiefly in the Psalms, Wisdom and Ecclesiasticus; Job, Proverbs and the prophets are prose. The ASV keeps its paragraphs, and sets out the Psalms, Job and Proverbs in lines; the prophets are prose.

## How a lesson is read

The office lectionary cites lessons as the BCP prints them (`"Isa 62:6–7, 10–12"`, `"Gen 14:(1–7)8–24"`), and the RV and the ASV number verses as the KJV does. So:

- Part of a verse ("4b", "33a") is read as the whole verse.
- Verses in parentheses, which may be left out, are read.
- Where a span runs past the end of the translation's chapter, it ends with the chapter: 3 John 1–15, whose last verse is 14 in the RV.
- A gap in a lesson starts a new paragraph.

A test reads every lesson of the lectionary, both years and the Holy Days, from the RV, and every one outside the Apocrypha from the ASV.
