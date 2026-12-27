//! Resolving against a base with dot segments, compared with the algorithm
//! of RFC 3986 section 5.2, written out here as the RFC has it.

use std::collections::BTreeSet;

use crate::resolve::ResolveError;
use crate::{Iri, IriRef};

/// The five components of the regular expression in RFC 3986 appendix B.
#[derive(Clone, Copy)]
struct Parts<'a> {
    scheme: Option<&'a str>,
    authority: Option<&'a str>,
    path: &'a str,
    query: Option<&'a str>,
    fragment: Option<&'a str>,
}

impl<'a> Parts<'a> {
    fn of(text: &'a str) -> Self {
        let cut = |text: &'a str, at: char| match text.split_once(at) {
            Some((before, after)) => (before, Some(after)),
            None => (text, None),
        };
        let (text, fragment) = cut(text, '#');
        let (text, query) = cut(text, '?');
        let (scheme, text) = match text.split_once(':') {
            Some((scheme, rest)) if !scheme.contains('/') => (Some(scheme), rest),
            _ => (None, text),
        };
        let (authority, path) = match text.strip_prefix("//") {
            Some(rest) => {
                let end = rest.find('/').unwrap_or(rest.len());
                (Some(&rest[..end]), &rest[end..])
            }
            None => (None, text),
        };
        Self {
            scheme,
            authority,
            path,
            query,
            fragment,
        }
    }

    /// Section 5.2.2, then section 5.3.
    fn resolve(self, r: Self) -> String {
        let mut t = Self {
            fragment: r.fragment,
            ..self
        };
        let path;
        if r.scheme.is_some() || r.authority.is_some() {
            t = Self {
                scheme: r.scheme.or(self.scheme),
                ..r
            };
            path = Self::remove_dot_segments(r.path);
        } else if r.path.is_empty() {
            t.query = r.query.or(self.query);
            path = self.path.to_owned();
        } else {
            t.query = r.query;
            path = if r.path.starts_with('/') {
                Self::remove_dot_segments(r.path)
            } else {
                Self::remove_dot_segments(&self.merge(r.path))
            };
        }
        let mut text = format!("{}:", t.scheme.unwrap());
        if let Some(authority) = t.authority {
            text += "//";
            text += authority;
        } else if path.starts_with("//") {
            // The RFC would write a path that reads as an authority here.
            text += "/.";
        }
        text += &path;
        for (mark, part) in [('?', t.query), ('#', t.fragment)] {
            if let Some(part) = part {
                text.push(mark);
                text += part;
            }
        }
        text
    }

    /// Section 5.2.3.
    fn merge(self, path: &str) -> String {
        if self.authority.is_some() && self.path.is_empty() {
            format!("/{path}")
        } else {
            let kept = self.path.rfind('/').map_or(0, |slash| slash + 1);
            format!("{}{path}", &self.path[..kept])
        }
    }

    /// Section 5.2.4, for a path in which `%2E` is written as the dot it is.
    fn remove_dot_segments(path: &str) -> String {
        let decoded: Vec<_> = path
            .split('/')
            .map(|segment| match segment.replace("%2E", ".").as_str() {
                "." => ".",
                ".." => "..",
                _ => segment,
            })
            .collect();
        let mut input = decoded.join("/");
        let mut output = String::new();
        while !input.is_empty() {
            if input.starts_with("../") {
                input.drain(..3);
            } else if input.starts_with("./") || input.starts_with("/./") {
                input.drain(..2);
            } else if input == "/." {
                input.pop();
            } else if input.starts_with("/../") || input == "/.." {
                input.replace_range(..input.len().min(4), "/");
                output.truncate(output.rfind('/').unwrap_or(0));
            } else if input == "." || input == ".." {
                input.clear();
            } else {
                let end = input[1..].find('/').map_or(input.len(), |at| at + 1);
                output.extend(input.drain(..end));
            }
        }
        output
    }
}

fn resolved(base: &str, reference: &str) -> Result<String, ResolveError> {
    let base = Iri::parse(base).unwrap();
    let resolved = IriRef::parse(reference).unwrap().resolve_against(&base)?;
    // The components kept with the result are those of its text.
    let parsed = Iri::parse(resolved.as_str()).unwrap();
    assert_eq!(resolved.path(), parsed.path());
    assert_eq!(
        resolved.authority().map(|a| a.as_str()),
        parsed.authority().map(|a| a.as_str())
    );
    assert_eq!(resolved.query(), parsed.query());
    assert_eq!(resolved.fragment(), parsed.fragment());
    Ok(resolved.into_string())
}

#[test]
fn only_what_follows_the_last_slash_of_the_base_is_replaced() {
    for (path, x, up) in [
        ("/a/b/..", "/a/b/x", "/a/x"),
        ("/a/b/.", "/a/b/x", "/a/x"),
        ("/a/b/../..", "/a/x", "/x"),
        ("/a/b/../", "/a/x", "/x"),
        ("/a/b/%2E%2E", "/a/b/x", "/a/x"),
        ("/a/b/%2e.", "/a/b/x", "/a/x"),
        ("/a/b/%2E", "/a/b/x", "/a/x"),
        ("/a/b/%2E%2E/c", "/a/x", "/x"),
        ("/..", "/x", "/x"),
        ("/.", "/x", "/x"),
    ] {
        for start in ["http://e.org", "file://", "file:"] {
            let base = format!("{start}{path}");
            let of = |reference: &str| resolved(&base, reference).unwrap();
            assert_eq!(of("x"), format!("{start}{x}"), "{base}");
            assert_eq!(of("./x"), format!("{start}{x}"), "{base}");
            assert_eq!(of("x?q"), format!("{start}{x}?q"), "{base}");
            assert_eq!(of("x#f"), format!("{start}{x}#f"), "{base}");
            assert_eq!(of("../x"), format!("{start}{up}"), "{base}");
            assert_eq!(of("%2E%2E/x"), format!("{start}{up}"), "{base}");
            assert_eq!(of(""), base);
            assert_eq!(of("?q"), format!("{base}?q"));
            assert_eq!(of("#f"), format!("{base}#f"));
        }
    }
}

/// All paths of up to `depth` of these segments, without a slash before them.
fn paths(depth: usize) -> BTreeSet<String> {
    const SEGMENTS: [&str; 7] = ["", ".", "..", "%2E%2E", "a", "b.", "..c"];
    let mut paths = BTreeSet::from([String::new()]);
    let mut last = paths.clone();
    for level in 0..depth {
        let longer = last.iter().flat_map(|path| {
            SEGMENTS.map(|segment| {
                if level == 0 {
                    segment.to_owned()
                } else {
                    format!("{path}/{segment}")
                }
            })
        });
        last = longer.collect();
        paths.extend(last.iter().cloned());
    }
    paths
}

#[test]
fn every_result_is_that_of_the_algorithm_of_the_rfc() {
    let mut references: Vec<String> = Vec::new();
    for path in paths(2) {
        references.push(format!("/{path}"));
        references.push(format!("//h/{path}?q"));
        references.push(format!("s:/{path}"));
        references.push(format!("{path}?q/../r#f/../g"));
        references.push(path);
    }
    // A path that starts with `//` is an authority.
    references.retain(|text| IriRef::parse(text.as_str()).is_ok());
    let mut compared = 0;
    for path in paths(3) {
        for start in ["http://e.org/", "file:///", "file:/"] {
            // This one would have an authority.
            if start == "file:/" && path.starts_with('/') {
                continue;
            }
            let base = format!("{start}{path}?o/../p");
            let parts = Parts::of(&base);
            for reference in &references {
                let expected = parts.resolve(Parts::of(reference));
                let actual = resolved(&base, reference).unwrap();
                assert_eq!(actual, expected, "{reference} against {base}");
                compared += 1;
            }
        }
    }
    assert!(compared > 250_000, "{compared}");
}

#[test]
fn a_relative_path_against_an_opaque_base_is_still_refused() {
    for base in ["urn:x", "urn:a/..", "urn:a/b/..", "urn:.."] {
        for reference in ["y", "../y", "?q"] {
            let refused = Err(ResolveError::InvalidReferenceAgainstOpaqueBase);
            assert_eq!(resolved(base, reference), refused);
        }
        assert_eq!(resolved(base, "").unwrap(), base);
        assert_eq!(resolved(base, "#f").unwrap(), format!("{base}#f"));
        assert_eq!(resolved(base, "s:a/../b").unwrap(), "s:a/../b");
    }
}
