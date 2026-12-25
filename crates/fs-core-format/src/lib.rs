//! The shared words of formats: the declaration of a format, the node of the format graph, the bounds of a reading.
//!
//! Pattern: Value Object - every type is plain, checked data made through one door. The graph that holds the nodes, its
//! writer and the `Format` trait that does the reading are NOT here: they live with the registry and the object model.

mod family;
mod kind_key;
mod left_out;
mod limits;
mod media;
mod spec;

pub use family::{Capability, FamilyKey, FormatNode, NodeKey};
pub use kind_key::{KIND_KEY_MAX, KindKey};
pub use left_out::LeftOut;
pub use limits::ReadLimits;
pub use media::{Ending, FeatureName, Openness};
pub use spec::{FormatSpec, SpecFault};
