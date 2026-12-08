# The Bible

The text of the lessons when there's no API.bible key, or when the CEV doesn't have them: shipped in the app, so a service can be made offline. Read by `src/bible/`.

- `rv/`: the Revised Version with the Apocrypha (NT 1881, OT 1885, Apocrypha 1895), a USFM file a book (`ISA.usfm`), the 80 books eBible has

## Where it comes from

[eBible.org's `eng-rv`](https://ebible.org/eng-rv/), `eng-rv_usfm.zip` from source files dated 2026-12-07. In the public domain: "This work is in the Public Domain. You may copy and use it freely."

`cargo xtask import rv` downloads it and cuts each book down to its text: the chapters, the verses, the paragraphs (`\p`, `\m`), the lines of poetry (`\q1`, `\q2`) and the breaks between stanzas (`\b`). It leaves out the Strong's numbers on the words, the notes and cross references, the headings, the psalms' titles and the introductions. The markers for words supplied in translation (italic in the printed RV), Selah and a book's title come off, and their words stay. Run it again to take a new release from eBible.

eBible's RV keeps few of the printed book's paragraphs: most chapters are one paragraph. Poetry is set out in lines chiefly in the Psalms, Wisdom and Ecclesiasticus; Job, Proverbs and the prophets are prose.

## How a lesson is read

The office lectionary cites lessons as the BCP prints them (`"Isa 62:6–7, 10–12"`, `"Gen 14:(1–7)8–24"`), and the RV numbers verses as the KJV does. So:

- Part of a verse ("4b", "33a") is read as the whole verse.
- Verses in parentheses, which may be left out, are read.
- Where a span runs past the end of the RV's chapter, it ends with the chapter: 3 John 1–15, whose last verse is 14 in the RV.
- A gap in a lesson starts a new paragraph.

A test reads every lesson of the lectionary, both years and the Holy Days, from the RV.
