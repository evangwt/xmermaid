# Native requirement structure

Reference: [Mermaid 12.4.1 requirement syntax](https://mermaid.js.org/syntax/requirementDiagram.html) and [pinned relationship data](https://raw.githubusercontent.com/mermaid-js/mermaid/mermaid%4012.4.1/packages/mermaid/src/diagrams/requirement/requirementDb.ts).

The Rust AST keeps requirement and element records separately. Requirement labels retain ID, text, risk and verification method; element labels retain type and document reference. Document references are plain SVG text, not links or fetches. Reversed text normalizes to source→destination only once. Undeclared or duplicate endpoints are errors, not inferred nodes. The layout follows the explicit TB/BT/LR/RL directions and uses TB when unspecified (previously hard-coded LR).

The SVG draws the contains circle-cross at the relationship's source on a solid line. The other six relation types use a dashed path and an open arrow at the target. A second distinct relationship cannot use an already occupied rectangular target port where a clear alternative route exists; blocked alternative routes fall back to the existing layout.

Requirement and element nodes also support bounded `style`, `classDef`, `class`, and `:::class` styling. The native precedence is default class, then assigned classes in source order, then direct properties; later values replace only their own property. An unassigned definition does not paint a node. Supported values are safe hex/CSS named colors, stroke width up to 16px, spaced numeric dash patterns, and bold/normal text. A custom hex fill without explicit text color gets contrasting black or white text; an explicit text color wins. Unknown targets, unknown classes, and unsafe or unhandled properties refuse to draw instead of partly applying the style.

The native renderer does not try to reproduce the upstream ELK/Dagre renderer, neo/classic looks, rich markdown emphasis or arbitrary CSS. The plain topology of the official classic-config example can render without its selected upstream look. Do not promote it to equivalent support on that basis.

Regression evidence: compare the official larger example, explicit directions, actual checkout shared-port before/after, unknown endpoint and false reverse-arrow control. Confirm 390/768/1440 px light and dark, actual native editor and independent SVG reopening, with no external requests. The source/preview and SVG use the original user code rather than a rewritten subset. Verification of this family does not mean every Mermaid example or every possible layout passed.
