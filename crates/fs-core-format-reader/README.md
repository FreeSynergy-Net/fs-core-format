# fs-core-format-reader

The reader of embedded objects in a text, for a window that shows a text (a note, a page, a message) and must put the object a person pointed at into it: `![text](fs:object/Task/<id>)` in markdown and `<fs-object target="fs:object/Task/<id>">` in html. It reads with the same two formats as everything else (`fs-core-format-markdown`, `fs-core-format-html`), so one notation gives one command, and it hands back, in reading order, one item per embed: the label and either a [`RenderRequest`] (a command in render mode) or the refusal that says why not.

It does not know what a task is. Which kinds, programs or words a host can show is data the host hands in (`Vocabulary`; `KnownKinds` is the list of kind names); a target the vocabulary does not know is refused with `word-unknown`, the item stays in the result, and the rest of the text is still read. A link (`[text](fs:...)`) and an element in act mode are not embeds: acting is a person's click after a confirm, never part of showing a text, so they are skipped. The reader never renders, never acts and never fetches; the host takes the request to the object host.

Developed with AI participation (Claude Code, Anthropic).
