//! Shared RDF adapter requirements exercised through the public IRI API.
use crate::{Iri, IriRef};

/// Requirement RDF11-IRI-RESOLUTION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-RESOLUTION: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// Relative references become resolved IRIs using the caller's established base.
#[test]
fn rdf_relative_references_resolve_before_abstract_model_admission() {
    let base = Iri::parse("https://example.org/catalog/2026/data?old=1").unwrap();
    for (reference, expected) in [
        ("../rdf", "https://example.org/catalog/rdf"),
        ("./rdf", "https://example.org/catalog/2026/rdf"),
        ("/rdf", "https://example.org/rdf"),
        ("?new=2", "https://example.org/catalog/2026/data?new=2"),
        ("#term", "https://example.org/catalog/2026/data?old=1#term"),
        ("", "https://example.org/catalog/2026/data?old=1"),
        ("//other.example/rdf", "https://other.example/rdf"),
        (
            "https://other.example/a/../rdf",
            "https://other.example/rdf",
        ),
    ] {
        let parsed = IriRef::parse(reference).unwrap();
        let resolved = parsed.resolve_against(&base).unwrap();
        assert_eq!(resolved.as_str(), expected);
        assert_eq!(Iri::parse(resolved.as_str()).unwrap(), resolved);
        assert_eq!(parsed.as_str(), reference);
        if !parsed.has_scheme() {
            assert!(Iri::parse(reference).is_err());
        }
    }
}

/// Requirement RDF11-IRI-RESOLUTION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-RESOLUTION: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// Resolution changes path context without applying URI encoding or RDF identity normalization.
#[test]
fn rdf_resolution_preserves_unicode_and_existing_percent_spelling() {
    let base = Iri::parse("HTTPS://Example.org/données/base/").unwrap();
    let reference = IriRef::parse("../résumé%2f?q=é%2b#𐌀").unwrap();
    let resolved = reference.resolve_against(&base).unwrap();
    assert_eq!(
        resolved.as_str(),
        "HTTPS://Example.org/données/résumé%2f?q=é%2b#𐌀"
    );
    assert_eq!(reference.as_str(), "../résumé%2f?q=é%2b#𐌀");
    assert_ne!(
        resolved,
        Iri::parse("https://example.org/données/résumé%2F?q=é%2B#𐌀").unwrap()
    );
    assert_ne!(
        resolved,
        Iri::parse("HTTPS://Example.org/donn%C3%A9es/r%C3%A9sum%C3%A9%2f?q=%C3%A9%2b#%F0%90%8C%80")
            .unwrap()
    );
}

/// Requirement RDF11-IRI-RESOLUTION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-RESOLUTION: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// Checked transport preserves a resolved IRI, while rejecting a relative reference as an absolute IRI.
#[test]
fn rdf_resolved_iri_transport_preserves_resolution_boundary() {
    let base = Iri::parse("https://example.org/base/").unwrap();
    let reference = IriRef::parse("../café#term").unwrap();
    let resolved = reference.resolve_against(&base).unwrap();
    let wire = serde_json::to_string(&resolved).unwrap();
    let decoded: Iri<String> = serde_json::from_str(&wire).unwrap();
    assert_eq!(decoded, resolved);
    let relative_wire = serde_json::to_string(&reference).unwrap();
    assert!(serde_json::from_str::<Iri<String>>(&relative_wire).is_err());
    let decoded_reference: IriRef<String> = serde_json::from_str(&relative_wire).unwrap();
    assert_eq!(decoded_reference.resolve_against(&base).unwrap(), resolved);
}
