# Changelog

What's new in each release of officium. A release's notes on GitHub are its section here.

## 0.6.0 (2026-12-18)

### Added

- The lessons from any Bible your API.bible key is licensed for, printed as API.bible gives them: verse numbers, headings and the Divine Name as that Bible spells it ([#161](https://github.com/JTarasovic/officium/pull/161), [#164](https://github.com/JTarasovic/officium/pull/164)), with the Bible's copyright notice, a credit to API.Bible and a Copyright section in the document ([#162](https://github.com/JTarasovic/officium/pull/162))
- A note when a saved service has API.bible text in it, which can't be emailed ([#159](https://github.com/JTarasovic/officium/pull/159))
- Instructions to copy for an AI to write a parish's own service, and officium-check to check what it writes ([#147](https://github.com/JTarasovic/officium/pull/147))
- The Windows build is signed, so Windows' Smart App Control no longer blocks it ([#166](https://github.com/JTarasovic/officium/pull/166))

### Fixed

- A document prints at most 100 verses of API.bible's text ([#158](https://github.com/JTarasovic/officium/pull/158))
- API.bible's passages are kept encrypted, under a key in the system keychain ([#160](https://github.com/JTarasovic/officium/pull/160))
- The API.bible key is checked each launch, and what's kept is deleted once the key is refused ([#163](https://github.com/JTarasovic/officium/pull/163))

## 0.5.0 (2026-12-10)

### Added

- A parish's own services: write a service in officium's format, or start from one of the book's outlines (An Order for Burial, An Order for Marriage), keep it in the services folder, and build it as any other ([#122](https://github.com/JTarasovic/officium/pull/122), [#123](https://github.com/JTarasovic/officium/pull/123), [#128](https://github.com/JTarasovic/officium/pull/128)); the guide to writing one is a click away in the window and the About box ([#127](https://github.com/JTarasovic/officium/pull/127))
- The Blessing of a Civil Marriage ([#128](https://github.com/JTarasovic/officium/pull/128))
- The Burial of the Dead, Rite One and Rite Two: the Consecration of a Grave and the Additional Prayers ([#123](https://github.com/JTarasovic/officium/pull/123), [#126](https://github.com/JTarasovic/officium/pull/126))

## 0.4.0 (2026-12-10)

### Added

- The pastoral offices: Holy Baptism ([#117](https://github.com/JTarasovic/officium/pull/117)); the Celebration and Blessing of a Marriage ([#115](https://github.com/JTarasovic/officium/pull/115)); the Burial of the Dead, Rite One ([#114](https://github.com/JTarasovic/officium/pull/114)) and Rite Two ([#113](https://github.com/JTarasovic/officium/pull/113))
- Name the people a service is for, and choose how they're spoken of: the book's forms, or a man, a woman or several people ([#112](https://github.com/JTarasovic/officium/pull/112))

## 0.3.0 (2026-12-09)

### Added

- Add the Eucharist's readings, typed in by the user ([#88](https://github.com/JTarasovic/officium/pull/88))
- Add the Holy Eucharist, Rite Two ([#89](https://github.com/JTarasovic/officium/pull/89))
- Add the Prayers of the People, Forms I–VI ([#90](https://github.com/JTarasovic/officium/pull/90))
- Add A Penitential Order, Rite Two ([#91](https://github.com/JTarasovic/officium/pull/91))
- Add the Holy Eucharist, Rite One ([#92](https://github.com/JTarasovic/officium/pull/92))

## 0.2.0 (2026-12-09)

### Added

- The rest of the daily office: Evening Prayer, Rite Two ([#64](https://github.com/JTarasovic/officium/pull/64)); Noonday ([#65](https://github.com/JTarasovic/officium/pull/65)); Compline ([#67](https://github.com/JTarasovic/officium/pull/67)); Morning ([#73](https://github.com/JTarasovic/officium/pull/73)) and Evening Prayer ([#75](https://github.com/JTarasovic/officium/pull/75)), Rite One
- The ASV, bundled beside the RV ([#58](https://github.com/JTarasovic/officium/pull/58))

### Fixed

- The closing line of a service no longer ends up alone on the last page ([#72](https://github.com/JTarasovic/officium/pull/72))
- The Psalter's quotation marks print curly ([#71](https://github.com/JTarasovic/officium/pull/71))
- The preview draws the page to fit, so the text is sharp ([#70](https://github.com/JTarasovic/officium/pull/70))

## 0.1.0 (2026-12-09)

The first release: Morning Prayer, Rite Two, for any day, as a PDF (Letter, or a half-letter booklet) or a Word document, with the day's propers, the lessons from the RV or the CEV, and the hymns, sermon and choices filled in.
