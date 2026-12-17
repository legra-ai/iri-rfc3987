//! `Iri::with_suffix` agrees with parsing the whole result.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Iri;

const BASES: [&str; 14] = [
    "http://snomed.info/id/",
    "http://example.org/ns#",
    "http://example.org/a/b",
    "http://example.org/a?q=",
    "http://example.org/a?q#",
    "http://example.org/#",
    "http://example.org",
    "http://example.org:",
    "http://example.org:80",
    "urn:example:",
    "mailto:",
    "http:",
    "file:///",
    "http://[::1]/v6/",
];

const SUFFIXES: [&str; 22] = [
    "",
    "138875005",
    "Person",
    "a/b/c",
    "a.b-c_d",
    "?x=1",
    "#frag",
    "?q#f",
    "#f#g",
    "a b",
    "%41",
    "%4",
    "%",
    ":",
    "//host/path",
    "é",
    "\u{FFF0}",
    "\u{E000}",
    "@x",
    "[",
    "8080",
    "x?y?z",
];

/// The comparable parts of a parsed IRI.
fn parts(iri: &Iri<String>) -> Vec<String> {
    let borrowed = iri.borrow();
    Vec::from([
        String::from(borrowed.as_str()),
        String::from(borrowed.scheme().as_str()),
        format!(
            "{:?}",
            borrowed.authority().map(|a| String::from(a.as_str()))
        ),
        String::from(borrowed.path().as_str()),
        format!("{:?}", borrowed.query().map(|q| String::from(q.as_str()))),
        format!(
            "{:?}",
            borrowed.fragment().map(|f| String::from(f.as_str()))
        ),
    ])
}

#[test]
fn with_suffix_matches_parsing_the_whole_iri() {
    for base in BASES {
        let parsed = Iri::parse(base).expect("valid base");
        for suffix in SUFFIXES {
            let whole = Iri::parse_owned(format!("{base}{suffix}"));
            let appended = parsed.with_suffix(suffix);
            let reused = parsed
                .with_suffix_in(suffix, String::from("previous content"))
                .map_err(|(error, _)| error);
            assert_eq!(
                reused.as_ref().map(Iri::as_str).map_err(Clone::clone),
                appended.as_ref().map(Iri::as_str).map_err(Clone::clone),
                "{base} + {suffix} into a buffer"
            );
            match (whole, appended) {
                (Ok(whole), Ok(appended)) => {
                    assert_eq!(parts(&appended), parts(&whole), "{base} + {suffix}");
                }
                (Err((whole, _)), Err(appended)) => {
                    assert_eq!(appended, whole, "{base} + {suffix}");
                }
                (whole, appended) => {
                    panic!(
                        "{base} + {suffix}: whole {:?}, appended {:?}",
                        whole.is_ok(),
                        appended.is_ok()
                    );
                }
            }
        }
    }
}
