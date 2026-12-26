# Changelog

## 0.1.0

The formats of the core: the parent crate `fs-core-format` (the description of a format: spec, kind and family keys, capabilities, the shared read limits) and one small crate per notation of the one command.

- `fs-core-format-target`: the target text grammar (`fs:<module>.<word>`, `fs:object/...`, `fs:program/...`, `fs:workflow/...`), strict, one text per value, bounded.
- `fs-core-format-command-line`: arguments to the command and the answer back to text lines; the written text is a reversible, canonical escape (no raw control or bidi character reaches a terminal).
- `fs-core-format-program-file`: `program.toml` (`fs-program/1`) to the program and to the command that renders it.
- `fs-core-format-markdown`: `[text](fs:...)` is an act, `![text](fs:...)` a render; every other scheme is an ordinary link; nesting is bounded.
- `fs-core-format-html`: the closed element `<fs-object target mode label>`.
- `fs-core-format-synonyms`: the standard names (CMIS, WebDAV) as synonyms of our command words, one lower-case catalog with a checked reader that folds case and never guesses; HTTP, OData and SCIM verbs are never synonyms. Prepared with the help of an AI assistant (Claude).
- All of them give the same command bytes (`fs-command/1`) for the same command, and depend on `fs-core-command` and `fs-core-value` only.
