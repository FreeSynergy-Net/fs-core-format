# fs-core-format-finding

Layer 0. Finds out what ONE thing could be from a bounded head (at most 64 KiB), an optional name and an optional declared
media type, and hands the result on as a plain `Finding`. It decides nothing and opens nothing.

1. `find` - pure and total: the same arguments give the same `Finding`, in any order of the declarations.
2. `Evidence` - `Claim` < `Name` < `Content`; only a verified declaration can give `Content`.
3. `Candidate` - the type of the DECLARING format (never taken from a rule or from the input), its evidence, and which rule matched
   (with whether the declaring package is installed).
4. `Finding` - `counting()` (the strongest evidence), `disagrees()`, `ambiguous()`, `needs_person()`, `more()`, `conflicts()`.

Not here, by design: no list of formats, endings or magic (the rules are the declarations of the formats, handed in), no
file or network access, no ranking of equal answers (the open decision or the person chooses), no foreign crate.

Written with AI assistance (Claude), reviewed by the maintainers.
