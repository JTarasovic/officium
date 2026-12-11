# Lessons from API.Bible

officium prints the lessons from the Revised Version (RV), which is in the public domain and comes with the app. A church can read them from a modern translation, such as the Contemporary English Version (CEV), through [API.Bible](https://api.bible). To do that, the church needs a key of its own, licensed for that translation. This page covers getting a key, what API.Bible's license allows, and what that means for a bulletin. [How officium meets API.Bible's terms](#how-officium-meets-apibibles-terms), at the end, is for the people who work on the app.

## Getting a key

1. Sign up at [api.bible](https://api.bible/sign-up) for the free **Starter** plan.
2. In the dashboard, set up your app and pick its Bibles. Starter allows **3 copyrighted Bibles**, and any number of public-domain and openly licensed ones.
3. Copy the API key. It's shown at the top right of the dashboard.
4. In officium, open **Settings**, paste the key under **API.bible** and choose **Save**. The **Bible** list then shows the Bibles the key is licensed for. Pick the one to read the lessons from.

The Daily Office lectionary reads from the Apocrypha. officium starts with the CEV's edition that has the Deuterocanonicals/Apocrypha (*Contemporary English Version, Second Edition, with the Deuterocanonicals/Apocrypha*). Other translations often leave those books out. Whenever the chosen Bible lacks a book, the lesson comes from the RV, and the service notes it.

Starter includes 5,000 API calls a month. officium asks for each passage once and then keeps it (see [What a bulletin may do](#what-a-bulletin-may-do)), so a parish's weekly services use a small part of that.

## Licensing

- **Non-commercial only.** The Starter plan is for non-commercial use: no ads, fees, paid subscriptions or upsells around the text. A free church bulletin is non-commercial use. API.Bible counts fundraising as commercial, apart from a simple link for giving.
- **The church's own account.** The account and its key belong to the church that uses them. Don't share the key with another parish or put it where others can read it. officium keeps it in the computer's own store for passwords, such as Windows Credential Manager or the macOS Keychain.
- **One account.** Opening extra accounts to get around the Starter plan's limits isn't allowed (terms, §9.6).

## What a bulletin may do

- **At most 100 verses** of licensed text in one document, from every lesson in it together. A lesson that would take a service past 100 verses comes from the RV instead, and the service notes it.
- **Not sent by email** (terms, §9.9). A service saved with licensed text says so. For a copy to email, choose **RV** under **Lessons** in Settings.
- **Not kept as a permanent archive** (terms, §11). Print the bulletin and use it, but don't keep a library of past bulletins with licensed text in them. officium keeps the passages it reads for 30 days at most, as the terms require.
- The text is printed as API.Bible gives it, with the translation's copyright notice and "Scripture text provided by API.Bible" at the end.

We've asked API.Bible about printing, email and archives for bulletins. This section will be updated when they answer ([#149](https://github.com/JTarasovic/officium/issues/149)).

## How officium meets API.Bible's terms

This section is for the people who work on officium. It lists each requirement by section of the terms, with where the app meets it. Changes to these parts of the code should keep them met.

| Requirement | How | Where |
| --- | --- | --- |
| The key is the church's own (§9.6) | Each user enters their own key. It's kept in the OS keychain, or in the settings file where there's no keychain, and never in the repository. Removing it deletes the passages read with it, and so does saving a different one. | [`settings.rs`](../crates/officium-core/src/settings.rs) (`Keychain::API_KEY`), [`main.rs`](../crates/officium/src/main.rs) (`on_save_key`, `on_remove_key`) |
| Content kept 30 days at most (§11) | Each passage is kept in the cache for up to 30 days and deleted when the cache is opened after that. | [`api.rs`](../crates/officium-core/src/bible/api.rs) (`Cache`, `KEEP`) |
| Kept content protected (§12) | Passages are encrypted on disk (ChaCha20-Poly1305) under a key kept in the OS keychain. Where there's no keychain, they're kept in memory for the session only. | [`api.rs`](../crates/officium-core/src/bible/api.rs) (`Cache::open`, `Cache::with`) |
| Removed when a key or Bible is withdrawn (§10, §11) | The key is checked against the Bible's metadata once a launch. A refused key deletes the whole cache, and a withdrawn Bible deletes its own passages. Offline, kept text is read only within 72 hours of the last check that passed. | [`api.rs`](../crates/officium-core/src/bible/api.rs) (`Check`, `UNCHECKED`) |
| Copyright notice and citation (§7) | Each translation's notice comes from its metadata, followed by "Scripture text provided by API.Bible" with a link. Both appear in the document and in **About**. | [`api.rs`](../crates/officium-core/src/bible/api.rs) (`Meta`, `CITATION`), [`service/mod.rs`](../crates/officium-core/src/service/mod.rs) (`acknowledgments`) |
| Fair-use reporting (FUMS) | Each lesson's FUMS tokens are reported each time it's shown or exported. | [`api.rs`](../crates/officium-core/src/bible/api.rs) (`Fums`), [`worker.rs`](../crates/officium/src/worker.rs) |
| At most 100 verses a document (§12) | Verses are counted across a document's lessons. One that would pass 100 comes from the next source. | [`propers.rs`](../crates/officium-core/src/propers.rs) (`Propers::reading`), [`api.rs`](../crates/officium-core/src/bible/api.rs) (`VERSES`) |
| Not by email (§9.9) | A saved service with licensed text says it can't be emailed. | [`worker.rs`](../crates/officium/src/worker.rs) (`saved`) |
| Text not altered (§4.1) | The text is printed as returned: its verse numbers, its headings, and the Divine Name as spelled. Only spacing is collapsed, for the layout. | [`content.rs`](../crates/officium-core/src/bible/api/content.rs) |

No text from API.Bible goes in the repository. Tests use the RV or made-up text ([AGENTS.md](../AGENTS.md)).
