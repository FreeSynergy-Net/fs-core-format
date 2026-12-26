# fs-core-format-sheet

The module sheet (`commands.toml`) as a registered format: the TEXT of a sheet in, one checked `ModuleSheet` out. Part
of the `fs-core-format` workspace; layer 0. The crate reads no file.

## What it replaces

1. The sheet types of the object host: `FieldType`, `FieldData`, `PartSource` and `KindSource` of
   `fs-core-object-host` (`module_types.rs`) are defined here. They move in one breaking release of the host: the host
   deletes its own copies and uses these, with no re-export of the old path. `Limits` stays in the host.
2. `KindSource.shared: bool` becomes `KindSource.sees: Sees` (`Owner`, `Shared`, `Flag`, `Native`); `KindSource` gains
   `key` (the sheet's kind key), `label`, `sets` (`WordSet`), `ai_access` (`AiAccess`), `extends` and `forms`.
3. Every camel-case field name of a sheet is turned into its kebab form here, once (`joinedAt` is `joined-at`); the
   host never converts a sheet name again.

The module host's reader of the generated catalog (`catalog/commands.json`) is a different file and stays.

## How a host uses it

1. The composition root reads `commands.toml` through the module host's trusted path and calls
   `fs_core_format_sheet::parse(&text)`.
2. The module host takes `sheet.commands`, `sheet.policies` and `sheet.requires` (it registers modules in `requires`
   order).
3. The object host takes `sheet.kinds` (`Vec<KindSource>`) in `register_module`: a value, never a path. It still checks
   what needs the registry or records: a reference target outside the sheet (`reference-target-unknown`), the title
   field being a text field, its own `Limits`, who may set the flag of `Sees::Flag`, the AI ceiling of `ai_access` at
   write, and that a reference points only at a target the writer can read.

## The grammar

The keys of the three module sheets that use the object layer (person, message, document) are the grammar; any other
key is refused as `key-unknown`. `basic` maps `text`, `multilineText`, `dateTime`, `flag`, `choice` and `reference`
onto the closed field types; every other word, `mediaType` among them, is `basic-unknown` and never falls back to text.
A `multiple` field is a part and needs `max` (`multiple-without-max`). `sees` is an array of tables: none or empty is
`Owner`, one `{ <flag field> = true }` is `Flag`, every other rule (`via`, `by = "memberships"`, more than one entry) is
`Native`. A field label is checked as a text key and not carried (the forms show labels).

Every refusal is a `SheetError` with a closed `Fault` (a kebab code such as `field-name-twice`) and the key path; its
display escapes the path through `fs_core_format::one_line`, so no raw byte of the sheet reaches a terminal or a log.
Bounds: 128 KiB of text, 64 kinds, 64 fields per kind, 128 commands, 32 params per command, 64 entries per other list,
256 bytes per text value, 1024 rows per part.

Written with AI assistance (Claude), reviewed by the maintainers.
