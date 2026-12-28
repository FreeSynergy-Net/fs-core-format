//! A stamp of the Unicode data that runs: change detection for a host that stores compare keys.
//!
//! The stamp is a full sweep of every Unicode scalar value, so any move of the data is seen. The sweep is computed once, at
//! the first call (a host calls it once at start); it allocates nothing per code point. Cost of the first call: about 1.5
//! seconds in a debug build and about 65 milliseconds in a release build.
//!
//! Pattern: Value Object - one plain text, computed once from the data itself; nothing is hand-copied.

use std::sync::OnceLock;

use icu_casemap::CaseMapper;
use icu_normalizer::ComposingNormalizerBorrowed;
use icu_properties::CodePointSetData;
use icu_properties::props::DefaultIgnorableCodePoint;

/// The version of this crate's own stamp algorithm. Bump it whenever the sweep, the hashing or the key rules change, so a
/// rule change changes the stamp even if the Unicode data did not.
pub const DATA_STAMP_VERSION: u8 = 1;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
/// Never valid in UTF-8, so a delimiter cannot be mistaken for text.
const FIELD_END: u8 = 0xFF;
const RECORD_END: u8 = 0xFE;

/// The code points that the data marks as changed by the case fold, the normalization, or as default ignorable.
/// The stamp of the Unicode data that this build runs, exactly `v<version>:<16 lower-case hex digits>`
/// (see [`DATA_STAMP_VERSION`]). The digits are an FNV-1a 64 hash over every Unicode scalar value (a full sweep): its code point, its NFC
/// form, its full case fold form (the `Case` key pipeline without the name checks) and its `Default_Ignorable_Code_Point`
/// bit.
///
/// A host that stores compare keys keeps the stamp next to them and compares it at start. When it differs, the Unicode data
/// or the key rules moved and every stored key must be re-keyed (with a collision check). The hash is NOT cryptographic:
/// it only detects change. It is computed on the first call and kept.
#[must_use]
pub fn data_stamp() -> String {
    static VALUE: OnceLock<u64> = OnceLock::new();
    let hash = *VALUE.get_or_init(compute);
    format!("v{DATA_STAMP_VERSION}:{hash:016x}")
}

fn feed(state: &mut u64, bytes: &[u8]) {
    for byte in bytes {
        *state ^= u64::from(*byte);
        *state = state.wrapping_mul(FNV_PRIME);
    }
}

fn compute() -> u64 {
    let ignorable = CodePointSetData::new::<DefaultIgnorableCodePoint>();
    let normalizer = ComposingNormalizerBorrowed::new_nfc();
    let mapper = CaseMapper::new();
    let mut state = FNV_OFFSET;
    let mut buffer = [0_u8; 4];
    feed(&mut state, &[DATA_STAMP_VERSION, RECORD_END]);
    for code in 0..=0x0010_FFFF_u32 {
        let Some(c) = char::from_u32(code) else {
            continue;
        };
        let text: &str = c.encode_utf8(&mut buffer);
        feed(&mut state, &code.to_le_bytes());
        feed(&mut state, &[FIELD_END]);
        let composed = normalizer.normalize(text);
        feed(&mut state, composed.as_bytes());
        feed(&mut state, &[FIELD_END]);
        let folded = mapper.fold_string(&composed);
        feed(&mut state, normalizer.normalize(&folded).as_bytes());
        feed(&mut state, &[FIELD_END]);
        feed(&mut state, &[u8::from(ignorable.contains(c)), RECORD_END]);
    }
    state
}
