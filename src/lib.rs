#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
// Vendored IRI parser code uses `i` as idiomatic index variables.
#![allow(clippy::disallowed_names)]
// Vendored IRI parser/normalizer has deeply nested parsing logic.
#![allow(clippy::excessive_nesting)]
// The implementation retains performance-oriented and compact parser idioms
// from fluent-uri where changing them would obscure the RFC algorithm.
#![allow(clippy::inline_always)]
#![allow(clippy::many_single_char_names)]
#![allow(clippy::wildcard_imports)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::struct_field_names)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::items_after_statements)]

extern crate alloc;

mod component;
mod convert;
mod error;
mod imp;
#[cfg(test)]
mod normalize;
mod parse;
mod pct_enc;
mod resolve;
mod streaming;
mod uri_mapping;
mod utf8;

pub use convert::TryIntoIri;
pub use error::IriParseError;
pub use imp::{Iri, IriRef};
pub use resolve::ResolveError;
pub use streaming::{IriReferenceClassification, IriReferenceValidator};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod default_tests;

#[cfg(test)]
mod dotted_base_tests;

#[cfg(test)]
mod empty_path_tests;

#[cfg(test)]
mod rdf_requirement_tests;

#[cfg(test)]
mod uri_mapping_tests;

#[cfg(test)]
mod sibling_tests;

#[cfg(test)]
mod suffix_tests;
