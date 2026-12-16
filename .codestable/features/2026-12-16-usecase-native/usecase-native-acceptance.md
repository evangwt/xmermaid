# Native use case diagrams

The scope is the standard subset of the [Mermaid 12.4.1 use case syntax](https://mermaid.js.org/syntax/usecase.html); this does not raise the SDK's global compatibility baseline or introduce an upstream renderer. The SDK reports these diagrams as partial support.

## Parsing and geometry

- A declared actor keeps its identifier, caption and assigned system. A declared use case may have an elliptical or rectangular body, including the bare identifier and stable quoted-name form. Node references can be declared later, but unresolved endpoints are rejected.
- Flat named system boundaries enclose only their declared actors and cases. If two group boxes or unrelated actors collide, move the affected member set together across the rank direction. Recompute cross-group ports while preserving relationship identity.
- Associations carry real left/right markers and captions. A solid label mentioning "include" remains a solid association. Include and extend are dashed, labeled and directed to their declared targets. Generalization points from the specialization to the general case or actor; endpoints must be the same kind.
- Unsupported actor/boundary metadata, notes, JSON, rich Markdown, classes, advanced edge IDs and color/layout features are not silently emulated. Known Mermaid engine/look settings yield a diagnostic even when the plain structure can be rendered.
- The native Live sample demonstrates one accessible entry to this family, without touching the dependency pin or requiring external network access.

## Regression evidence

Use the frozen reference corpus, crossed over separate plain/explicit operator seeds, wrong endpoint types and directions, inappropriate metadata, and system ownership. Compare actual Live previews on wide and narrow screens against their exported SVG opened independently. Existing charts may gain their authored multiline accessible description through the separately verified shared metadata fix; that does not change geometry.
