# fs-core-format

The parent crate of the format family (layer 0): plain values only.

1. `FormatSpec` (with `SpecFault`) - what a package declares about one format; `Ending`, `Openness`, `FeatureName` (the kind key of a shape is `fs_core_value::KindKey`).
2. `FamilyKey`, `NodeKey`, `Capability`, `FormatNode` - the words a declaration uses to attach to the format graph.
3. `MagicRule` (with `MagicFault`) - one declared rule by which the bytes of a file say they are the format: at an offset these bytes (a pattern of at least `MAGIC_PATTERN_MIN` = 2 bytes). The rule has no media type: a match always names the type of the declaring `FormatSpec`. `FormatSpec::faults` refuses a rule outside its bounds, more than 8 rules, and a spec that declares magic without one byte-exact rule.
4. `ReadLimits` - the one shared bounds shape of a reading; `LeftOut` - what a reading or a write could not carry.

Not here, by design: the graph and its writer (they go to the registry crate), the `Format` trait (waits for the object
model and the time crate), the directory and its signing proof (the real signing goes to the door crate). The sibling
crates `fs-core-format-target`, `-command-line` and `fs-format-fsp` are notations of the one command.

Written with AI assistance (Claude), reviewed by the maintainers.
