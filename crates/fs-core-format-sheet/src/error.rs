//! Why a module sheet is refused, and where.
//!
//! Pattern: Value Object - a closed list of faults, each with a kebab code, and the key path it happened at.

use std::fmt;

use fs_core_format::one_line;

/// The longest key path kept in an error, in bytes; a longer one is cut at a character boundary.
const PLACE_MAX: usize = 256;

macro_rules! faults {
    ($($(#[$doc:meta])* $name:ident => $code:literal, $words:literal;)*) => {
        /// What is wrong with a sheet.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Fault {
            $($(#[$doc])* $name,)*
        }

        impl Fault {
            /// The kebab code of the fault (`field-name-twice`).
            #[must_use]
            pub const fn code(self) -> &'static str {
                match self {
                    $(Self::$name => $code,)*
                }
            }

            /// The fault in words.
            #[must_use]
            pub const fn words(self) -> &'static str {
                match self {
                    $(Self::$name => $words,)*
                }
            }
        }
    };
}

faults! {
    /// The text is longer than the bound.
    TooLong => "too-long", "sheet too long";
    /// The text is not TOML.
    NotToml => "not-toml", "not TOML";
    /// A key the grammar does not know.
    KeyUnknown => "key-unknown", "unknown key";
    /// A required key is missing.
    KeyMissing => "key-missing", "missing key";
    /// A value has the wrong type.
    TypeWrong => "type-wrong", "wrong type of value";
    /// A text value is longer than the bound.
    ValueTooLong => "value-too-long", "value too long";
    /// A list has more entries than its bound.
    TooMany => "too-many", "too many entries";
    /// A name, key or word does not have its form.
    NameInvalid => "name-invalid", "not a valid name";
    /// A version or version requirement is not one.
    VersionInvalid => "version-invalid", "not a version";
    /// A number is outside what the key allows.
    NumberOutOfRange => "number-out-of-range", "number out of range";
    /// A word of a closed set that the set does not have.
    WordUnknown => "word-unknown", "word of no closed set";
    /// Two fields of one kind give one kebab name.
    FieldNameTwice => "field-name-twice", "two fields give one name";
    /// A field takes a name the host adds itself (`id`, `object`).
    FieldNameReserved => "field-name-reserved", "field name the host adds itself";
    /// Two kinds have one key or one object name.
    KindTwice => "kind-twice", "kind given twice";
    /// A capability is declared twice.
    CommandTwice => "command-twice", "command given twice";
    /// A module is required twice.
    ModuleTwice => "module-twice", "module required twice";
    /// A set is offered twice by one kind.
    SetTwice => "set-twice", "set given twice";
    /// A word has two policies in one kind.
    WordTwice => "word-twice", "word given twice";
    /// A choice word is listed twice.
    ChoiceTwice => "choice-twice", "choice given twice";
    /// A `basic` type the host does not hold (`mediaType` among them); it never falls back to text.
    BasicUnknown => "basic-unknown", "basic type the host does not hold";
    /// A `choice` field without `choices`.
    ChoicesMissing => "choices-missing", "choice without choices";
    /// `choices` on a field that is not a choice.
    ChoicesMisplaced => "choices-misplaced", "choices on a field that is no choice";
    /// A `multiple` field without `max`.
    MultipleWithoutMax => "multiple-without-max", "multiple without max";
    /// A `multiple` field with `required`, `read_only` or `target`, or of type `reference`; or `max` without `multiple`.
    MultipleUnsupported => "multiple-unsupported", "key a multiple field cannot have";
    /// A reference naming no field, a `target` on a field that is no reference, a reference without `target`.
    SheetEntryUnknown => "sheet-entry-unknown", "entry naming no fitting field";
    /// The flag of `sees` names a field that is not a flag.
    SeesFlagNotFlag => "sees-flag-not-flag", "sees flag is not a flag field";
    /// A field a membership rule names has the wrong type (a reference, a date-time or a flag is needed).
    SeesFieldTypeWrong => "sees-field-type-wrong", "sees field of the wrong type";
    /// The membership's link and the record's container (`on`, or the record's own kind) are different kinds.
    SeesContainerMismatch => "sees-container-mismatch", "sees link points at another kind than the container";
    /// The membership kind is itself seen through another membership kind (more than one hop).
    SeesTwoHops => "sees-two-hops", "sees through more than one membership";
    /// The `unless` flag of a membership rule is not in the membership kind's read-only fields.
    SeesUnlessWritable => "sees-unless-not-read-only", "sees unless flag is not read-only";
    /// `names` of a column names no column of a part of the kind, or the column itself.
    NamesTargetUnknown => "names-target-unknown", "names target is no other column of a part of the kind";
    /// A column with `names`, or its target, is not a text or name column.
    NamesColumnNotText => "names-column-not-text", "names column or its target is no text or name column";
    /// The target column of a `names` is not `unique`.
    NamesTargetNotUnique => "names-target-not-unique", "names target column is not unique";
    /// `select` of a `one-of` names no column of the part.
    OneOfSelectUnknown => "one-of-select-unknown", "one-of select names no column";
    /// `select` of a `one-of` names a column that is no choice.
    OneOfSelectNotEnum => "one-of-select-not-enum", "one-of select column is no choice";
    /// `select` of a `one-of` names a column that is not `required`: a row without a select word has no defined group.
    OneOfSelectNotRequired => "one-of-select-not-required", "one-of select column is not required";
    /// A key of `groups` of a `one-of` that is no choice of the select column.
    OneOfWordUnknown => "one-of-word-unknown", "one-of word is no choice of the select column";
    /// A choice of the select column without a key in the `one-of`.
    OneOfWordMissing => "one-of-word-missing", "one-of lacks a choice of the select column";
    /// A column listed in a `one-of` that is no other column of the part.
    OneOfColumnUnknown => "one-of-column-unknown", "one-of lists no other column of the part";
    /// A column listed in a `one-of` is `required`.
    OneOfColumnRequired => "one-of-column-required", "one-of lists a required column";
    /// `member-of` without `compare-key`: a member kind has no default way to compare names.
    CompareKeyMissing => "compare-key-missing", "member kind without compare-key";
    /// A `compare-key` that is none of `exact`, `case`, `root`.
    CompareKeyUnknown => "compare-key-unknown", "compare-key of no known word";
    /// `member-of` without `parent`.
    MemberOfWithoutParent => "member-of-without-parent", "member-of without parent";
    /// `parent` without `member-of`.
    ParentWithoutMemberOf => "parent-without-member-of", "parent without member-of";
    /// The parent names no field, or a field that is no reference.
    MemberParentNotReference => "member-parent-not-reference", "member parent is no reference field";
    /// The parent reference points at another kind than `member-of`.
    MemberParentTargetDiffers => "member-parent-target-differs", "member parent points at another kind than member-of";
    /// The parent field is not `required`.
    MemberParentNotRequired => "member-parent-not-required", "member parent is not required";
    /// The parent field is not `read_only`.
    MemberParentNotReadOnly => "member-parent-not-read-only", "member parent is not read-only";
    /// No `name-role`, or one naming no field of the kind.
    MemberNameRoleMissing => "member-name-role-missing", "member kind without a name-role field";
    /// The name-role field is not a required text or name field.
    MemberNameRoleType => "member-name-role-type", "name-role is no required text or name field";
    /// The order-role names no field, or a field that is no integer.
    MemberOrderRoleType => "member-order-role-type", "order-role is no integer field";
    /// `unique-in-parent` lists a name that is no field of the kind.
    UniqueInParentUnknown => "unique-in-parent-unknown", "unique-in-parent lists no field of the kind";
    /// An empty `unique-in-parent`.
    UniqueInParentEmpty => "unique-in-parent-empty", "unique-in-parent is empty";
    /// `unique-in-parent` on a kind without `member-of`.
    UniqueInParentWithoutMember => "unique-in-parent-without-member", "unique-in-parent without member-of";
    /// `name-space` on a kind without `member-of`.
    NameSpaceWithoutMember => "name-space-without-member", "name-space without member-of";
    /// Kinds of one name space have different `member-of`.
    NameSpaceMemberOfDiffers => "name-space-member-of-differs", "name space kinds differ in member-of";
    /// Kinds of one name space have different `compare-key`.
    NameSpaceCompareKeyDiffers => "name-space-compare-key-differs", "name space kinds differ in compare-key";
    /// Kinds of one name space have different `unique-in-parent` fields.
    NameSpaceUniqueDiffers => "name-space-unique-differs", "name space kinds differ in unique-in-parent";
    /// Kinds of one name space have name-role fields of different types.
    NameSpaceNameRoleDiffers => "name-space-name-role-differs", "name space kinds differ in the type of the name-role";
    /// Different kinds of the sheet are members of each other in a cycle.
    MemberOfCycle => "member-of-cycle", "member-of between different kinds closes a cycle";
    /// A module's own command word is a catalog synonym of another word, which would shadow it.
    SheetWordIsSynonym => "sheet-word-is-synonym", "command word is a catalog synonym of another word";
    /// A `sees` entry of no known shape.
    SeesUnknown => "sees-unknown", "sees rule of no known shape";
    /// A set the host does not offer.
    SetUnknown => "set-unknown", "set the host does not offer";
    /// A set version the host does not offer.
    SetVersionUnknown => "set-version-unknown", "set version the host does not offer";
}

/// A refused sheet: the fault and the key path it happened at (`kinds[1].field[2].name`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetError {
    fault: Fault,
    place: String,
}

impl SheetError {
    pub(crate) fn new(fault: Fault, place: impl Into<String>) -> Self {
        let mut place = place.into();
        place.truncate(place.floor_char_boundary(PLACE_MAX));
        Self { fault, place }
    }

    /// The fault.
    #[must_use]
    pub const fn fault(&self) -> Fault {
        self.fault
    }

    /// The key path (at most 256 bytes, raw: show it only through the display, which escapes it); empty when the fault
    /// is about the whole text.
    #[must_use]
    pub fn place(&self) -> &str {
        &self.place
    }
}

impl fmt::Display for SheetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.fault.code(), self.fault.words())?;
        if self.place.is_empty() {
            Ok(())
        } else {
            write!(f, " ({})", one_line(&self.place))
        }
    }
}

impl std::error::Error for SheetError {}
