//! Parsing an IRI beside one already parsed, reusing what they share.

use alloc::string::String;

use borrow_or_share::Bos;

use super::{Iri, IriRef, parts::RiMaybeRef};
use crate::error::IriParseError;
use crate::parse::parse_sibling;

impl<T: Bos<str>> Iri<T> {
    /// Parses `text` as an IRI, reusing this IRI's parse of what the two
    /// share.
    ///
    /// When `text` equals this IRI, nothing is validated again. When it
    /// begins with this IRI's scheme and authority — everything before the
    /// path — only its path, query and fragment are read. Otherwise it is
    /// parsed in full. This is the cheap way to parse many IRIs from one
    /// source, such as the terms of an RDF document, against the previous
    /// one. The result borrows `text`.
    ///
    /// # Errors
    ///
    /// Returns `Err` if `text` does not match the
    /// [`IRI`](https://datatracker.ietf.org/doc/html/rfc3987#section-2.2)
    /// ABNF rule from RFC 3987, with the error [`Iri::parse`] gives for it.
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_rfc3987::Iri;
    ///
    /// let previous = Iri::parse("http://example.org/a")?;
    /// let next = previous.parse_sibling("http://example.org/b?q")?;
    /// assert_eq!(next.as_str(), "http://example.org/b?q");
    /// assert_eq!(next.before_path(), previous.before_path());
    /// assert!(previous.parse_sibling("http://example.org/a b").is_err());
    /// # Ok::<_, iri_rfc3987::IriParseError>(())
    /// ```
    pub fn parse_sibling<'a>(&self, text: &'a str) -> Result<Iri<&'a str>, IriParseError> {
        let known = self.as_str();
        let meta = parse_sibling(
            text.as_bytes(),
            known.as_bytes(),
            self.meta,
            Self::CONSTRAINTS,
        )?;
        Ok(Iri::new(text, meta))
    }

    /// [`Iri::parse_sibling`] for owned text, which the result keeps
    /// without copying it.
    ///
    /// # Errors
    ///
    /// Returns `Err` with the error [`Iri::parse`] gives and the text back,
    /// so that its buffer can be reused.
    pub fn parse_sibling_owned(
        &self,
        text: String,
    ) -> Result<Iri<String>, (IriParseError, String)> {
        let known = self.as_str();
        match parse_sibling(
            text.as_bytes(),
            known.as_bytes(),
            self.meta,
            Self::CONSTRAINTS,
        ) {
            Ok(meta) => Ok(Iri::new(text, meta)),
            Err(error) => Err((error, text)),
        }
    }

    /// The scheme and authority: everything before the path, which
    /// [`Iri::parse_sibling`] reuses.
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_rfc3987::Iri;
    ///
    /// assert_eq!(Iri::parse("http://example.org/a?q")?.before_path(), "http://example.org");
    /// assert_eq!(Iri::parse("urn:example:a")?.before_path(), "urn:");
    /// # Ok::<_, iri_rfc3987::IriParseError>(())
    /// ```
    #[must_use]
    pub fn before_path(&self) -> &str {
        &self.as_str()[..self.meta.path_bounds.0]
    }
}

impl<T: Bos<str>> IriRef<T> {
    /// This reference as an [`Iri`], when it has a scheme, without parsing
    /// it again; `None` for a relative reference.
    ///
    /// An absolute namespace held as a reference can then expand names
    /// with [`Iri::with_suffix`].
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_rfc3987::IriRef;
    ///
    /// let namespace = IriRef::parse("http://example.org/ns#")?;
    /// let term = namespace.as_iri().expect("absolute").with_suffix("Person")?;
    /// assert_eq!(term.as_str(), "http://example.org/ns#Person");
    /// assert!(IriRef::parse("ns#")?.as_iri().is_none());
    /// # Ok::<_, iri_rfc3987::IriParseError>(())
    /// ```
    #[must_use]
    pub fn as_iri(&self) -> Option<Iri<&str>> {
        self.has_scheme()
            .then(|| Iri::new(self.as_str(), self.meta))
    }
}
