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
