//! RFC 3986 section 5.2.2 takes the path of the base as it is for a reference
//! without a path, and removes dot segments in every other branch.

use crate::imp::RiMaybeRef as _;
use crate::resolve::{ResolveError, resolve};
use crate::{Iri, IriRef};

fn resolved(base: &str, reference: &str) -> String {
    IriRef::parse(reference)
        .unwrap()
        .resolve_against(&Iri::parse(base).unwrap())
        .unwrap()
        .into_string()
}

/// The result when a path above the root is refused.
fn strict(base: &str, reference: &str) -> Result<String, ResolveError> {
    resolve(
        Iri::parse(base).unwrap().make_ref(),
        IriRef::parse(reference).unwrap().make_ref(),
        false,
    )
    .map(|(text, _)| text)
}

#[test]
fn a_reference_without_a_path_keeps_the_path_of_the_base() {
    for base in [
        "http://e.org/a/../b",
        "http://e.org/a/./b/..",
        "http://e.org/a/b/.",
        "http://e.org/../b",
        "http://e.org/a/%2E%2e/b",
        "http://e.org",
        "file:/a/../b",
        "urn:/.//b",
        "urn:x",
    ] {
        assert_eq!(resolved(base, ""), base);
        assert_eq!(resolved(base, "#f/../g"), format!("{base}#f/../g"));
        assert_eq!(resolved(&format!("{base}?o"), ""), format!("{base}?o"));
        assert_eq!(resolved(&format!("{base}?o"), "#f"), format!("{base}?o#f"));
        assert_eq!(strict(base, "#f").unwrap(), format!("{base}#f"));
        if base != "urn:x" {
            assert_eq!(resolved(base, "?q/../r"), format!("{base}?q/../r"));
            assert_eq!(resolved(&format!("{base}?o"), "?q"), format!("{base}?q"));
        }
    }
}

#[test]
fn every_other_reference_loses_its_dot_segments() {
    let base = "http://e.org/a/../b/c";
    for (reference, expected) in [
        ("d", "http://e.org/b/d"),
        (".", "http://e.org/b/"),
        ("../d", "http://e.org/d"),
        ("/x/../d", "http://e.org/d"),
        ("//h/x/../d", "http://h/d"),
        ("http://h/x/../d", "http://h/d"),
    ] {
        assert_eq!(resolved(base, reference), expected);
    }
}

#[test]
fn a_path_above_the_root_is_still_found() {
    for (base, reference) in [
        ("http://e.org/a", "../b"),
        ("http://e.org/../a", "b"),
        ("http://e.org/a", "http://e.org/../b"),
    ] {
        assert_eq!(strict(base, reference), Err(ResolveError::PathUnderflow));
    }
}

/// Without an authority, a path must not start with `//`.
#[test]
fn a_path_does_not_become_an_authority() {
    assert_eq!(resolved("file:/a", "/.//b"), "file:/.//b");
    assert_eq!(resolved("file:/a/b", "..//c"), "file:/.//c");
    assert_eq!(resolved("file:/.//b", "?q"), "file:/.//b?q");
}
