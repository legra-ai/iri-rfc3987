//! Appending text to a parsed IRI without parsing it again.

use alloc::string::String;

use borrow_or_share::Bos;

use super::{Iri, parts::RiMaybeRef};
use crate::error::IriParseError;
use crate::parse::parse_suffix;

impl<T: Bos<str>> Iri<T> {
    /// The IRI formed by appending `suffix` to this one.
    ///
    /// Only the component this IRI ends in — a fragment, a query or a
    /// non-empty path — is validated again, with `suffix`; scheme and
    /// authority are not parsed twice. This is the cheap way to expand a
    /// namespace and a local name. When this IRI ends
    /// in an empty path without query or fragment, appended text can change
    /// its authority or path, so the whole result is parsed instead.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the result does not match the
    /// [`IRI`](https://datatracker.ietf.org/doc/html/rfc3987#section-2.2)
    /// ABNF rule from RFC 3987, with the error [`Iri::parse`] gives for it.
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_rfc3987::Iri;
    ///
    /// let namespace = Iri::parse("http://snomed.info/id/")?;
    /// let concept = namespace.with_suffix("138875005")?;
    /// assert_eq!(concept.as_str(), "http://snomed.info/id/138875005");
    /// assert!(namespace.with_suffix("a b").is_err());
    /// # Ok::<_, iri_rfc3987::IriParseError>(())
    /// ```
    pub fn with_suffix(&self, suffix: &str) -> Result<Iri<String>, IriParseError> {
        let base = self.as_str();
        let mut text = String::with_capacity(base.len() + suffix.len());
        text.push_str(base);
        text.push_str(suffix);
        let meta = parse_suffix(text.as_bytes(), base.len(), self.meta, Self::CONSTRAINTS)?;
        Ok(Iri::new(text, meta))
    }
}
