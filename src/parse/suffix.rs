//! Validating text appended to an already parsed IRI.

use core::num::NonZeroUsize;

use crate::imp::{Constraints, Meta};
use crate::parse::common::{Result, err};
use crate::parse::parser::parse;
use crate::parse::reader::Reader;
use crate::pct_enc::encoder::{IFragment, IPath, IQuery};

/// The metadata of `bytes`, where `bytes[..start]` is an IRI that `base`
/// describes and `bytes[start..]` was appended to it.
///
/// Only the component the base ends in — its fragment, its query, or a
/// non-empty path — is read again, with the appended text, so the result and
/// any error index are those of parsing `bytes` whole. A base whose
/// path is empty and that has neither query nor fragment is parsed again in
/// full, since text appended to it can change its authority or path kind.
pub(crate) fn parse_suffix(
    bytes: &[u8],
    start: usize,
    base: Meta,
    constraints: Constraints,
) -> Result<Meta> {
    let tail = base.query_or_path_end();
    let mut meta = base;
    let mut reader = Reader::new(bytes);
    if start > tail {
        reader.pos = tail + 1;
        reader.read::<IFragment>()?;
    } else if base.query_end.is_some() {
        reader.pos = base.path_bounds.1 + 1;
        read_query_and_fragment(&mut reader, &mut meta)?;
    } else if base.path_bounds.0 < base.path_bounds.1 {
        reader.pos = base.path_bounds.0;
        reader.read::<IPath>()?;
        meta.path_bounds.1 = reader.pos;
        if reader.read_str("?") {
            read_query_and_fragment(&mut reader, &mut meta)?;
        } else if reader.read_str("#") {
            reader.read::<IFragment>()?;
        }
    } else {
        return parse(bytes, constraints);
    }
    if reader.has_remaining() {
        err!(reader.pos, UnexpectedCharOrEnd);
    }
    Ok(meta)
}

/// Continue a query, then read an optional fragment.
fn read_query_and_fragment(reader: &mut Reader<'_>, meta: &mut Meta) -> Result<()> {
    reader.read::<IQuery>()?;
    meta.query_end = NonZeroUsize::new(reader.pos);
    if reader.read_str("#") {
        reader.read::<IFragment>()?;
    }
    Ok(())
}
