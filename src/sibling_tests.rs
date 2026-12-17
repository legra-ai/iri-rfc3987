//! `Iri::parse_sibling` agrees with parsing the text alone.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Iri;

const KNOWN: [&str; 12] = [
    "http://example.org/resource/1",
    "http://example.org",
    "http://example.org:80/a?q#f",
    "http://user@example.org/a",
    "http://[::1]/v6/",
    "http://192.0.2.1/x",
    "urn:example:a",
    "mailto:someone@example.org",
    "file:///etc/hosts",
    "http:",
    "http://example.org/a?q",
    "http://example.org#f",
];

const TEXTS: [&str; 28] = [
    "http://example.org/resource/1",
    "http://example.org/resource/2",
    "http://example.org",
    "http://example.org/",
    "http://example.org?q",
    "http://example.org#f",
    "http://example.orgx/a",
    "http://example.org:80/b",
    "http://example.org:8080/b",
    "http://example.org/a b",
    "http://example.org/%4",
    "http://example.org/é",
    "http://example.org/a?\u{E000}",
    "http://example.org/a#f#g",
    "http://user@example.org/b",
    "http://[::1]/v6/z",
    "http://192.0.2.1/y",
    "urn:example:b",
    "urn://host/p",
    "urn:",
    "mailto:other@example.org",
    "file:///etc/passwd",
    "file://host/x",
    "http:/x",
    "http:",
    "http://",
    "ftp://example.org/a",
    "",
];

/// The comparable parts of a parsed IRI.
fn parts(iri: &Iri<&str>) -> Vec<String> {
    Vec::from([
        String::from(iri.as_str()),
        String::from(iri.scheme().as_str()),
        format!("{:?}", iri.authority().map(|a| String::from(a.as_str()))),
        format!("{:?}", iri.authority().map(|a| String::from(a.host()))),
        format!(
            "{:?}",
            iri.authority()
                .and_then(|a| a.port().map(|p| String::from(p.as_str())))
        ),
        String::from(iri.path().as_str()),
        format!("{:?}", iri.query().map(|q| String::from(q.as_str()))),
        format!("{:?}", iri.fragment().map(|f| String::from(f.as_str()))),
    ])
}

#[test]
fn parse_sibling_matches_parsing_the_text_alone() {
    for known in KNOWN {
        let parsed = Iri::parse(known).expect("valid known IRI");
        for text in TEXTS {
            let owned = parsed.parse_sibling_owned(String::from(text));
            assert_eq!(
                owned.as_ref().map(Iri::as_str).map_err(|(error, _)| *error),
                parsed.parse_sibling(text).map(|iri| iri.as_str()),
                "{known} beside owned {text}"
            );
            match (Iri::parse(text), parsed.parse_sibling(text)) {
                (Ok(alone), Ok(sibling)) => {
                    assert_eq!(parts(&sibling), parts(&alone), "{known} beside {text}");
                }
                (Err(alone), Err(sibling)) => {
                    assert_eq!(sibling, alone, "{known} beside {text}");
                }
                (alone, sibling) => panic!(
                    "{known} beside {text}: alone {:?}, sibling {:?}",
                    alone.is_ok(),
                    sibling.is_ok()
                ),
            }
        }
    }
}
