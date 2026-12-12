//! Explicit RFC3987 mapping for already-Unicode IRI input.
use alloc::string::String;
use borrow_or_share::Bos;

use crate::pct_enc::encode_byte;
use crate::{Iri, IriRef};

fn encode_unicode(source: &str) -> String {
    let encoded_bytes = source.bytes().filter(|byte| !byte.is_ascii()).count();
    let capacity = encoded_bytes
        .checked_mul(2)
        .and_then(|extra| source.len().checked_add(extra))
        .expect("URI mapping output length exceeds addressable memory");
    // bounded: one validated IRI; output is at most three times its UTF-8 byte length.
    let mut output = String::with_capacity(capacity);
    for byte in source.bytes() {
        if byte.is_ascii() {
            output.push(char::from(byte));
        } else {
            output.push_str(encode_byte(byte));
        }
    }
    output
}

impl<T: Bos<str>> IriRef<T> {
    /// Maps Unicode input to an owned ASCII-only URI reference.
    ///
    /// Implements [RFC3987 section 3.1], using step 1(c) for Unicode input.
    /// Non-ASCII characters become uppercase UTF-8 percent triplets; ASCII
    /// syntax and existing percent-encoded spelling stay unchanged. No Unicode
    /// normalization, IDNA conversion, base resolution or scheme validation
    /// occurs. The original reference and its identity stay unchanged.
    ///
    /// [RFC3987 section 3.1]: https://www.rfc-editor.org/rfc/rfc3987#section-3.1
    ///
    /// # Panics
    ///
    /// Panics if the output capacity overflows or an
    /// implementation invariant fails while checking the mapped reference.
    #[must_use]
    pub fn to_uri_reference(&self) -> IriRef<String> {
        IriRef::parse_owned(encode_unicode(self.as_str()))
            .expect("RFC3987 mapping must preserve a valid IRI reference")
    }
}

impl<T: Bos<str>> Iri<T> {
    /// Maps Unicode input to an owned ASCII-only URI with its scheme retained.
    ///
    /// Uses the same explicit Unicode mapping as
    /// [`IriRef::to_uri_reference`]. This transformation is for a URI-only
    /// interface boundary and must not be used for RDF identifier equality.
    /// It does not establish that a URI satisfies scheme-specific restrictions
    /// or can be retrieved over a network.
    ///
    /// # Panics
    ///
    /// Panics if the output capacity overflows or an
    /// implementation invariant fails while checking the mapped URI.
    #[must_use]
    pub fn to_uri(&self) -> Iri<String> {
        Iri::parse_owned(encode_unicode(self.as_str()))
            .expect("RFC3987 mapping must preserve a valid IRI with a scheme")
    }
}
