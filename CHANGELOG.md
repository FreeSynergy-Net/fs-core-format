# Changelog

## 0.1.0

The formats of the core: the parent crate `fs-core-format` (the description of a format: spec, kind and family keys, capabilities, the shared read limits) and one small crate per notation of the one command.

- `fs-core-format-target`: the target text grammar (`fs:<module>.<word>`, `fs:object/...`, `fs:program/...`, `fs:workflow/...`), strict, one text per value, bounded.
- `fs-core-format-command-line`: arguments to the command and the answer back to text lines; the written text is a reversible, canonical escape (no raw control or bidi character reaches a terminal).
- `fs-core-format-program-file`: `program.toml` (`fs-program/1`) to the program and to the command that renders it.
- `fs-core-format-markdown`: `[text](fs:...)` is an act, `![text](fs:...)` a render; every other scheme is an ordinary link; nesting is bounded.
- `fs-core-format-html`: the closed element `<fs-object target mode label>`.
- `fs-core-format`: `MagicRule` (offset, pattern of at least 2 bytes, optional mask) and the `magic` field of `FormatSpec`; `FormatSpec::faults` refuses a rule outside its bounds, more than 8 rules and magic without a byte-exact rule. A rule names no media type: a match is always the declaring format's type. Prepared with the help of an AI assistant (Claude).
- `fs-core-format-synonyms`: the standard names (CMIS, WebDAV) as synonyms of our command words, one lower-case catalog with a checked reader that folds case and never guesses; HTTP, OData and SCIM verbs are never synonyms. Prepared with the help of an AI assistant (Claude).
- `fs-core-format-reader`: the embeds of a text for a window that shows it: `read_markdown` and `read_html` give, in reading order, one `Embed` per `![text](fs:...)` or `<fs-object>` in render mode, with the label and either a `RenderRequest` (a render command) or the refusal. `Vocabulary` is the HOST's data: it says which targets the host can show, so no kind, program or word is ever named in this crate (`KnownKinds` is a ready list of kind names the host fills); a target it does not know is refused as `word-unknown` and stays in the result; an act (a link, `mode="act"`) is skipped. It names no kind itself. Rows RD-1 to RD-8.
- `fs-core-format-finding`: `find` over a bounded head (64 KiB, cut never refused), an optional name and an optional claim gives a plain `Finding`: candidates with `Evidence` (`Claim` < `Name` < `Content`), the declaring format's type and the rule that matched. The rules are the declarations handed in (`Source`: verified or not, installed or a catalog copy), never a list of the crate: only a verified declaration gives `Content`, a catalog copy is never an installed match, two declarations of one type are reported as a conflict, equal answers (ambiguous magic, a polyglot) all stay and are never ranked, and `needs_person` says when the open decision must ask (disagreement, ambiguity, a list cut at 16, a conflict). No I/O, no foreign crate. Prepared with the help of an AI assistant (Claude).
- All of them give the same command bytes (`fs-command/1`) for the same command, and depend on `fs-core-command` and `fs-core-value` only.
