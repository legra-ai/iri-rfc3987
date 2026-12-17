//! Validating an IRI that shares its scheme and authority with a parsed one.

use crate::imp::{Constraints, Meta};
use crate::parse::common::Result;
use crate::parse::parser::{parse, parse_from_path};

/// The metadata of `bytes`, given an already parsed IRI `known` (its text
/// and metadata).
///
/// When `bytes` is `known` itself, nothing is read. When `bytes` begins
/// with everything before the path of `known` — its scheme and authority —
/// and that prefix ends there in `bytes` too, only the rest is read.
/// Otherwise `bytes` is parsed in full. The result and any error are those
/// of parsing `bytes` in full.
pub(crate) fn parse_sibling(
    bytes: &[u8],
    known_bytes: &[u8],
    known: Meta,
    constraints: Constraints,
) -> Result<Meta> {
    if bytes == known_bytes {
        return Ok(known);
    }
    if shares_prefix(bytes, known_bytes, known) {
        return parse_from_path(bytes, known, constraints);
    }
    parse(bytes, constraints)
}

/// Whether `bytes` has the scheme and authority of `known` and ends them
/// at the same place.
fn shares_prefix(bytes: &[u8], known_bytes: &[u8], known: Meta) -> bool {
    let start = known.path_bounds.0;
    if known.scheme_end.is_none() || bytes.get(..start) != known_bytes.get(..start) {
        return false;
    }
    let rest = &bytes[start..];
    if known.auth_meta.is_some() {
        // An authority ends at the first `/`, `?` or `#`, or at the end.
        matches!(rest.first(), None | Some(b'/' | b'?' | b'#'))
    } else {
        // Without an authority, `//` after the scheme would start one.
        !rest.starts_with(b"//")
    }
}
