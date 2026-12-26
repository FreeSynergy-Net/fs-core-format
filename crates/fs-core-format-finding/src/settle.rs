//! Settles the declarations before matching: one source per package and type, and the conflicts between packages.
//!
//! Pattern: pure grouping step - the result does not depend on the order of the input.

use std::collections::BTreeMap;

use fs_core_value::MediaType;

use crate::{Conflict, Party, Presence, Source};

/// The sources that may give candidates, and the conflicts found. Per type: of one package the installed source is preferred
/// over its catalog copy and equal duplicates are one; if then more than one package is left, that is a conflict. A single
/// installed package keeps its candidate (catalog copies of OTHER packages are left out and listed); two or more installed
/// packages, or only catalog copies, are all left out.
pub fn settle<'s, 'a>(sources: &'s [Source<'a>]) -> (Vec<&'s Source<'a>>, Vec<Conflict>) {
    let mut by_type: BTreeMap<&MediaType, Vec<&'s Source<'a>>> = BTreeMap::new();
    for source in sources {
        by_type
            .entry(&source.spec.media_type)
            .or_default()
            .push(source);
    }
    let mut kept = Vec::new();
    let mut conflicts = Vec::new();
    for (media_type, group) in by_type {
        let mut entries: Vec<&Source<'_>> = Vec::new();
        for source in &group {
            let outranked = group.iter().any(|other| {
                other.package == source.package
                    && other.presence == Presence::Installed
                    && source.presence == Presence::CatalogCopy
            });
            let duplicate = entries.iter().any(|seen| same(seen, source));
            if !outranked && !duplicate {
                entries.push(source);
            }
        }
        if let [only] = entries.as_slice() {
            kept.push(*only);
            continue;
        }
        let installed: Vec<&&Source<'_>> = entries
            .iter()
            .filter(|one| one.presence == Presence::Installed)
            .collect();
        let installed_kept = installed.len() == 1;
        if let [one] = installed.as_slice() {
            let one: &Source<'_> = one;
            kept.extend(group.iter().filter(|source| same(source, one)).take(1));
        }
        let mut parties: Vec<Party> = entries
            .iter()
            .map(|one| Party {
                package: one.package.clone(),
                presence: one.presence,
            })
            .collect();
        parties.sort();
        conflicts.push(Conflict {
            media_type: media_type.clone(),
            parties,
            installed_kept,
        });
    }
    (kept, conflicts)
}

/// The same package, presence, trust and declaration.
fn same(a: &Source<'_>, b: &Source<'_>) -> bool {
    a.package == b.package && a.presence == b.presence && a.trust == b.trust && a.spec == b.spec
}
