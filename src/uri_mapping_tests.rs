//! RDF and RFC3987 requirements for explicit Unicode-to-URI boundary mapping.
use crate::{Iri, IriRef};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn hash<T: Hash>(value: &T) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

/// Requirement RDF11-IRI-TO-URI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-TO-URI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// RFC3987 section3.1 step2 maps admitted nonASCII UTF8 octets, including query private-use characters.
#[test]
fn uri_mapping_encodes_unicode_utf8_in_every_iri_component() {
    let source = Iri::parse("https://usér@résumé.example/é/𐌀?q=\u{e000}#Ω").unwrap();
    let mapped = source.to_uri();
    assert_eq!(
        mapped.as_str(),
        "https://us%C3%A9r@r%C3%A9sum%C3%A9.example/%C3%A9/%F0%90%8C%80?q=%EE%80%80#%CE%A9"
    );
    assert!(mapped.as_str().is_ascii());
    assert_eq!(Iri::parse(mapped.as_str()).unwrap(), mapped);
    assert_eq!(
        source.as_str(),
        "https://usér@résumé.example/é/𐌀?q=\u{e000}#Ω"
    );
}

/// Requirement RDF11-IRI-TO-URI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-TO-URI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// RFC3987 section3.1 leaves URI syntax and prior percent-encoded sequences unchanged.
#[test]
fn uri_mapping_is_identity_on_ascii_and_retains_percent_spelling() {
    for text in [
        "",
        "../a%2fb?x=%e9#f",
        "?q=x+y%20z",
        "#fragment",
        "https://user:pw@[2001:db8::1]:443/a/../b?x=1&y=%2f#f",
        "urn:a:b",
    ] {
        let source = IriRef::parse(text).unwrap();
        let mapped = source.to_uri_reference();
        assert_eq!(mapped.as_str(), text);
        assert_eq!(mapped.has_scheme(), source.has_scheme());
        assert_eq!(mapped.to_uri_reference(), mapped);
    }
    let source = Iri::parse("HTTPS://Example.org:443/a/../%7e?x=é%2f#fragment").unwrap();
    assert_eq!(
        source.to_uri().as_str(),
        "HTTPS://Example.org:443/a/../%7e?x=%C3%A9%2f#fragment"
    );
}

/// Requirement RDF11-IRI-TO-URI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-TO-URI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// RFC3987 section3.1 step1(c) applies directly to Unicode input without NFC normalization.
#[test]
fn uri_mapping_does_not_normalize_unicode_or_change_identifier_identity() {
    let decomposed = Iri::parse("https://example.org/cafe\u{301}").unwrap();
    let composed = Iri::parse("https://example.org/café").unwrap();
    let before = hash(&decomposed);
    let mapped = decomposed.to_uri();
    assert_eq!(mapped.as_str(), "https://example.org/cafe%CC%81");
    assert_eq!(composed.to_uri().as_str(), "https://example.org/caf%C3%A9");
    assert_ne!(mapped, composed.to_uri());
    assert_ne!(mapped, decomposed);
    assert_eq!(hash(&decomposed), before);
    assert_eq!(decomposed.as_str(), "https://example.org/cafe\u{301}");
    assert_eq!(mapped.to_uri(), mapped);
}

/// Requirement RDF11-IRI-TO-URI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-TO-URI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// Relative-reference mapping retains relative status and does not perform base resolution.
#[test]
fn uri_mapping_preserves_relative_reference_semantics_and_owned_inputs() {
    let source = IriRef::parse_owned("../café?q=𐌀#é".to_owned()).unwrap();
    let mapped = source.to_uri_reference();
    assert_eq!(mapped.as_str(), "../caf%C3%A9?q=%F0%90%8C%80#%C3%A9");
    assert!(!mapped.has_scheme());
    assert!(Iri::parse(mapped.as_str()).is_err());
    assert_eq!(source.as_str(), "../café?q=𐌀#é");
    let base = Iri::parse_owned("https://example.org/a/".to_owned()).unwrap();
    assert_eq!(
        mapped.resolve_against(&base).unwrap().as_str(),
        "https://example.org/caf%C3%A9?q=%F0%90%8C%80#%C3%A9"
    );
}

/// Requirement RDF11-IRI-TO-URI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-TO-URI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// Mapping output is a checked ASCII-only IRI that survives Serde transport without unchecked reconstruction.
#[test]
fn uri_mapping_outputs_round_trip_through_checked_transport() {
    let absolute = Iri::parse("https://example.org/é").unwrap().to_uri();
    let wire = serde_json::to_string(&absolute).unwrap();
    let decoded: Iri<String> = serde_json::from_str(&wire).unwrap();
    assert_eq!(decoded, absolute);
    let relative = IriRef::parse("../é").unwrap().to_uri_reference();
    let wire = serde_json::to_string(&relative).unwrap();
    let decoded: IriRef<String> = serde_json::from_str(&wire).unwrap();
    assert_eq!(decoded, relative);
    assert!(serde_json::from_str::<Iri<String>>(r#""https://exa mple.org/""#).is_err());
}

/// Requirement RDF11-IRI-TO-URI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs>.
/// Requirement RDF12-IRI-TO-URI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs>.
/// RFC3987 section2.2 Unicode and private-use boundaries all use section3.1 UTF8 mapping.
#[test]
fn uri_mapping_covers_unicode_and_private_use_range_boundaries() {
    for (character, expected) in [
        ('\u{a0}', "%C2%A0"),
        ('\u{d7ff}', "%ED%9F%BF"),
        ('\u{f900}', "%EF%A4%80"),
        ('\u{fdcf}', "%EF%B7%8F"),
        ('\u{fdf0}', "%EF%B7%B0"),
        ('\u{ffef}', "%EF%BF%AF"),
        ('\u{10000}', "%F0%90%80%80"),
        ('\u{1fffd}', "%F0%9F%BF%BD"),
        ('\u{20000}', "%F0%A0%80%80"),
        ('\u{2fffd}', "%F0%AF%BF%BD"),
        ('\u{e1000}', "%F3%A1%80%80"),
        ('\u{efffd}', "%F3%AF%BF%BD"),
        ('\u{e000}', "%EE%80%80"),
        ('\u{f8ff}', "%EF%A3%BF"),
        ('\u{f0000}', "%F3%B0%80%80"),
        ('\u{ffffd}', "%F3%BF%BF%BD"),
        ('\u{100000}', "%F4%80%80%80"),
        ('\u{10fffd}', "%F4%8F%BF%BD"),
    ] {
        let source = Iri::parse_owned(format!("https://example.org/?q={character}")).unwrap();
        let mapped = source.to_uri();
        assert_eq!(
            mapped.as_str(),
            format!("https://example.org/?q={expected}")
        );
        assert!(mapped.as_str().len() <= source.as_str().len() * 3);
    }
    let uri = Iri::parse("https://example.org/%ff%00%F0%80").unwrap();
    assert_eq!(uri.to_uri(), uri);
}
