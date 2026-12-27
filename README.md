# iri-rfc3987

[![Crates.io](https://img.shields.io/crates/v/iri-rfc3987.svg)](https://crates.io/crates/iri-rfc3987)
[![Documentation](https://docs.rs/iri-rfc3987/badge.svg)](https://docs.rs/iri-rfc3987)
[![CI](https://github.com/legra-ai/iri-rfc3987/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/iri-rfc3987/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Downloads](https://img.shields.io/crates/d/iri-rfc3987.svg)](https://crates.io/crates/iri-rfc3987)

Zero-copy parsing, validation, and resolution for Internationalized Resource
Identifiers (IRIs), based on RFC 3987 and RFC 3986.

## Why this crate

IRIs are structured identifiers, not arbitrary strings. Parsing at the
boundary lets applications reject malformed values early while retaining the
original text and avoiding an allocation when the input is already borrowed.

`iri-rfc3987` keeps the public API deliberately small:

- parsing is explicit and fallible;
- borrowed and owned forms use the same generic types;
- relative references can be resolved against an absolute base;
- parse and resolution failures are typed and carry useful context;
- URI-only types and builder APIs are outside the scope of this crate.

The crate provides two validated types:

- `Iri<T>` for an absolute IRI with a required scheme.
- `IriRef<T>` for an IRI reference, including relative references.

Both types support borrowed parsing with `&str` and owned storage with
`String`:

```rust
use iri_rfc3987::{Iri, IriRef};

let iri = Iri::parse("https://example.org/resource")?;
assert_eq!(iri.as_str(), "https://example.org/resource");

let reference = IriRef::parse("../other")?;
assert!(!reference.has_scheme());
# Ok::<(), iri_rfc3987::IriParseError>(())
```

## Borrowed and owned values

Parsing an `&str` produces a zero-copy `Iri<&str>` or `IriRef<&str>`. Convert
to an owned value only when it must outlive the source string:

```rust
use iri_rfc3987::{Iri, IriRef};

let borrowed: Iri<&str> = Iri::parse("https://example.org/resource")?;
let owned: Iri<String> = borrowed.to_owned();
assert_eq!(owned.as_str(), "https://example.org/resource");

let reference: IriRef<String> = IriRef::parse_owned("../other".to_owned()).unwrap();
assert_eq!(reference.as_str(), "../other");
# Ok::<(), iri_rfc3987::IriParseError>(())
```

`Iri` requires explicit valid input and has no `Default` implementation: the
empty string has no scheme. `IriRef::default()` is a valid empty relative
reference; a document adapter supplies an explicit base before using it as an
RDF IRI.

## Resolving references

`IriRef` accepts absolute and relative references. Resolution follows the
path-merging rules from RFC 3986:

```rust
use iri_rfc3987::{Iri, IriRef};

let base = Iri::parse("https://example.org/a/b/").unwrap();
let reference = IriRef::parse("../image.svg").unwrap();
let resolved = reference.resolve_against(&base).unwrap();

assert_eq!(resolved.as_str(), "https://example.org/a/image.svg");
```

A reference without a path, such as an empty one, `?q` or `#f`, takes the path of the
base as it is written. As the RFC says, every other reference loses its dot
segments, an absolute one too. RDF keeps absolute IRIs as written, so an RDF
reader resolves only what `Iri::parse` does not accept. A base
with a fragment and invalid opaque-base combinations are rejected with a
typed [`ResolveError`](https://docs.rs/iri-rfc3987/latest/iri_rfc3987/enum.ResolveError.html).

Resolution differs from the algorithm of RFC 3986 section 5.2 in four places:

- A segment `%2E` or `%2E%2E` is a dot segment too, because a percent-encoded dot
  is equivalent to a dot (section 6.2.2.2).
- A reference with a scheme and a path without a leading slash, such as
  `urn:a/../b`, keeps its path.
- A relative path or `?q` against a base such as `urn:x`, without an authority and
  without a leading slash, is refused.
- A result without an authority whose path starts with `//` gets `/.` before that
  path. Otherwise the path would read as an authority.

## Mapping to URI-only interfaces

`Iri::to_uri()` and `IriRef::to_uri_reference()` explicitly map validated Unicode
input to owned ASCII-only values using [RFC 3987 section 3.1](https://www.rfc-editor.org/rfc/rfc3987#section-3.1).
The result uses the same IRI types: every URI is also an IRI. New UTF-8 percent
triplets use uppercase hexadecimal; ASCII syntax and preexisting percent escapes
keep their spelling.

```rust
use iri_rfc3987::{Iri, IriRef};

let iri = Iri::parse("https://example.org/café%2f").unwrap();
let uri = iri.to_uri();
assert_eq!(uri.as_str(), "https://example.org/caf%C3%A9%2f");
assert_eq!(iri.as_str(), "https://example.org/café%2f");

let reference = IriRef::parse("../café").unwrap();
assert_eq!(reference.to_uri_reference().as_str(), "../caf%C3%A9");
```

Mapping is a boundary operation, separate from RDF identifier equality and base
resolution. Unicode input is not NFC-normalized. IDNA, scheme-specific admission
and resource retrieval belong to the consuming protocol adapter. The operation
uses checked output-size arithmetic with at most three output bytes per input
UTF-8 byte, then validates the result through the checked constructor. See the
[Unicode mapping contract](docs/decisions/0001-explicit-unicode-uri-mapping.md).

## Validation errors

Parsing never silently accepts an invalid value. `IriParseError::index`
identifies the byte position where validation stopped:

```rust
use iri_rfc3987::Iri;

let error = Iri::<&str>::parse("not an absolute iri").unwrap_err();
assert_eq!(error.index(), 3);
# Ok::<(), iri_rfc3987::IriParseError>(())
```

For a known compile-time constant, `Iri::known` is available when a panic is
preferable to carrying a construction error:

```rust
use iri_rfc3987::Iri;

let rdf_type = Iri::known("http://www.w3.org/1999/02/22-rdf-syntax-ns#type");
assert_eq!(rdf_type.as_str(), "http://www.w3.org/1999/02/22-rdf-syntax-ns#type");
```

## Incremental validation

`IriReferenceValidator` validates arbitrary byte windows in constant space,
including windows that split UTF-8 characters or percent escapes. It does not
retain the reference or allocate a complete string. Call `finish` only after
the source has reached verified EOF; a valid prefix is not a valid complete
reference. Errors are sticky, and their byte offsets refer to the whole input.

```rust
use iri_rfc3987::IriReferenceValidator;

let mut validator = IriReferenceValidator::new();
validator.push(b"https://example.test/caf\xc3")?;
validator.push(b"\xa9?q=%")?;
validator.push(b"20")?;
assert!(validator.finish()?.is_absolute());
# Ok::<(), iri_rfc3987::IriParseError>(())
```

The result distinguishes references with a scheme from relative references.
This API validates syntax; it does not resolve references or retain parsed
component positions. Use `IriRef` when the complete reference is already owned
or borrowed and its components are needed. An IPv6 literal uses a fixed buffer
bounded by its grammar; userinfo, registered names, `IPvFuture` components, paths,
queries and fragments have no imposed length limit.

## Serde

`Iri` and `IriRef` serialize as their validated string representation and
validate again when deserialized:

```rust
use iri_rfc3987::Iri;

let iri = Iri::parse_owned("https://example.org/resource".to_owned()).unwrap();
let encoded = serde_json::to_string(&iri)?;
let decoded: Iri<String> = serde_json::from_str(&encoded)?;

assert_eq!(decoded, iri);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## API overview

| Type | Purpose |
| --- | --- |
| `Iri<T>` | Absolute IRI with a required scheme. |
| `IriRef<T>` | Absolute or relative IRI reference. |
| `IriParseError` | Typed parse failure with a byte index. |
| `ResolveError` | Typed failure while resolving a reference. |
| `TryIntoIri` | Fallible conversion into `Iri<String>`. |

The implementation retains the IRI-specific portion of the parser adapted
from [`fluent-uri`](https://crates.io/crates/fluent-uri) 0.4.1. URI-only types
and builder APIs are intentionally not included.

## License

Copyright © 2026 `DataRoad Inc`, Delaware, USA, trading as Legra.

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
