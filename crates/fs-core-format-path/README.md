# fs-core-format-path

See the crate documentation (`cargo doc`). Part of the `fs-core-format` workspace; layer 0.

Limits: U+200C, U+200D and U+FE0F are refused in member names, so emoji variation sequences cannot be member names in
the Portable format. `data_stamp()` (`v1:` and 16 hex digits; FNV-1a 64 of the NFC, full case fold and Default_Ignorable data of every code point, a full sweep; not
cryptographic, it only detects change) is what a host that stores keys keeps next to them and compares at start: when it
differs, the Unicode data or the key rules moved and every stored key must be re-keyed.

The Portable format also refuses the characters `: * ? " < > |` and the Windows device names (`CON`, `PRN`, `AUX`, `NUL`,
`COM1`-`COM9`, `LPT1`-`LPT9`, case-insensitive, with or without an extension) through `PathFormat::check`; `check_name`
and `key` stay format-independent. A whole path's length is the host's bound, not the name's.
