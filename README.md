# fs-format

Small crates, one per format, each a notation of the one FreeSynergy command (`fs-core-command`).
A format checks syntax only: whether a word exists is the word registry's business, whether it is allowed the door's.

1. `fs-format-command-line`: The command-line format: argv to the one Command, and the answer back as text lines.
2. `fs-format-finding`: What is found out about one thing from a bounded head, a name and a claim: the evidence of each answer, the candidates and the plain Finding the open decision reads. Pure; the rules are the declarations of the formats, never a list of ours.
3. `fs-format-html`: The html format: the element <fs-object target=... mode=...> gives the one Command.
4. `fs-format-commonmark-links`: The markdown format: [text](fs:...) is an act, ![text](fs:...) is a render; both give the one Command.
5. `fs-format-mcp`: The MCP tool call as a notation of the one command: a tool name and a JSON object of text and list arguments give the one Command.
6. `fs-object-path`: The path format: how the names of members in a folder tree are checked and compared.
7. `fs-format-reader`: The reader of embedded objects in a text: ![text](fs:...) and <fs-object> by the same formats as the starter, giving a render command for the target, never knowing what a task is.
8. `fs-format-synonyms`: The standard names (CMIS, WebDAV) as synonyms of our command words: one catalog and its checked reader.
9. `fs-format-target`: The one target text of FreeSynergy commands (fs:module.word, fs:object/kind/id, fs:program/name, fs:workflow/name) and its parameters: parse and write, syntax only.
10. `fs-format-toml`: The one reader of TOML text that starts with its format key: the first key is `format` with the expected value, then a typed struct of the caller, refused as a whole.
11. `fs-workflow-notation`: The step of a workflow as a notation of the one command: the call of a step (function:version@namespace) and its arguments, texts, lists and references, give the one Command.
12. `fs-format`: The shared words of FreeSynergy formats: what a package declares about a format (FormatSpec and its checked words), the node of the format graph, the bounds of one reading and what was left out. Plain values; the notations are the sibling crates fs-format-*.
13. `fs-format-fsp`: The FreeSynergy.Program format (fsp/1): one file type with two roles, the program description and the module sheet, text to one checked value.

Written with AI assistance (Claude), reviewed by the maintainers.

These crates are pure parsers and encoders with plain functions. The parent crate `fs-format` holds the shared words of formats (the declaration of a format, the node of the format graph, the bounds of one reading); a format crate is a notation of the one command and keeps no registry of its own.
