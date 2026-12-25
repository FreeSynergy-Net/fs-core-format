//! The checked words of a declaration: ending, openness, feature, kind key, the graph keys, the declaration itself.

use fs_core_format::{
    Capability, Ending, FamilyKey, FeatureName, FormatNode, FormatSpec, KIND_KEY_MAX, KindKey,
    NodeKey, Openness, SpecFault,
};
use fs_core_types::MediaType;
use fs_core_types::names::CheckedName;

fn media(text: &str) -> MediaType {
    MediaType::parse(text).expect("a media type")
}

fn kind(text: &str) -> KindKey {
    KindKey::parse(text).expect("a kind key")
}

#[test]
fn endings_are_read_from_a_name_the_longest_first() {
    let of = |name: &str| -> Vec<String> {
        Ending::of_name(name)
            .iter()
            .map(|e| e.as_str().to_owned())
            .collect()
    };
    assert_eq!(of("Report.TAR.GZ"), ["tar.gz", "gz"]);
    assert_eq!(of("/home/a.b/notes.md"), ["md"]);
    assert_eq!(of(r"C:\dir.x\notes.md"), ["md"]);
    assert_eq!(of("README"), Vec::<String>::new());
    assert_eq!(of(".profile"), Vec::<String>::new());
    assert_eq!(of("odd."), Vec::<String>::new());
    assert_eq!(Ending::new(".MD").unwrap().as_str(), "md");
    assert_eq!(Ending::new("c++").unwrap().as_str(), "c++");
}

#[test]
fn a_bad_ending_is_refused() {
    for bad in ["", ".", "a b", "a/b", "..md", "md.", &"x".repeat(33)] {
        assert_eq!(Ending::new(bad), None, "{bad:?}");
    }
    assert!(Ending::new(&"x".repeat(32)).is_some());
}

#[test]
fn an_unclear_openness_word_is_closed() {
    assert_eq!(
        Openness::from_word("open-specification"),
        Openness::Specification
    );
    assert_eq!(Openness::from_word(" open-reference "), Openness::Reference);
    for unclear in ["", "open", "OPEN-SPECIFICATION", "mostly-open", "closed"] {
        assert!(!Openness::from_word(unclear).is_open(), "{unclear:?}");
    }
    for each in [
        Openness::Specification,
        Openness::Reference,
        Openness::Closed,
    ] {
        assert_eq!(Openness::from_word(each.as_str()), each);
    }
}

#[test]
fn a_feature_name_is_plain_and_keeps_its_case() {
    assert_eq!(
        FeatureName::new("KHR_draco_mesh_compression")
            .unwrap()
            .as_str(),
        "KHR_draco_mesh_compression"
    );
    assert!(FeatureName::new("a:b/c.d-e").is_some());
    assert!(FeatureName::new(&"x".repeat(128)).is_some());
    for bad in ["", "a b", "a;b", "ä"] {
        assert_eq!(FeatureName::new(bad), None, "{bad:?}");
    }
    assert_eq!(FeatureName::new(&"x".repeat(129)), None);
}

#[test]
fn a_kind_key_is_dotted_lower_case_parts() {
    assert_eq!(kind("note.document").as_str(), "note.document");
    assert_eq!(kind("a-b_c1").to_string(), "a-b_c1");
    assert!(KindKey::parse(&"n".repeat(KIND_KEY_MAX)).is_ok());
    for bad in [
        "",
        "Note",
        "1note",
        "note document",
        "note.",
        "note..doc",
        ".note",
        "-note",
        "Task",
        "note/doc",
        &"n".repeat(KIND_KEY_MAX + 1),
    ] {
        assert!(KindKey::parse(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn graph_keys_are_lower_case_digits_and_dash_dot_underscore() {
    for good in ["picture", "fs-format-docx", "linux-fedora", "a.b_c", "7z"] {
        assert_eq!(FamilyKey::new(good).unwrap().as_str(), good);
        assert_eq!(NodeKey::new(good).unwrap().as_str(), good);
    }
    for bad in ["", "Picture", "a b", "a/b", "ä", "a:b"] {
        assert_eq!(FamilyKey::new(bad), None, "{bad:?}");
        assert_eq!(NodeKey::new(bad), None, "{bad:?}");
    }
}

#[test]
fn a_declaration_names_its_own_faults() {
    let mut spec = FormatSpec::new(media("text/markdown"));
    assert!(
        !spec.open.is_open(),
        "a new declaration is closed until it says otherwise"
    );
    assert_eq!(spec.faults(), [SpecFault::NoDirection, SpecFault::NoShape]);
    spec.reads = true;
    spec.shapes.push(kind("note.document"));
    spec.open = Openness::Specification;
    assert_eq!(spec.faults(), [SpecFault::OpenWithoutReason]);
    spec.open_reason = "   ".to_owned();
    assert_eq!(
        spec.faults(),
        [SpecFault::OpenWithoutReason],
        "a blank reason is none"
    );
    spec.open_reason
        .push_str("CommonMark is a free, complete specification");
    assert_eq!(spec.faults(), []);
    spec.reads = false;
    spec.writes = true;
    assert_eq!(spec.faults(), []);
}

#[test]
fn the_fault_codes_are_stable() {
    assert_eq!(SpecFault::NoDirection.code(), "format-spec-no-direction");
    assert_eq!(SpecFault::NoShape.code(), "format-spec-no-shape");
    assert_eq!(
        SpecFault::OpenWithoutReason.code(),
        "format-spec-open-without-reason"
    );
}

#[test]
fn a_declaration_becomes_a_node_with_its_claims() {
    let family = FamilyKey::new("text").unwrap();
    let mut spec = FormatSpec::new(media("text/markdown")).under(family.clone());
    let key = NodeKey::new("fs-format-md").unwrap();
    assert!(spec.to_node(key.clone()).claims.is_empty());
    spec.reads = true;
    spec.writes = true;
    let node = spec.to_node(key.clone());
    assert_eq!(node.key, key);
    assert_eq!(node.families, [family]);
    assert_eq!(node.media_types, [media("text/markdown")]);
    assert_eq!(
        node.claims.iter().copied().collect::<Vec<_>>(),
        [Capability::Read, Capability::Write]
    );
}

#[test]
fn a_family_is_added_once_and_no_family_stays_none() {
    let family = FamilyKey::new("text").unwrap();
    let spec = FormatSpec::new(media("text/plain"))
        .under(family.clone())
        .under(family);
    assert_eq!(spec.families.len(), 1);
    assert_eq!(FormatSpec::new(media("text/plain")).families, Vec::new());
}

#[test]
fn features_are_covered_only_when_every_one_is_read() {
    let feature = |t: &str| FeatureName::new(t).unwrap();
    let mut spec = FormatSpec::new(media("model/gltf+json"));
    assert!(spec.covers_features(&[]), "the plain format needs none");
    assert!(!spec.covers_features(&[feature("A")]));
    spec.reads_features = vec![feature("A"), feature("B")];
    assert!(spec.covers_features(&[feature("A")]));
    assert!(spec.covers_features(&[feature("A"), feature("B")]));
    assert!(!spec.covers_features(&[feature("A"), feature("C")]));
}

#[test]
fn a_node_starts_with_no_claims_and_takes_what_it_is_given() {
    let node = FormatNode::new(
        NodeKey::new("fs-format-x").unwrap(),
        vec![FamilyKey::new("f").unwrap()],
    )
    .with_claims(&[Capability::Detect, Capability::Detect, Capability::Convert])
    .with_media_types(vec![media("a/b")]);
    assert_eq!(node.claims.len(), 2);
    assert_eq!(node.media_types.len(), 1);
}
