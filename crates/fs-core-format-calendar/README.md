# fs-core-format-calendar

The calendar format: an iCalendar (RFC 5545) or JSCalendar (RFC 8984) text becomes neutral typed values (`Event`, `Task`, `CalendarGroup`, the JSCalendar Group object), and the values become text again. Import and export only: this crate never knows a sheet; each module maps the values to its own typed columns, and the JSON or ics text is never the storage.

What a value cannot hold is listed in the loss report (`LeftOut`), never dropped silently. A calendar text is untrusted input: the caps run before the foreign parser (`calcard`, wrapped, not rebuilt) and every refusal has a fixed code without parser text or input bytes.

**Dependency pull:** the wrapped `calcard` brings its parser stack (`mail-parser`, `mail-builder`, `chrono`, `chrono-tz`, `jmap-tools`, `serde`) into the lock, about 470 lines; it is the price of not rebuilding the two notations. Card: minimal features once calcard allows it.

**State: reader and writer.** The reader of both notations and the iCalendar writer (`write_ical`), with the time members (start, due, duration, estimated effort) as the values `WallTime`, `Zone` and `Span` of `fs-core-time`; recurrence is not carried yet and is named in the loss report.

Developed with AI participation (Claude Code, Anthropic).
