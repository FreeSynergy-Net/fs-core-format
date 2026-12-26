# Checklist: fs-core-format

- [ ] Version words and the retention hold get synonyms when their canonical words are defined.
- [ ] fs-core-format-finding: a weaker answer that is a declared sub-class of the counting type (a markdown name over plain text bytes) still counts as a disagreement; it agrees once `FormatSpec` declares sub-classes.
- [ ] Module sheet wave: the object host (`fs-core-object-host`) deletes `FieldType`, `FieldData`, `PartSource` and `KindSource` from `module_types.rs` and takes them from `fs-core-format-sheet` (no re-export, consumers in the same wave); the module host (`fs-core-module`) reads no sheet itself: it takes the `ModuleSheet` from `fs_core_format_sheet::parse` and hands `kinds` to the object host (its reader of the generated `catalog/commands.json` stays). The object host evaluates `Sees::Via` on every read path (membership `link` = the record's container, `who` = the person, the window `from <= at < until` read against its clock unless the read-only `unless` flag is set; unseen = missing) and keeps `Sees::Native` owner-only. Sheet data fixes: message `author` target `Person`; document `mediaType` a choice, `sees` an array, `labels` with `max`; person `people` needs `names`, a `published` flag field and a `max` on every `multiple` field.
- [ ] Cargo.lock: regenerate from the index once the fs-core 0.1.0 crates are released, before the first push of `main`.

Prepared with the help of an AI assistant (Claude).
