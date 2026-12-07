# ADR 0001: Explicit Unicode IRI-to-URI boundary mapping

The IRI types own explicit [RFC 3987 section 3.1](https://www.rfc-editor.org/rfc/rfc3987#section-3.1)
mapping for validated input in a Unicode encoding. `Iri::to_uri` returns an owned
ASCII-only `Iri<String>` with a scheme; `IriRef::to_uri_reference` returns an owned
ASCII-only `IriRef<String>` and preserves whether the source has a scheme. Every
URI is also an IRI, so this contract uses the IRI type family without a URI-only
type or a second parser.

Unicode input follows step 1(c), without Unicode normalization. Each non-ASCII
character's UTF-8 octets map to uppercase percent triplets. ASCII syntax and
preexisting percent escapes retain their spelling. Mapping does not resolve a
base, remove dot segments, alter case, or supply a default URI. Input identity,
equality and hashing use the original IRI spelling rather than mapped output.
The operation is identity on ASCII URI input and is idempotent.

[IRI-to-URI interfaces](https://www.rfc-editor.org/rfc/rfc3987#section-6.2) apply
mapping at the consuming URI-only boundary. Protocol adapters own optional IDNA
conversion, scheme-specific validation and resource retrieval. Input methods
accept validated Unicode IRI values; raw human input and non-Unicode character
set conversion belong to input adapters.

Output growth is at most three times the UTF-8 input length. Capacity arithmetic
is checked, and the checked IRI constructor validates the complete output before
returning a value. Capacity or invariant failures terminate the operation rather
than returning partial or substituted output. The transformation has no global
state, filesystem access or network access.

The dated [RDF 1.1 IRI contract](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-IRIs)
and [RDF 1.2 IRI contract](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-IRIs)
require URI mapping when an operation is defined only for URIs. Requirement-linked
Rust tests establish UTF-8 mapping, ASCII and percent preservation, Unicode
non-normalization, relative-reference behavior, idempotence and checked transport.
These assertions do not establish protocol-specific resource retrieval.
