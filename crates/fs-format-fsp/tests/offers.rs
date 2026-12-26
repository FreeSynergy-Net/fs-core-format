//! The offers of a kind derived from its sheet: the words of its sets and parts, the readable fields with their value kind,
//! the parts, and the rule that nothing is typed twice.

mod common;

use std::collections::BTreeSet;

use common::{sheet, with_kind, with_parts};
use fs_format_fsp::{
    FieldType, KindOffers, KindSource, PART_READ_WORDS, PART_WRITE_WORDS, SET_WORDS, VALUE_KINDS,
    offers_of, parse_module, value_kind,
};

const DOCUMENT: &str = include_str!("sheets/document-8d98e1e.toml");
const MESSAGE: &str = include_str!("sheets/message-e4a4df1.toml");

/// The document sheet with the data fixes the format asks for (`mediaType` a choice, `sees` an array, `max` on `labels`), the
/// same three as the real-sheet rows of `sheets.rs`.
fn document_fixed() -> String {
    DOCUMENT
        .replace(
            "basic = \"mediaType\",",
            "basic = \"choice\", choices = [\"commonmark\"],",
        )
        .replace(
            "sees = { via = \"author\" }",
            "sees = [{ via = \"author\" }]",
        )
        .replace("multiple = true,", "multiple = true, max = 32,")
}

fn kind_named(text: &str, name: &str) -> KindSource {
    // the fixtures are the real files of the module repos without the fsp header: it is put in front here
    parse_module(&format!("format = \"fsp/1\"\nrole = \"module\"\n{text}"))
        .expect("a real sheet")
        .kinds
        .into_iter()
        .find(|kind| kind.kind == name)
        .expect("the kind")
}

fn first(text: &str) -> KindSource {
    parse_module(text).expect(text).kinds.remove(0)
}

fn words(offers: &KindOffers) -> Vec<&str> {
    offers.words.iter().map(String::as_str).collect()
}

fn item_words(offers: &KindOffers) -> Vec<&str> {
    offers
        .words
        .iter()
        .map(String::as_str)
        .filter(|word| word.starts_with("item"))
        .collect()
}

fn part(extra: &str) -> String {
    with_parts(&format!(
        "{{ name = \"lines\", max = 5, {extra} field = [ {{ name = \"text\", basic = \"text\" }}, {{ name = \"qty\", basic = \"integer\", read_only = true }} ] }}"
    ))
}

#[test]
fn a_real_sheet_gives_its_words_fields_and_parts() {
    let writing = offers_of(&kind_named(&document_fixed(), "Writing"));
    assert_eq!(writing.kind, "Writing");
    assert_eq!(writing.version, 1);
    // records, trash and versions; the `labels` part is written by the generic words, so it adds the part words
    assert_eq!(
        words(&writing),
        [
            "create",
            "delete",
            "get",
            "item.move",
            "item.put",
            "item.remove",
            "items",
            "items_apply",
            "list",
            "restore",
            "update",
            "versions"
        ]
    );
    for (name, kind) in [
        ("name", "text"),
        ("content", "free-text"),
        ("author", "ref"),
    ] {
        assert_eq!(
            writing.fields.get(name).map(String::as_str),
            Some(kind),
            "{name}"
        );
    }
    // a read-only field is still readable
    assert!(writing.fields.contains_key("media-type"));
    assert_eq!(
        writing.fields.get("media-type").map(String::as_str),
        Some("choice")
    );
    let labels = &writing.parts["labels"];
    assert_eq!(labels.max, 32);
    assert_eq!(labels.fields.get("value").map(String::as_str), Some("text"));
    assert!(labels.ordered);
    assert!(writing.views.is_empty());
}

#[test]
fn the_sets_of_a_real_sheet_decide_the_words() {
    let message = offers_of(&kind_named(MESSAGE, "Message"));
    assert_eq!(words(&message), ["delete", "restore"]);
    let conversation = offers_of(&kind_named(MESSAGE, "Conversation"));
    assert_eq!(
        words(&conversation),
        ["create", "delete", "get", "list", "restore", "update"]
    );
    assert_eq!(
        conversation.fields.get("form").map(String::as_str),
        Some("choice")
    );
    let membership = offers_of(&kind_named(MESSAGE, "Membership"));
    assert!(membership.words.is_empty());
    assert!(!membership.fields.is_empty());
}

#[test]
fn changing_a_set_in_the_sheet_changes_the_words() {
    let sets = |list: &str| format!("sets = [{list}]");
    let one = |set: &str| format!("{{ set = \"{set}\", version = 1 }}");
    let cases = [
        (vec![], vec![]),
        (vec!["records"], vec!["create", "get", "list", "update"]),
        (vec!["records.read"], vec!["get", "list"]),
        (vec!["records.trash"], vec!["delete", "restore"]),
        (vec!["records.versions"], vec!["versions"]),
        (
            vec!["records", "records.read"],
            vec!["create", "get", "list", "update"],
        ),
    ];
    for (names, expected) in cases {
        let list = names.iter().map(|n| one(n)).collect::<Vec<_>>().join(", ");
        let offers = offers_of(&first(&with_kind(&sets(&list))));
        assert_eq!(words(&offers), expected, "{names:?}");
    }
}

#[test]
fn a_kind_that_gains_a_word_gains_it_in_the_offer_and_the_version_shows() {
    let before = offers_of(&first(&with_kind(
        "version = 1\nsets = [{ set = \"records\", version = 1 }]",
    )));
    let after = offers_of(&first(&with_kind(
        "version = 2\nsets = [{ set = \"records\", version = 1 }, { set = \"records.trash\", version = 1 }]",
    )));
    assert_eq!(before.version, 1);
    assert_eq!(after.version, 2);
    let gained: BTreeSet<_> = after.words.difference(&before.words).cloned().collect();
    assert_eq!(
        gained,
        BTreeSet::from(["delete".to_owned(), "restore".to_owned()])
    );
    assert!(before.words.is_subset(&after.words));
}

#[test]
fn a_native_only_part_is_read_but_not_written() {
    let with_records = |extra: &str| {
        part(extra).replacen(
            "[[kinds]]\n",
            "[[kinds]]\nsets = [{ set = \"records\", version = 1 }]\n",
            1,
        )
    };
    let open = offers_of(&first(&with_records("")));
    let closed = offers_of(&first(&with_records("native_only = true,")));
    assert_eq!(
        item_words(&open),
        [
            "item.move",
            "item.put",
            "item.remove",
            "items",
            "items_apply"
        ]
    );
    assert_eq!(item_words(&closed), ["items"]);
    // only the words of the part differ
    let (open, closed) = (&open.parts["lines"], &closed.parts["lines"]);
    assert_eq!(
        (open.max, &open.fields, open.ordered),
        (closed.max, &closed.fields, closed.ordered)
    );
}

#[test]
fn a_part_offers_its_max_its_fields_and_its_order() {
    let offers = offers_of(&first(&part("")));
    let lines = &offers.parts["lines"];
    assert_eq!(lines.max, 5);
    assert_eq!(lines.fields.len(), 2);
    assert_eq!(lines.fields["text"], "text");
    assert_eq!(lines.fields["qty"], "int");
    assert!(lines.ordered);
}

#[test]
fn a_retired_field_is_not_offered() {
    let field = |extra: &str| {
        sheet(
            "",
            "version = 3",
            &[&format!("{{ name = \"old\", basic = \"text\"{extra} }}")],
            "",
        )
    };
    for (extra, offered) in [
        ("", true),
        (", retired_in = 2", false),
        (", retired_in = 3", false),
    ] {
        let offers = offers_of(&first(&field(extra)));
        assert_eq!(offers.fields.contains_key("old"), offered, "{extra}");
        assert!(offers.fields.contains_key("title"));
    }
}

#[test]
fn every_field_type_has_a_value_kind() {
    let all = [
        (FieldType::Text, "text"),
        (FieldType::FreeText, "free-text"),
        (FieldType::Int, "int"),
        (FieldType::Name, "name"),
        (FieldType::Bool, "bool"),
        (FieldType::Utc, "utc"),
        (FieldType::Date, "date"),
        (FieldType::Local, "local"),
        (FieldType::Real, "real"),
        (FieldType::Iri, "iri"),
        (FieldType::Ref, "ref"),
        (FieldType::Enum(vec!["a".into()]), "choice"),
    ];
    // a variant added to `FieldType` without a row here fails to compile in `value_kind` (no wildcard) and, with the
    // exhaustive match below, here
    for (field_type, word) in &all {
        match field_type {
            FieldType::Text
            | FieldType::FreeText
            | FieldType::Int
            | FieldType::Name
            | FieldType::Bool
            | FieldType::Utc
            | FieldType::Date
            | FieldType::Local
            | FieldType::Real
            | FieldType::Iri
            | FieldType::Ref
            | FieldType::Enum(_) => {}
        }
        assert_eq!(value_kind(field_type), *word);
        assert!(VALUE_KINDS.contains(word));
    }
    let used: BTreeSet<_> = all.iter().map(|(_, word)| *word).collect();
    assert_eq!(used, VALUE_KINDS.iter().copied().collect());
}

#[test]
fn the_same_source_gives_an_equal_value_in_a_stable_order() {
    let source = kind_named(&document_fixed(), "Writing");
    let (one, two) = (offers_of(&source), offers_of(&source));
    assert_eq!(one, two);
    let sorted: Vec<_> = one.words.iter().cloned().collect();
    let mut again = sorted.clone();
    again.sort();
    assert_eq!(sorted, again);
    let keys: Vec<_> = one.fields.keys().cloned().collect();
    let mut again = keys.clone();
    again.sort();
    assert_eq!(keys, again);
}

#[test]
fn an_empty_kind_does_not_panic() {
    let mut source = first(&with_kind(""));
    source.fields.clear();
    source.sets.clear();
    source.parts.clear();
    let offers = offers_of(&source);
    assert!(offers.words.is_empty() && offers.fields.is_empty() && offers.parts.is_empty());
    assert_eq!(offers.version, source.version);
}

#[test]
fn the_set_to_words_table_is_the_only_one() {
    assert_eq!(SET_WORDS.len(), 4);
    assert_eq!(PART_READ_WORDS, ["items"]);
    assert_eq!(PART_WRITE_WORDS.len(), 4);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(dir).expect("src") {
        let path = entry.expect("entry").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).expect("source");
        if name != "offers.rs" {
            assert!(
                !text.contains("\"item.put\"") && !text.contains("\"restore\""),
                "{name} holds a word of the table"
            );
        }
    }
}

#[test]
fn the_part_words_follow_the_sets() {
    let kind = |sets: &str, extra: &str| {
        let text = part(extra).replacen("[[kinds]]\n", &format!("[[kinds]]\nsets = [{sets}]\n"), 1);
        offers_of(&first(&text))
    };
    let set = |name: &str| format!("{{ set = \"{name}\", version = 1 }}");
    // a read-only kind (only the Read set) offers the read word of its part and no write word
    assert_eq!(item_words(&kind(&set("records.read"), "")), ["items"]);
    // a kind with Records offers the write words of a part that is not native-only
    assert_eq!(
        item_words(&kind(&set("records"), "")),
        [
            "item.move",
            "item.put",
            "item.remove",
            "items",
            "items_apply"
        ]
    );
    // native-only stays read-only even with Records
    assert_eq!(
        item_words(&kind(&set("records"), "native_only = true,")),
        ["items"]
    );
    // no set that reads: no part word at all (trash and versions alone do not read)
    for sets in [String::new(), set("records.trash"), set("records.versions")] {
        assert!(item_words(&kind(&sets, "")).is_empty(), "{sets}");
    }
}

#[test]
fn a_part_offers_its_own_words_and_the_kind_holds_the_union() {
    let kind = |sets: &str, extra: &str| {
        let text = part(extra).replacen("[[kinds]]\n", &format!("[[kinds]]\nsets = [{sets}]\n"), 1);
        offers_of(&first(&text))
    };
    let records = "{ set = \"records\", version = 1 }";
    let read = "{ set = \"records.read\", version = 1 }";
    let open = kind(records, "");
    let lines = &open.parts["lines"];
    let own: Vec<_> = lines.words.iter().map(String::as_str).collect();
    assert_eq!(
        own,
        [
            "item.move",
            "item.put",
            "item.remove",
            "items",
            "items_apply"
        ]
    );
    assert!(lines.words.is_subset(&open.words));
    assert!(open.words.contains("create"));
    let closed = kind(records, "native_only = true,");
    assert_eq!(
        closed.parts["lines"].words,
        BTreeSet::from(["items".to_owned()])
    );
    assert_eq!(
        kind(read, "").parts["lines"].words,
        BTreeSet::from(["items".to_owned()])
    );
    assert!(kind("", "").parts["lines"].words.is_empty());
    // the kind words are exactly the set words plus the union of the part words
    let union: BTreeSet<_> = open
        .parts
        .values()
        .flat_map(|p| p.words.iter().cloned())
        .collect();
    assert!(union.is_subset(&open.words));
}

#[test]
fn the_read_only_fields_are_carried_for_the_kind_and_its_parts() {
    let writing = offers_of(&kind_named(&document_fixed(), "Writing"));
    let names: Vec<_> = writing
        .read_only_fields
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(names, ["author", "media-type"]);
    assert!(
        writing
            .read_only_fields
            .iter()
            .all(|n| writing.fields.contains_key(n))
    );
    let offers = offers_of(&first(&part("")));
    let lines = &offers.parts["lines"];
    assert_eq!(lines.read_only_fields, BTreeSet::from(["qty".to_owned()]));
    assert!(offers.read_only_fields.is_empty());
    // a retired read-only field is not offered, so it is not listed either
    let retired = sheet(
        "",
        "version = 3",
        &["{ name = \"old\", basic = \"text\", read_only = true, retired_in = 2 }"],
        "",
    );
    let offers = offers_of(&first(&retired));
    assert!(offers.read_only_fields.is_empty());
}
