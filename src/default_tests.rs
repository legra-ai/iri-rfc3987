//! Checked-type construction invariants around the valid empty reference default.
use crate::{Iri, IriRef};

/// Requirement RDF11-IRI-SYNTAX: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-SYNTAX: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// An empty default is a relative reference, never an absolute RDF IRI.
#[test]
fn empty_reference_defaults_preserve_the_absolute_iri_boundary() {
    let owned = IriRef::<String>::default();
    let borrowed = IriRef::<&str>::default();
    assert_eq!(owned.as_str(), "");
    assert_eq!(borrowed.as_str(), "");
    assert!(!owned.has_scheme());
    assert!(!borrowed.has_scheme());
    assert_eq!(IriRef::parse(owned.as_str()).unwrap(), owned);
    assert_eq!(IriRef::parse(borrowed.as_str()).unwrap(), borrowed);
    assert!(Iri::parse(owned.as_str()).is_err());
    assert!(Iri::parse(borrowed.as_str()).is_err());
}

/// Requirement RDF11-IRI-SYNTAX: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-SYNTAX: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// Default references retain the same checked transport and resolution as parsed empty references.
#[test]
fn empty_reference_default_round_trips_and_resolves_with_an_explicit_base() {
    let reference = IriRef::<String>::default();
    let wire = serde_json::to_string(&reference).unwrap();
    let decoded: IriRef<String> = serde_json::from_str(&wire).unwrap();
    assert_eq!(decoded, reference);
    assert!(serde_json::from_str::<Iri<String>>(&wire).is_err());
    let base = Iri::parse("https://example.org/base?query").unwrap();
    assert_eq!(decoded.resolve_against(&base).unwrap(), base);
}
