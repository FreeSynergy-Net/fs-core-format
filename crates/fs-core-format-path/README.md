# fs-core-format-path

See the crate documentation (`cargo doc`). Part of the `fs-core-format` workspace; layer 0.

Limits: U+200C, U+200D and U+FE0F are refused in member names, so emoji variation sequences cannot be member names in
the Portable format. `ICU4X_RELEASE` names the one ICU4X release (fixed by the committed lock) that normalization, case fold and properties come from; ICU4X exposes no Unicode version constant.

The Portable format also refuses the characters `: * ? " < > |` and the Windows device names (`CON`, `PRN`, `AUX`, `NUL`,
`COM1`-`COM9`, `LPT1`-`LPT9`, case-insensitive, with or without an extension) through `PathFormat::check`; `check_name`
and `key` stay format-independent. A whole path's length is the host's bound, not the name's.
