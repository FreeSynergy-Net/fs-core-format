//! A stamp of the Unicode data that runs: change detection for a host that stores compare keys.
//!
//! The probe is every code point that the data of the crate marks as one with a case fold, a decomposition or composition, or
//! a default-ignorable bit (read from the property sets, never from a table of this crate); a full sweep of all code
//! points takes over a second in a debug build.
//!
//! Pattern: Value Object - one plain text, computed once from the data itself; nothing is hand-copied.

#![allow(deprecated)]

use std::collections::BTreeSet;
use std::sync::OnceLock;

use icu_casemap::CaseMapper;
use icu_normalizer::ComposingNormalizerBorrowed;
use icu_properties::CodePointSetData;
use icu_properties::props::{ChangesWhenCasefolded, DefaultIgnorableCodePoint, NfcInert, NfdInert};

/// The version of this crate's own stamp algorithm. Bump it whenever the probe, the hashing or the key rules change, so a
/// rule change changes the stamp even if the Unicode data did not.
pub const DATA_STAMP_VERSION: u8 = 1;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
/// Never valid in UTF-8, so a delimiter cannot be mistaken for text.
const FIELD_END: u8 = 0xFF;
const RECORD_END: u8 = 0xFE;

/// The code points that the data marks as changed by the case fold, the normalization, or as default ignorable.
// `NfcInert` and `NfdInert` are marked deprecated by ICU4X (not UCD properties) but still shipped; they are the only set
// that names the code points the normalization touches. A removal breaks the build, which is the visible signal to bump
// `DATA_STAMP_VERSION` and choose a new probe.
pub(crate) fn probe() -> BTreeSet<u32> {
    let mut set = BTreeSet::new();
    let folded = CodePointSetData::new::<ChangesWhenCasefolded>();
    let ignorable = CodePointSetData::new::<DefaultIgnorableCodePoint>();
    let composed = CodePointSetData::new::<NfcInert>();
    let decomposed = CodePointSetData::new::<NfdInert>();
    let ranges = folded
        .iter_ranges()
        .chain(ignorable.iter_ranges())
        .chain(composed.iter_ranges_complemented())
        .chain(decomposed.iter_ranges_complemented());
    for range in ranges {
        set.extend(range.filter(|code| char::from_u32(*code).is_some()));
    }
    set
}

/// The stamp of the Unicode data that this build runs, exactly `v<version>:<16 lower-case hex digits>`
/// (see [`DATA_STAMP_VERSION`]). The digits are an FNV-1a 64 hash over every probe code point (see the module): its code point, its NFC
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
    for code in probe() {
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

#[cfg(test)]
mod tests {
    use super::{CodePointSetData, DefaultIgnorableCodePoint, probe};
    use crate::key::{fold_nfc, nfc};

    /// Every code point that the key pipeline changes or the default-ignorable set holds is in the probe.
    #[test]
    fn probe_covers_every_changed_code_point() {
        let probed = probe();
        let ignorable = CodePointSetData::new::<DefaultIgnorableCodePoint>();
        let (mut composed, mut folded, mut hidden) = (0_u32, 0_u32, 0_u32);
        for c in (0..=0x0010_FFFF_u32).filter_map(char::from_u32) {
            let text = c.to_string();
            let is_composed = nfc(&text) != text;
            let is_folded = fold_nfc(&text) != text;
            let is_hidden = ignorable.contains(c);
            composed += u32::from(is_composed);
            folded += u32::from(is_folded);
            hidden += u32::from(is_hidden);
            if is_composed || is_folded || is_hidden {
                assert!(
                    probed.contains(&u32::from(c)),
                    "{:04X} missing",
                    u32::from(c)
                );
            }
        }
        println!(
            "probe {} code points; changed by NFC {composed}, by the fold {folded}, ignorable {hidden}",
            probed.len()
        );
        assert!(composed > 0 && folded > 0 && hidden > 0);
    }
}
