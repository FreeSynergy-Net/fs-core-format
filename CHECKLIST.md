# Checklist: fs-core-format

- [ ] Command-word synonyms: the standard names of our command words live here as one catalog of synonyms with a checked reader (names stored lower-case, read case-folded). A standard's name is a synonym only where the meaning is the same; HTTP, OData and SCIM verbs are never synonyms (a binding maps verbs to words itself); WebDAV LOCK is not `hold`; sync-collection is a report, not a word. Words: create (createDocument, createItem), get (getObject), update (updateProperties), delete (deleteObject), move (moveObject, MOVE), copy (COPY), list (getChildren), query, changes (getContentChanges), and the version words lock, checkOut, cancelCheckOut, checkIn only where the meaning fits. The canonical words stay declared by the module sheets; the contract is untouched. Rows: every synonym resolves to its canonical word with case folded; no synonym maps twice; a synonym of two words refuses at load.
- [ ] Labels of markdown and html commands are untrusted display text: one shared function of a label to show (the same escape, cut at 256 bytes at a character boundary) used by both readers, with a row of a right-to-left override label.
- [ ] Cargo.lock: regenerate from the index once the fs-core 0.1.0 crates are released, before the first push of `main`.

Prepared with the help of an AI assistant (Claude).
