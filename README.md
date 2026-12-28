# fs-core-format

Small crates, one per format, each a notation of the one FreeSynergy command (`fs-core-command`).
A format checks syntax only: whether a word exists is the word registry's business, whether it is allowed the door's.

1. `fs-core-format-target`: the one `fs:` target text (word, object, program, workflow) with its params.
2. `fs-core-format-command-line`: argv to the command; the answer back as lines.
3. `fs-core-format-program-file`: `program.toml` (`fs-program/1`) to a program value and to the command that opens it.
4. `fs-core-format-synonyms`: the standard names (CMIS, WebDAV) as synonyms of our command words; the checked reader.
5. `fs-core-format-path`: the path format: the check of a member name in a folder tree and its compare key (NFC, full case fold).
6. `fs-core-format-archive`: the reading bounds of a zip container (entry count, names, ratio, real sizes while inflating, no zip64, no encryption, no nested archive); every container reader of a format package calls it before its converter.

Written with AI assistance (Claude), reviewed by the maintainers.

These crates are pure parsers and encoders with plain functions. They define no `Format` trait or registry: that trait
is moved later, by a separate step, from the kept older formats library (`src/format.rs`) into the parent crate `fs-core-format`, and these
crates implement it in place then.
