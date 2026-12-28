# fs-core-format

The shared words of the format kind (a top kind): what a package declares about a format (`FormatSpec` and its checked words), the node of the format graph, the bounds of one reading and what was left out. Plain values and the one `Format` contract; no notation and no reader of a concrete text.

Every notation and package is its own repo `fs-format-<name>` (target, command-line, mcp, html, synonyms, fsp, toml, commonmark, finding, reader, ...) and depends on this crate, never the reverse (RULING-core-scope section 12).

Written with AI assistance (Claude), reviewed by the maintainers.
