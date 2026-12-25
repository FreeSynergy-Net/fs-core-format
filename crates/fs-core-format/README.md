# fs-core-format

The parent crate of the format family (layer 0): plain values only.

1. `FormatSpec` (with `SpecFault`) - what a package declares about one format; `Ending`, `Openness`, `FeatureName`, `KindKey`.
2. `FamilyKey`, `NodeKey`, `Capability`, `FormatNode` - the words a declaration uses to attach to the format graph.
3. `ReadLimits` - the one shared bounds shape of a reading; `LeftOut` - what a reading or a write could not carry.

Not here, by design: the graph and its writer (they go to the registry crate), the `Format` trait (waits for the object
model and the time crate), the directory and its signing proof (the real signing goes to the door crate). The sibling
crates `fs-core-format-target`, `-command-line` and `-program-file` are notations of the one command.

Known temporary dependency: `fs-core-types` (c6 path) for `MediaType` and the checked-name trait, until the shared names and
`ObjectId` have their home.

Written with AI assistance (Claude), reviewed by the maintainers.
