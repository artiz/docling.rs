# Issue ledger

Format: `#<n> | <status> | <branch or reason> | <UTC timestamp>` — one line per
event, appended; the **last** line for an issue is its state.

Statuses: `claimed` (in progress; stale after 4 h) · `partial` (one slice shipped,
the issue still has open parts — the reason column lists them as `left: …`) ·
`fixed` (every part done) · `not-a-bug` · `duplicate` · `needs-info` · `skipped`.

Gradual implementation: an issue whose last line is `partial` is **still
eligible** — a run claims it again for one of the `left:` parts (claim line names
the part, branch `claude/issue-<n>-<part>`), and closes it out with `fixed` only
when nothing is left. Leftovers that wait on something (an unreleased upstream,
another branch landing) are written `left (blocked: …): …` and skipped until
unblocked. A `fixed` line carrying "… left" from before this header counts as
`partial`.

## Entries

#915 | fixed | claude/issue-915-ocr-cell-confidence | 2026-10-28T23:00Z
#916 | fixed | claude/issue-916-render-omissions | 2026-10-29T06:00Z
#917 | fixed | claude/issue-917-render-feature | 2026-10-29T06:00Z
#918 | fixed | claude/issue-918-ris-amp | 2026-10-29T00:40Z
#919 | fixed | claude/issues-919-923-pdf-text-layer | 2026-10-29T03:55Z
#920 | fixed | claude/issues-919-923-pdf-text-layer | 2026-10-29T03:55Z
#921 | skipped | word gap is docling-parse's avg-char-width*0.33 threshold (dp_lines.rs port); changing it moves every PDF baseline, needs models + fixture (gist unreachable) to validate | 2026-10-29T03:55Z
#922 | fixed | claude/issues-919-923-pdf-text-layer | 2026-10-29T03:55Z
#923 | fixed | claude/issues-919-923-pdf-text-layer | 2026-10-29T03:55Z
#934 | skipped | feature request not a bug: recovery is correct; wants a new public repair-provenance API that lopdf 0.45 discards (Stream::new overwrites /Length) — needs maintainer API design or lopdf patch | 2026-10-30T06:50Z
#936 | fixed | claude/issue-936-sideways-outlines | 2026-10-30T19:50Z
#938 | fixed | claude/issue-938-bounded-repairs | 2026-10-31T03:13Z
#942 | skipped | release-asset provenance/licence manifest request (mutable models-v1 release, upstream revisions unverifiable offline); needs maintainer design, not a code bug | 2026-10-31T07:00Z
#945 | skipped | OCR detector perf tuning; acceptance needs .models + docling-parse shim (absent here) to measure FUNSD recall, snapshots and time/memory; cannot validate | 2026-10-31T12:00Z
#947 | fixed | claude/issue-947-det-box-crop-outside | 2026-10-31T15:27Z
#951 | fixed | claude/issue-951-models-immutable | 2026-11-01T07:00Z
#952 | skipped | audit-report request, no code bug: paste/ttf-parser are unmaintained with no drop-in maintained replacement; swapping deps is a maintainer supply-chain decision | 2026-11-01T08:00Z
#953 | skipped | licence/attribution notice request for zune-inflate (docs/NOTICE; upstream-crate provenance), not a code bug | 2026-11-01T08:00Z
#954 | skipped | provenance/SBOM request about Microsoft's ORT binary; nothing actionable in this repo beyond docs | 2026-11-01T08:00Z
#955 | skipped | model training/conversion lineage records follow-up to #942; needs maintainer/upstream data, docs/manifest only | 2026-11-01T08:00Z
#970 | fixed | claude/issue-970-preserve-order-feature | 2026-11-02T03:46Z
#973 | fixed | claude/issue-973-models-catalog | 2026-11-02T05:57Z
#979 | fixed | claude/issue-979-calamine-0.38 | 2026-11-03T21:46Z
#984 | fixed | claude/issue-984-text-layer-order | 2026-11-05T05:50Z
#987 | fixed | claude/issue-987-hybrid-table-overflow | 2026-11-05T20:17Z
#990 | fixed | claude/issue-990-tableformer-bbox-chunks | 2026-11-06T05:46Z
#994 | fixed | claude/issue-994-form-cache | 2026-11-06T22:13Z
#998 | fixed | claude/issue-998-reading-order | 2026-11-07T20:24Z
#999 | skipped | needs .models (layout/OCR/TableFormer) + scanned fixture to reproduce and validate the auto-mode bitmap OCR merge; none in this container | 2026-11-07T19:19Z
#1000 | fixed | claude/issue-1000-tf-degenerate | 2026-11-07T20:51Z
#1001 | fixed | claude/issue-1001-pdf-text-normalize | 2026-11-07T21:15Z
#1002 | fixed | claude/issue-1002-pua-bullets | 2026-11-07T21:56Z
#1003 | skipped | docling-parse 7 probes the embedded glyph outline (blank -> space, inked -> U+FFFD, text.h add_cell); needs glyph-ink detection for Type1/CFF/TrueType in textparse + baseline refresh, larger than the issue's scope | 2026-11-07T21:21Z
#1004 | fixed | claude/issue-1004-heading-keywords | 2026-11-07T22:26Z
#1005 | skipped | blocked on #997 (assigned): upstream's script runs are an InlineGroup held by the text item (docling-core 2.106 schema); our flat JSON/HTML export renders InlineGroup as plain text, so <sup>/<sub> cannot surface until #997 lands | 2026-11-07T23:18Z
#1006 | fixed | claude/issue-1006-broken-text-layer | 2026-11-08T07:19Z
#1007 | fixed | claude/issue-1007-embedded-picture-images | 2026-11-08T07:30Z
#1008 | skipped | blocked on #997 (assigned): ticket says "After ticket A" — DocLang 0.9 whitespace/inline-group contract comes from A; doing it first would conflict with claude/issue-996-997-inline-contract | 2026-11-08T03:16Z
#1009 | claimed | claude/issues-1009-1010-footnotes | 2026-11-08T03:16Z
#1010 | claimed | claude/issues-1009-1010-footnotes | 2026-11-08T03:16Z
#1010 | skipped | blocked on #997 (assigned): upstream's JATS table notes are empty footnote wrappers over inline runs whose whitespace/printing follows A's InlineGroup contract (docling-core 2.106 prints the runs through the body walk); the footnote plumbing it needs lands with #1009 (claude/issues-1009-1010-footnotes) | 2026-11-08T03:40Z
#1011 | claimed | claude/issue-1011-html-escape-code | 2026-11-08T05:16Z
#1012 | claimed | claude/issue-1012-rich-heading-chunks | 2026-11-08T07:16Z
#1009 | fixed | claude/issue-1009-footnotes | 2026-11-08T07:20Z
#1011 | fixed | claude/issue-1011-html-escape-code | 2026-11-08T06:20Z
#1013 | claimed | claude/issue-1013-latex-title-braces | 2026-11-08T07:21Z
#1013 | fixed | claude/issue-1013-latex-title-braces | 2026-11-08T07:46Z
#1014 | claimed | claude/issues-1014-1042-docling-json-reader | 2026-11-08T07:50Z
#1042 | claimed | claude/issues-1014-1042-docling-json-reader | 2026-11-08T07:50Z
#1012 | fixed | claude/issue-1012-rich-heading-chunks | 2026-11-08T08:06Z
#1026 | claimed | claude/issue-1026-csv-sep-line | 2026-11-08T08:07Z
#1014 | fixed | claude/issues-1014-1042-docling-json-reader | 2026-11-08T08:06Z
#1042 | fixed | claude/issues-1014-1042-docling-json-reader | 2026-11-08T08:06Z
#1026 | fixed | claude/issue-1026-csv-sep-line | 2026-11-08T09:03Z
#1028 | claimed | claude/issue-1028-uspto-sigma | 2026-11-08T09:04Z
#1015 | claimed | claude/issue-1015-jats-content | 2026-11-08T09:16Z
#1015 | fixed | claude/issue-1015-jats-content | 2026-11-08T10:06Z
#1016 | claimed | claude/issue-1016-rich-table-cells | 2026-11-08T10:07Z
#1028 | fixed | claude/issue-1028-uspto-sigma | 2026-11-08T10:36Z
#1017 | claimed | claude/issue-1017-docx-lvloverride | 2026-11-08T11:16Z
#1016 | fixed | claude/issue-1016-rich-table-cells | 2026-11-08T12:03Z
#1017 | fixed | claude/issue-1017-docx-lvloverride | 2026-11-08T12:24Z
#1018 | claimed | claude/issue-1018-pptx-autonum-picfill | 2026-11-08T12:26Z
#1018 | fixed | claude/issue-1018-pptx-autonum-picfill | 2026-11-08T13:07Z
#1020 | claimed | claude/issue-1020-xlsx-errors-chart-cap | 2026-11-08T13:10Z
#1019 | claimed | claude/issue-1019-xlsx-cell-images | 2026-11-08T13:16Z
#1021 | claimed | claude/issue-1021-latex-href | 2026-11-08T13:16Z
#1020 | fixed | claude/issue-1020-xlsx-errors-chart-cap | 2026-11-08T13:45Z
#1021 | fixed | claude/issue-1021-latex-href | 2026-11-08T14:02Z
#1019 | fixed | claude/issue-1019-xlsx-cell-images | 2026-11-08T14:34Z
#1022 | claimed | claude/issues-1022-1040-md-reader | 2026-11-08T14:35Z
#1040 | claimed | claude/issues-1022-1040-md-reader | 2026-11-08T14:35Z
#1023 | claimed | claude/issue-1023-html-caption-pre-tfoot | 2026-11-08T15:16Z
#1022 | fixed | claude/issues-1022-1040-md-reader | 2026-11-08T15:40Z
#1040 | fixed | claude/issues-1022-1040-md-reader | 2026-11-08T15:40Z
#1024 | claimed | claude/issues-1024-1025-asciidoc | 2026-11-08T15:50Z
#1025 | claimed | claude/issues-1024-1025-asciidoc | 2026-11-08T15:50Z
#1041 | claimed | claude/issue-1041-chunker-table-caption-refs | 2026-11-08T16:02Z
#1027 | claimed | claude/issue-1027-epub-links-paths | 2026-11-08T17:16Z
#1024 | fixed | claude/issues-1024-1025-asciidoc | 2026-11-08T17:58Z
#1025 | fixed | claude/issues-1024-1025-asciidoc | 2026-11-08T17:58Z
#1041 | duplicate | fixed upstream meanwhile by PR #1062 (claude/issue-1041-chunker-caption-refs) | 2026-11-08T18:03Z
#1029 | claimed | claude/issue-1029-text-decoding | 2026-11-08T18:04Z
#1030 | claimed | claude/issue-1030-bare-relative-images | 2026-11-08T18:13Z
#1023 | fixed | claude/issue-1023-html-caption-pre-tfoot | 2026-11-08T18:32Z
#1027 | fixed | claude/issue-1027-epub-links-paths | 2026-11-08T18:32Z
#1030 | fixed | claude/issue-1030-bare-relative-images | 2026-11-08T19:06Z
#1031 | skipped | full port of upstream's Numbers backend (TST table tiles/cell storage, decimal128, dates/durations, charts, iWork'09 XML) with no TST reader in-tree; too large for a scheduled-run slot, needs a dedicated session | 2026-11-08T19:06Z
#1032 | claimed | claude/issue-1032-icalendar | 2026-11-08T19:06Z
#1033 | claimed | claude/issue-1033-boxnote | 2026-11-08T19:53Z
#1029 | fixed | claude/issue-1029-text-decoding | 2026-11-08T20:06Z
#1032 | fixed | claude/issue-1032-icalendar | 2026-11-08T20:26Z
#1034 | claimed | claude/issue-1034-afp | 2026-11-08T21:18Z
#1065 | claimed | claude/issue-1065-chunker-dollar | 2026-11-08T21:18Z
#1034 | claimed | claude/issue-1034-afp | 2026-11-09T01:18Z
#1065 | claimed | claude/issue-1065-chunker-dollar | 2026-11-09T03:17Z
#1065 | fixed | claude/issue-1065-chunker-dollar | 2026-11-09T05:52Z
#1034 | duplicate | a parallel run pushed claude/issue-1034-afp (631fb45) first; this run's equivalent port (local f986636) not pushed | 2026-11-09T06:04Z
#1034 | fixed | claude/issue-1034-afp | 2026-11-09T06:06Z
#1033 | fixed | claude/issue-1033-boxnote | 2026-11-09T06:25Z
#1090 | claimed | claude/issue-1090-docx-numbered-heading-after-list | 2026-11-10T13:25Z
#1092 | skipped | design question to the maintainer (whether/how to port docling#4276 reading-order separators; geometry source choice) — needs their decision, not a scheduled-run fix | 2026-11-10T13:25Z
#1091 | claimed | claude/issue-1091-pdf-docindex-caption-labels | 2026-11-10T14:20Z
#1090 | fixed | claude/issue-1090-docx-numbered-heading-after-list | 2026-11-10T15:05Z
#1091 | fixed | claude/issue-1091-pdf-docindex-caption-labels | 2026-11-10T16:20Z
#1093 | skipped | design question to the maintainer (image page size from DPI: full docling parity incl. downsampling vs. geometry-only) — needs their decision | 2026-11-10T16:25Z
#1101 | claimed | claude/issue-1101-pdf-contained-text-clusters | 2026-11-10T23:16Z
#1102 | claimed | claude/issue-1102-winansi-bullet | 2026-11-10T23:16Z
#1101 | fixed | claude/issue-1101-pdf-contained-text-clusters | 2026-11-11T01:03Z
#1102 | fixed | claude/issue-1102-winansi-bullet | 2026-11-11T01:03Z
#1103 | claimed | claude/issue-1103-doclang-unpaired-caption | 2026-11-11T01:20Z
#1103 | fixed | claude/issue-1103-doclang-unpaired-caption | 2026-11-11T01:58Z
#1113 | skipped | design question to the maintainer (port docling-parse 7.25 symbolic-font decoding now vs. after docling regenerates groundtruth; author offers to prepare the PR) — needs their decision | 2026-11-12T01:21Z
#1127 | claimed | claude/issue-1127-pdf-cross-page-prov | 2026-11-14T19:16Z
#1127 | fixed | claude/issue-1127-pdf-cross-page-prov | 2026-11-14T20:05Z
#1129 | claimed | claude/issue-1129-pdf-table-cells | 2026-11-14T21:16Z
#1129 | skipped | assigned meanwhile (fix pushed: claude/issue-1129-pdf-table-cells) | 2026-11-14T22:39Z
#1130 | claimed | claude/issue-1130-pdf-lzw-inherited-resources | 2026-11-15T01:16Z
#1130 | fixed | claude/issue-1130-pdf-lzw-inherited-resources | 2026-11-15T01:58Z
#1133 | claimed | claude/issue-1133-pdf-ocr-crop-dedupe | 2026-11-15T11:16Z
#1133 | fixed | claude/issue-1133-pdf-ocr-crop-dedupe | 2026-11-15T12:08Z
#1137 | claimed | claude/issue-1137-djvu-rs-0.45 | 2026-11-16T23:16Z
#1137 | fixed | claude/issue-1137-djvu-rs-0.45 | 2026-11-16T23:59Z
#1210 | claimed | claude/issue-1210-ocr-unavailable-status | 2026-11-20T13:20Z
#1210 | fixed | claude/issue-1210-ocr-unavailable-status | 2026-11-20T14:51Z
#1219 | claimed | claude/issue-1219-pdf-picture-ocr | 2026-11-21T11:17Z
#1219 | fixed | claude/issue-1219-pdf-picture-ocr | 2026-11-21T12:32Z
#1226 | claimed | claude/issue-1226-typst-output | 2026-11-22T13:16Z
#1226 | fixed | claude/issue-1226-typst-output | 2026-11-22T14:26Z
#1231 | claimed | claude/issue-1231-rich-cell-nested-tables | 2026-11-24T01:17Z
#1231 | fixed | claude/issue-1231-rich-cell-nested-tables | 2026-11-24T02:09Z
#1235 | claimed | claude/issue-1235-tounicode-hex-whitespace | 2026-11-26T05:18Z
#1236 | claimed | claude/issue-1236-ooxml-main-part | 2026-11-26T05:18Z
#1235 | fixed | claude/issue-1235-tounicode-hex-whitespace | 2026-11-26T06:17Z
#1236 | fixed | claude/issue-1236-ooxml-main-part | 2026-11-26T07:07Z
#1246 | claimed | claude/issue-1246-python-parsed-pages | 2026-11-27T07:16Z
#1246 | fixed | claude/issue-1246-python-parsed-pages | 2026-11-27T08:44Z
#1249 | skipped | dependency proposal by the crate's own author (heifer: 7 weeks old, single owner, 0.8.0 published today, unaudited HEVC decoder sub-crates heifer-hevc-dec/-isobmff) — supply-chain + security decision for the maintainer, not a scheduled-run change | 2026-11-27T11:20Z
#1250 | claimed | claude/issue-1250-picture-ocr-strips | 2026-11-27T13:18Z
#1250 | fixed | claude/issue-1250-picture-ocr-strips | 2026-11-27T14:16Z
#1255 | claimed | claude/issue-1255-typst-boxed-unbraced | 2026-11-29T21:16Z
#1255 | fixed | claude/issue-1255-typst-boxed-unbraced | 2026-11-29T21:55Z
#1258 | claimed | claude/issue-1258-serve-image-placeholder | 2026-12-02T08:44Z
#1259 | claimed | claude/issue-1259-serve-chunk-routes | 2026-12-02T09:05Z
#1260 | claimed | claude/issue-1260-serve-cancel-on-disconnect | 2026-12-02T09:16Z
#1258 | fixed | claude/issue-1258-serve-image-placeholder | 2026-12-02T09:33Z
#1260 | fixed | claude/issue-1260-serve-cancel-on-disconnect | 2026-12-02T09:47Z
#1259 | fixed | claude/issue-1259-serve-chunk-routes | 2026-12-02T10:20Z
#1267 | claimed | claude/issue-1267-serve-reject-presigned | 2026-12-03T09:16Z
#1267 | fixed | claude/issue-1267-serve-reject-presigned | 2026-12-03T09:30Z
#1269 | claimed | claude/issue-1269-chunk-markdown-tables | 2026-12-03T11:17Z
#1269 | fixed | claude/issue-1269-chunk-markdown-tables | 2026-12-03T12:18Z
#1271 | claimed | claude/issue-1271-calamine-0.39 | 2026-12-03T13:16Z
#1271 | fixed | claude/issue-1271-calamine-0.39 | 2026-12-03T14:32Z
#1273 | claimed | claude/issues-1273-1274-tex-math | 2026-12-03T17:17Z
#1274 | claimed | claude/issues-1273-1274-tex-math | 2026-12-03T17:17Z
#1277 | claimed | claude/issue-1277-no-text-layer-error | 2026-12-03T17:56Z
#1273 | fixed | claude/issues-1273-1274-tex-math | 2026-12-03T18:38Z
#1274 | fixed | claude/issues-1273-1274-tex-math | 2026-12-03T18:38Z
#1277 | fixed | claude/issue-1277-no-text-layer-error | 2026-12-03T19:14Z
#1275 | claimed | claude/issue-1275-md-pandoc-citations | 2026-12-03T19:16Z
#1276 | claimed | claude/issue-1276-in-memory-assets | 2026-12-03T19:16Z
#1276 | fixed | claude/issue-1276-in-memory-assets | 2026-12-03T19:58Z
#1275 | fixed | claude/issue-1275-md-pandoc-citations | 2026-12-03T20:17Z
#1279 | claimed | claude/issue-1279-faux-bold-restamp | 2026-12-03T20:18Z
#1279 | fixed | claude/issue-1279-faux-bold-restamp | 2026-12-03T21:07Z
#1280 | claimed | claude/issue-1280-json-docling-prov-refs | 2026-12-04T01:16Z
#1280 | fixed | claude/issue-1280-json-docling-prov-refs | 2026-12-04T02:00Z
#1286 | claimed | claude/issue-1286-doclang-0.10 | 2026-12-04T19:17Z
#1286 | fixed | claude/issue-1286-doclang-0.10 (K1 only; K2–K4 build on it) | 2026-12-04T19:59Z
#1287 | claimed | claude/issue-1287-doclang-webvtt-sync | 2026-12-04T21:16Z
#1287 | fixed | claude/issue-1287-doclang-webvtt-sync (K8+K9; K7 writer left for a follow-up) | 2026-12-04T22:10Z
#1288 | claimed | claude/issue-1288-code-fence-language | 2026-12-04T22:10Z
#1288 | fixed | claude/issue-1288-code-fence-language (K6 only; K5 lists + groundtruth refresh left — moves PDF baselines) | 2026-12-04T22:44Z
#1289 | claimed | claude/issue-1289-html-chunker-sync | 2026-12-04T23:16Z
#1289 | fixed | claude/issue-1289-html-chunker-sync (K10+K11+K12; optional DOCLING_ARTIFACTS_PATH tokenizer lookup left) | 2026-12-05T00:04Z
#1290 | claimed | claude/issue-1290-pdf-groundtruth-727 | 2026-12-05T00:04Z
#1290 | fixed | claude/issue-1290-pdf-groundtruth-727 | 2026-12-05T00:11Z
#1291 | claimed | claude/issue-1291-pdf-repainted-glyph | 2026-12-05T00:15Z
#1291 | fixed | claude/issue-1291-pdf-repainted-glyph (P2 only; P3 7.28 overprint dedup left — after #1290 lands) | 2026-12-05T00:57Z
#1292 | claimed | claude/issue-1292-pdf-small-fixes | 2026-12-05T01:16Z
#1292 | fixed | claude/issue-1292-pdf-small-fixes (P4+P5+P6 hyphen/merge-chain/NFC/tesseract-dpi; P6 wordless-tables and P8 GBK-EUC-H left — need ML snapshots / a real-world file) | 2026-12-05T02:33Z
#1293 | skipped | deferred tracking ticket: docling-parse#501/#493 unreleased upstream | 2026-12-05T02:33Z
#1294 | claimed | claude/issue-1294-granite-docling-v2 | 2026-12-05T02:33Z
#1294 | fixed | claude/issue-1294-granite-docling-v2 | 2026-12-05T03:10Z
#1295 | claimed | claude/issue-1295-docx-headings | 2026-12-05T03:10Z
#1296 | claimed | claude/issue-1296-charts-numfmt-iwork | 2026-12-05T03:16Z
#1296 | fixed | claude/issue-1296-charts-numfmt-iwork | 2026-12-05T03:48Z
#1297 | claimed | claude/issue-1297-input-hardening | 2026-12-05T03:49Z
#1295 | fixed | claude/issue-1295-docx-headings | 2026-12-05T03:53Z
#1297 | fixed | claude/issue-1297-input-hardening | 2026-12-05T04:23Z
#1298 | claimed | claude/issue-1298-odt-hidden-text | 2026-12-05T04:23Z
#1298 | fixed | claude/issue-1298-odt-hidden-text (styles.xml header/footer pass left) | 2026-12-05T04:41Z
#1299 | claimed | claude/issue-1299-email-flowed-msg | 2026-12-05T05:16Z
#1299 | fixed | claude/issue-1299-email-flowed-msg | 2026-12-05T06:01Z
#1300 | claimed | claude/issue-1300-md-html-input | 2026-12-05T06:01Z
#1302 | claimed | claude/issue-1302-ixbrl-uspto | 2026-12-05T07:17Z
#1300 | fixed | claude/issue-1300-md-html-input (M1 + M2 details-in-cell; M2 data-math-tex / list-item figcaption / dl-in-dt left) | 2026-12-05T07:24Z
#1303 | claimed | claude/issue-1303-latex-tables-small-fixes | 2026-12-05T07:25Z
#1304 | claimed | claude/issue-1304-serve-sync | 2026-12-05T08:19Z
#1303 | fixed | claude/issue-1303-latex-tables-small-fixes (M5 + M7 except AsciiDoc wrapped table lines docling#5518) | 2026-12-05T08:25Z
#1302 | fixed | claude/issue-1302-ixbrl-uspto (M4+M6; /v1/capabilities n/a) | 2026-12-05T08:35Z
#1304 | fixed | claude/issue-1304-serve-sync (S1-S4; optional /v1/capabilities left) | 2026-12-05T09:07Z
#1301 | claimed | claude/issue-1301-mediawiki | 2026-12-05T09:16Z
#1286 | claimed | claude/issue-1286-k2-tracks (K2: TrackItem, schema 1.12) | 2026-12-05T10:28Z
#1301 | fixed | claude/issue-1301-mediawiki (formulas wait on the HTML data-math-tex item of #1300) | 2026-12-05T10:45Z
#1286 | fixed | claude/issue-1286-k2-tracks (K2; K3 claude/issue-1286-k3-doclang-track next, K4 after) | 2026-12-05T10:57Z
#1286 | fixed | claude/issue-1286-k3-doclang-track (K3, on top of K2; K4 claude/issue-1286-k4-slide-media next) | 2026-12-05T11:33Z
#1287 | partial | K8+K9 merged; left: K7 WebVTT/DocLang writer | 2026-12-05T11:30Z
#1288 | partial | K6 merged; left: K5 list items + docling 2.156 groundtruth refresh (moves PDF baselines) | 2026-12-05T11:30Z
#1291 | partial | P2 merged; left: P3 docling-parse 7.28 overprint dedup | 2026-12-05T11:30Z
#1292 | partial | P4-P6 merged; left: P6 wordless tables (ML snapshots), P8 GBK-EUC-H (blocked: needs a real-world file) | 2026-12-05T11:30Z
#1300 | partial | M1 + M2 details-in-cell merged; left: M2 data-math-tex, list-item figcaption, dl-in-dt | 2026-12-05T11:30Z
#1301 | partial | PR #1323 open; left (blocked: #1300 data-math-tex): formulas | 2026-12-05T11:30Z
#1303 | partial | M5+M7 merged; left: AsciiDoc wrapped table lines (docling#5518) | 2026-12-05T11:30Z
#1304 | partial | S1-S4 merged; left: optional /v1/capabilities | 2026-12-05T11:30Z
#1300 | claimed | claude/issue-1300-html-math-figcaption-dl (M2 rest: data-math-tex, list-item figcaption, dl-in-dt) | 2026-12-05T11:30Z
#1286 | claimed | claude/issue-1286-k4-slide-media (K4 part 1 pushed: PPTX/ODP media tracks; part 2 open: convert_media / keep_media / keep_source / docling#5566) | 2026-12-05T11:52Z
#1300 | fixed | claude/issue-1300-html-math-figcaption-dl (M2 rest: data-math-tex, list-item figcaption, dl-in-dt — all of M1+M2 now done) | 2026-12-05T12:13Z
#1301 | partial | PR #1323 open; left: formulas (unblocked: #1300 data-math-tex on claude/issue-1300-html-math-figcaption-dl) | 2026-12-05T12:13Z
#1286 | fixed | claude/issue-1286-k4-slide-media (K2 → K3 → K4 stacked; K4 = slide media tracks + convert_media/keep_media/keep_source + docling#5566; Closes #1286) | 2026-12-05T12:38Z
#1287 | claimed | claude/issue-1287-k7-doclang-writer (K7: page break per declared page, <rtl> on captions/footnotes/cells) | 2026-12-05T14:02Z
#1287 | fixed | claude/issue-1287-k7-doclang-writer (K7 — last open item; Closes #1287) | 2026-12-05T14:49Z
#1303 | claimed | claude/issue-1303-asciidoc-wrapped-table-lines (M7 rest: AsciiDoc wrapped table lines, docling#5518) | 2026-12-05T14:50Z
#1288 | claimed | claude/issue-1288-k5-list-items (K5: list item block children, orphan sub-lists, HTML invisible wrapper lists, JATS footnote groups, 2.156 groundtruth) | 2026-12-05T15:17Z
#1303 | fixed | claude/issue-1303-asciidoc-wrapped-table-lines (M7 rest: AsciiDoc wrapped table lines — last open item; Closes #1303) | 2026-12-05T15:21Z
#1330 | claimed | claude/issue-1330-geometric-tables (opt-in geometric_tables) | 2026-12-05T16:08Z
#1330 | fixed | claude/issue-1330-geometric-tables (geometric_tables on every surface; Closes #1330) | 2026-12-05T16:08Z
#1288 | fixed | claude/issue-1288-k5-list-items (K5: #830/#883 list layout, HTML invisible wrapper lists, JATS footnote groups, 2.156 groundtruth; left: table inside <li> at the content column, docx_checkboxes ☒/☐ cell text cause, escaped_characters/md_deepseek/pdf newspaper-00 mirror) | 2026-12-05T17:01Z
#1291 | claimed | claude/issue-1291-overprint-dedup (P3: docling-parse 7.28 overprint passes) | 2026-12-05T18:03Z
#1291 | fixed | claude/issue-1291-overprint-dedup (P3 — last open item; 7.28 overprint passes + #499 repaint pass, docling#5558 groundtruth mirrored; Closes #1291) | 2026-12-05T18:03Z
#1293 | skipped | deferred tracking ticket: docling-parse#501/#493 unreleased (PyPI latest 7.28.0); re-take when a release ships | 2026-12-05T19:16Z
#1293 | skipped | still deferred: docling-parse 7.28.0 is the latest release, #501/#493 unreleased | 2026-12-05T20:04Z
#1305 | claimed | claude/issue-1305-stale-divergence-docs | 2026-12-05T20:04Z
#1305 | fixed | claude/issue-1305-stale-divergence-docs (5 doc items; Closes #1305) | 2026-12-05T20:04Z
#1342 | claimed | claude/issue-1342-serializer-stack | 2026-12-07T17:16Z
#1342 | fixed | claude/issue-1342-serializer-stack (depth-sized stack; Closes #1342) | 2026-12-07T18:04Z
#1344 | claimed | claude/issue-1344-md-display-math-after-paragraph | 2026-12-08T09:16Z
#1345 | claimed | claude/issue-1345-typst-boxed-delimiters | 2026-12-08T09:58Z
#1344 | fixed | claude/issue-1344-md-display-math-after-paragraph (paragraph cut around own-line display math; Closes #1344) | 2026-12-08T10:17Z
#1345 | fixed | claude/issue-1345-typst-boxed-delimiters (#box around nested equation + lr() for balanced plain pairs; Closes #1345) | 2026-12-08T10:47Z
#1346 | claimed | claude/issue-1346-md-inline-images | 2026-12-08T11:16Z
#1347 | claimed | claude/issues-1347-1348-doc-runs-hidden | 2026-12-08T11:37Z
#1348 | claimed | claude/issues-1347-1348-doc-runs-hidden | 2026-12-08T11:37Z
#1346 | fixed | claude/issue-1346-md-inline-images (inline → picture after paragraph, table cell → rich cell; Closes #1346) | 2026-12-08T12:11Z
#1347 | fixed | claude/issues-1347-1348-doc-runs-hidden (inline groups with formatting/hyperlink in JSON; Closes #1347) | 2026-12-08T12:36Z
#1348 | fixed | claude/issues-1347-1348-doc-runs-hidden (sprmCFVanish run/char-style/para-style; Closes #1348) | 2026-12-08T12:36Z
#1353 | claimed | claude/issue-1353-vlm-doclang-prov | 2026-12-09T05:16Z
#1353 | fixed | claude/issue-1353-vlm-doclang-prov (per-page DocLang item trees concatenated, boxes scaled to the page; Closes #1353) | 2026-12-09T05:29Z
#1293 | skipped | waiting for docling to adopt docling-parse 7.29.0 (released 2026-12-08; docling uv.lock + groundtruth still 7.28). 7.29 vs 7.28 on our corpus: 3 lines from #501 (redp p5 heading split by occlusion), 112 from RTL #503/#494 | 2026-12-09T06:48Z
#1355 | claimed | claude/issue-1355-chunker-tokenizer-cache | 2026-12-10T08:55Z
#1355 | fixed | claude/issue-1355-chunker-tokenizer-cache (process-wide tokenizer.json cache keyed by path/len/mtime; Closes #1355) | 2026-12-10T09:33Z
#1359 | claimed | claude/issue-1359-rag-config-events (RAG phase 1 of #1358) | 2026-12-11T16:30Z
#1359 | fixed | claude/issue-1359-rag-config-events (settings+secrets, collections/watcher, WS events, webhooks; Closes #1359) | 2026-12-11T16:30Z
#1360 | claimed | claude/issue-1360-rag-stores (RAG phase 2 of #1358, stacked on #1359's branch) | 2026-12-11T21:58Z
#1360 | fixed | claude/issue-1360-rag-stores (DocStore/VectorIndex split; sqlite-vec/pgvector/Atlas/Pinecone; MongoDB docs; OpenAI-compatible embeddings; DB keyword search; parallel sync; 100k scale numbers; Closes #1360) | 2026-12-11T21:58Z
#1361 | claimed | claude/issue-1361-rag-gdrive (RAG phase 3 of #1358) | 2026-12-11T23:19Z
#1361 | fixed | claude/issue-1361-rag-gdrive (Drive connections: OAuth+PKCE / service account; folder picker; changes.list watcher; exports; throttling; revoked-grant state; Closes #1361) | 2026-12-11T23:19Z
#1362 | fixed | claude/issue-1362-1363-rag-ui-docker (web app: Vite/Preact single file embedded; store.* settings move the index; settings test; chat + rerank; doc filters; Closes #1362) | 2026-12-12T11:39Z
#1363 | fixed | claude/issue-1362-1363-rag-ui-docker (rag/rag-cuda Docker targets, docker-publish jobs, compose local/sqlite/cloud, .env.example, docs; Closes #1363) | 2026-12-12T11:39Z
#1370 | claimed | claude/issue-1370-table-as-picture | 2026-12-12T19:16Z
#1371 | claimed | claude/issue-1371-keep-table-regions | 2026-12-12T20:10Z
#1370 | fixed | claude/issue-1370-table-as-picture (int8 layout buries spreadsheet figures in pictures → per-page fp32 retry when numeric cells sit in table-like pictures; attachment not downloadable, verified on synthetic repro; Closes #1370) | 2026-12-12T20:32Z
#1371 | fixed | claude/issue-1371-keep-table-regions (opt-in keep_table_regions: tables-off regions as empty TableItems beside unchanged text; all surfaces; Closes #1371) | 2026-12-12T21:34Z
#1380 | claimed | claude/issue-1380-odf-chart-title (note: reporter says they have a fix + PR coming) | 2026-12-17T10:27Z
#1380 | duplicate | fixed by the reporter in upstream PR #1381; local work dropped, nothing pushed | 2026-12-17T10:31Z
#1386 | claimed | claude/issue-1386-odf-math | 2026-12-17T15:16Z
#1388 | claimed | claude/issue-1388-pdf-links | 2026-12-17T15:45Z
#1386 | fixed | claude/issue-1386-odf-math (MathML→LaTeX mathml.rs; ODT/ODP formula objects as $…$ / formula items; Closes #1386) | 2026-12-17T16:18Z
#1388 | fixed | claude/issue-1388-pdf-links (_match_hyperlink on paragraphs/list items/captions, not footnotes only; elsevier-00 234→126; headings/page furniture not linked yet; Closes #1388) | 2026-12-17T17:15Z
#1397 | claimed | claude/issue-1397-pdf-heading-links | 2026-12-18T12:50Z
#1397 | fixed | claude/issue-1397-pdf-heading-links (heading _match_hyperlink: LabeledText with level, ## [text](uri), JSON section_header+hyperlink; GovAI gap = int8 layout keeps multi-line footnotes whole, --strict keeps 124/126 URLs; Closes #1397) | 2026-12-18T14:18Z
#1400 | claimed | claude/issue-1400-chunker-refmapper | 2026-12-19T01:16Z
#1400 | fixed | claude/issue-1400-chunker-refmapper (own refs without an item tree + split piece to its own item before far containment; corpus empty-doc_items chunks 577→167; Closes #1400) | 2026-12-19T02:23Z
#1410 | claimed | claude/issue-1410-force-ocr-pages | 2026-12-21T11:16Z
#1411 | claimed | claude/issue-1411-smartart-text | 2026-12-21T11:43Z
#1415 | claimed | claude/issue-1415-cuda-fp16-encoder | 2026-12-21T17:16Z
#1415 | skipped | assigned meanwhile (to artiz); fix pushed on claude/issue-1415-cuda-fp16-encoder (fp32 preference falls back to encoder_fp16.onnx; Closes #1415) | 2026-12-21T17:56Z
#1430 | claimed | claude/issue-1430-warm-pipeline | 2026-12-25T17:50Z
#1431 | claimed | claude/issue-1431-tableformer-load-errors | 2026-12-25T18:11Z
#1433 | claimed | claude/issue-1433-convert-panic | 2026-12-25T18:22Z
#1430 | fixed | claude/issue-1430-warm-pipeline (stream leases the converter's pipeline; per-converter lazy pipeline cache + reuse_pipeline(false); C ABI docling_pipeline_new/convert_on_pipeline/free; Kotlin wrapper not yet; Closes #1430) | 2026-12-25T18:31Z
#1431 | fixed | claude/issue-1431-tableformer-load-errors (load errors warned once; NoticeKind::ModelUnavailable → model/table_structure ErrorItem + partial_success on every path; ModelEntry.load_error in /v1/config; Closes #1431) | 2026-12-25T18:47Z
#1432 | claimed | claude/issue-1432-retry-parse-errors | 2026-12-25T19:16Z
#1433 | fixed | claude/issue-1433-convert-panic (catch_unwind at convert → ConversionError::Panic + document_completed(failure); py poisoned-lock recovery + worker panic message; Ctrl-C cancel NOT done — continue when the converter gets a cancel token; commit says Refs #1433) | 2026-12-25T19:36Z
#1434 | claimed | claude/issue-1434-options-apply-guard | 2026-12-25T19:49Z
#1432 | fixed | claude/issue-1432-retry-parse-errors (retry as content only for parse-class errors; ConvertedAsContent notice on the result, CLI/MCP print it; converter warnings via docling_core::warning! sink; Closes #1432) | 2026-12-25T20:04Z
#1437 | skipped | maintainer decision: the issue asks to batch #[non_exhaustive] into a deliberate major + a versioning-policy statement (docs) | 2026-12-25T20:55Z
#1440 | skipped | tracking issue without a reproducer ("worth a fixture each when someone reports a file") | 2026-12-25T20:55Z
#1439 | claimed | claude/issue-1439-docker-non-root | 2026-12-25T20:55Z
#1439 | fixed | claude/issue-1439-docker-non-root (USER docling uid 10001 in every final target + root/examples Dockerfiles; graph cache /var/cache/docling-rs/graphs 1777; rag /data chowned; docs --user; mcp pin + digest pinning not done; Closes #1439) | 2026-12-25T20:57Z
#1434 | fixed | claude/issue-1434-options-apply-guard (every_option_reaches_the_converter guard w/ NOT_APPLIED list; DocumentConverter::pdf_pipeline shared by convert + PDF stream, StreamSettings -4 fields; Closes #1434) | 2026-12-25T21:15Z
#1441 | claimed | claude/issue-1441-string-slice-ratchet | 2026-12-25T21:16Z
#1441 | fixed | claude/issue-1441-string-slice-ratchet (clippy::string_slice per-file ratchet in lint job, baseline 535/69; weekly 60-round fuzz.yml; CFB string + ;PARAM= / MIME part-header mutants; mhtml start=/Content-ID + ics parameter seeds; Closes #1441) | 2026-12-25T21:42Z
#1540 | claimed | claude/issues-1540-1605-rtf-picture-data | 2026-12-29T14:57Z
#1605 | claimed | claude/issues-1540-1605-rtf-picture-data | 2026-12-29T14:57Z
#1541 | claimed | claude/issues-1541-1547-1549-xlsx-sheets | 2026-12-29T15:16Z
#1547 | claimed | claude/issues-1541-1547-1549-xlsx-sheets | 2026-12-29T15:16Z
#1549 | claimed | claude/issues-1541-1547-1549-xlsx-sheets | 2026-12-29T15:16Z
#1542 | claimed | claude/issues-1542-1545-doc-eq-textboxes | 2026-12-29T15:18Z
#1545 | claimed | claude/issues-1542-1545-doc-eq-textboxes | 2026-12-29T15:18Z
#1540 | fixed | claude/issues-1540-1605-rtf-picture-data (hex digits read at the \pict group's depth only — \picprop/\blipuid no longer prefix bytes; Closes #1540) | 2026-12-29T15:37Z
#1605 | fixed | claude/issues-1540-1605-rtf-picture-data (\binN bytes taken as picture data and stepped over by every brace scanner; attachments not downloadable, synthetic repros; Closes #1605) | 2026-12-29T15:37Z
#1542 | fixed | claude/issues-1542-1545-doc-eq-textboxes (EQ field text read from the instruction: ruby as 'base (reading)', \f \b \r \l \a; Tika testWORD_phonetic.doc verified; Closes #1542) | 2026-12-29T16:05Z
#1545 | fixed | claude/issues-1542-1545-doc-eq-textboxes (Word 6/95 text boxes: PlcfdoaMom 0x192 ctxbx + PlcftxbxTxt 0x222 → Word 97 placement; POI TestInvertedClassID.doc 4/4 boxes; Closes #1545) | 2026-12-29T16:05Z
#1543 | claimed | claude/issue-1543-rtf-uc-fallback-newline | 2026-12-29T16:06Z
#1550 | claimed | claude/issues-1550-1597-pptx-runs-rels-entities | 2026-12-29T16:11Z
#1597 | claimed | claude/issues-1550-1597-pptx-runs-rels-entities | 2026-12-29T16:11Z
#1543 | fixed | claude/issue-1543-rtf-uc-fallback-newline (line break not counted in \uc fallback skip, text + math; PPT/RTF surrogate parts already fixed on master by #1561; Closes #1543) | 2026-12-29T16:17Z
#1541 | fixed | claude/issues-1541-1547-1549-xlsx-sheets (XLSX/XLSB drawing text boxes + SmartArt list, XLS TXO text; synthetic fixtures, attachments not downloadable; Closes #1541) | 2026-12-29T16:20Z
#1547 | fixed | claude/issues-1541-1547-1549-xlsx-sheets (sheet with empty/unknown rel id dropped with warning, XLSX + XLSB; Closes #1547) | 2026-12-29T16:20Z
#1549 | fixed | claude/issues-1541-1547-1549-xlsx-sheets (workbook sheets by namespace + unescaped names; cell styles without r / prefixed; Closes #1549) | 2026-12-29T16:20Z
#1551 | claimed | claude/issue-1551-image-type-from-content | 2026-12-29T16:58Z
#1552 | claimed | claude/issues-1552-1615-rtf-field-links | 2026-12-29T17:16Z
#1615 | claimed | claude/issues-1552-1615-rtf-field-links | 2026-12-29T17:16Z
#1550 | fixed | claude/issues-1550-1597-pptx-runs-rels-entities (docling#4443 port: run links + b/i/u as inline groups; plain paragraphs unchanged (divergence: no all-false formatting); 2 upstream pptx fixtures skip groundtruth JSON until mirror refresh; Closes #1550) | 2026-12-29T17:16Z
#1597 | fixed | claude/issues-1550-1597-pptx-runs-rels-entities (parse_rels unescapes attribute values; Closes #1597) | 2026-12-29T17:16Z
#1551 | fixed | claude/issue-1551-image-type-from-content (picture_image mimetype from decoded format, extension fallback; referenced export writes .jpg; Closes #1551) | 2026-12-29T18:11Z
#1554 | claimed | claude/issue-1554-rtf-xls-comments | 2026-12-29T18:24Z
#1552 | fixed | claude/issues-1552-1615-rtf-field-links (HYPERLINK instruction control symbols read as characters + field-string unescape; scheme-less path written with /; synthetic repros, attachments 403; Closes #1552) | 2026-12-29T18:48Z
#1615 | fixed | claude/issues-1552-1615-rtf-field-links (field result edge spaces read off its source, written outside the link once; also fixes SeeISO join in docx_rich_tables_01.rtf; Closes #1615) | 2026-12-29T18:48Z
#1578 | claimed | claude/issue-1578-typst-latex-merged-cells | 2026-12-29T19:06Z
#1579 | claimed | claude/issue-1579-csv-delimiter-consistency | 2026-12-29T19:16Z
#1580 | claimed | claude/issues-1580-1595-1625-docx-links | 2026-12-29T19:45Z
#1595 | claimed | claude/issues-1580-1595-1625-docx-links | 2026-12-29T19:45Z
#1625 | claimed | claude/issues-1580-1595-1625-docx-links | 2026-12-29T19:45Z
#1554 | fixed | claude/issue-1554-rtf-xls-comments (RTF {\*\annotation} + XLS NOTE/TXO comments → notes-layer comment_section + Commented back-refs; docx_comments.rtf mirrored; XLS covered by synthetic BIFF unit test only, attachment 403; Closes #1554) | 2026-12-29T19:46Z
#1579 | fixed | claude/issue-1579-csv-delimiter-consistency (header's top candidate on no data row + another header candidate on every row → switch, never to ':'; matches docling 2.159 byte-for-byte; Closes #1579) | 2026-12-29T19:57Z
#1625 | skipped | deliberate docling parity: is_rich_table_cell keeps a link-only cell plain (#833 comment, docx_rich_tables_01 groundtruth) — maintainer decision; reporter also asked Python docling | 2026-12-29T20:12Z
#1595 | fixed | claude/issues-1580-1595-1625-docx-links (HYPERLINK fldSimple + complex fields → one link part, \l as fragment, bookmark-only → #id; docling#5816 port; 0/667 corpus diffs; Closes #1595) | 2026-12-29T20:26Z
#1580 | fixed | claude/issues-1580-1595-1625-docx-links (already fixed on master by #1574; regression test pins list-item anchor + Pandoc span; Closes #1580) | 2026-12-29T20:26Z
#1583 | claimed | claude/issues-1583-1588-mathml-latex | 2026-12-29T20:27Z
#1588 | claimed | claude/issues-1583-1588-mathml-latex | 2026-12-29T20:27Z
#1578 | fixed | claude/issue-1578-typst-latex-merged-cells (Typst places Table::derive_cells when only the structure overlay has spans; LaTeX NOT changed — docling-core parity, maintainer decision; commit says Refs #1578) | 2026-12-29T20:35Z
#1583 | fixed | claude/issues-1583-1588-mathml-latex (HTML/EPUB <math> → inline LaTeX formula via TeX annotation or mathml::formula_latex, both walks; Closes #1583) | 2026-12-29T20:57Z
#1588 | fixed | claude/issues-1583-1588-mathml-latex (JATS MathML-only formula → LaTeX inline/display/table cell; tex-math alternative still wins; Closes #1588) | 2026-12-29T20:57Z
#1584 | claimed | claude/issues-1584-1599-1603-ods-sheets | 2026-12-29T21:16Z
#1599 | claimed | claude/issues-1584-1599-1603-ods-sheets | 2026-12-29T21:16Z
#1603 | claimed | claude/issues-1584-1599-1603-ods-sheets | 2026-12-29T21:16Z
#1585 | claimed | claude/issues-1585-1589-pdf-font-decoding | 2026-12-29T21:37Z
#1589 | claimed | claude/issues-1585-1589-pdf-font-decoding | 2026-12-29T21:37Z
#1584 | fixed | claude/issues-1584-1599-1603-ods-sheets (row index per sheet, each region reads its own rows; 10k separated rows 10.9 s → 0.22 s, same output; Closes #1584) | 2026-12-29T22:51Z
#1599 | fixed | claude/issues-1584-1599-1603-ods-sheets (hidden sheet read from table style's table-properties display=false, ta_extref copy too; Closes #1599) | 2026-12-29T22:51Z
#1603 | fixed | claude/issues-1584-1599-1603-ods-sheets (repeat-budget cuts + MAX_TABLE_CELLS column cuts → page_incomplete notices; synthetic repros, attachments 403; Closes #1603) | 2026-12-29T22:51Z
#1586 | claimed | claude/issue-1586-jats-nested-table | 2026-12-29T22:56Z
#1587 | claimed | claude/issue-1587-xls-tolerant-cfb | 2026-12-29T23:17Z
#1591 | claimed | claude/issues-1591-1592-1593-xlsx-notices-links | 2026-12-29T23:32Z
#1592 | claimed | claude/issues-1591-1592-1593-xlsx-notices-links | 2026-12-29T23:32Z
#1593 | claimed | claude/issues-1591-1592-1593-xlsx-notices-links | 2026-12-29T23:32Z
#1585 | fixed | claude/issues-1585-1589-pdf-font-decoding (Type 3 widths scaled by /FontMatrix, height from own /FontBBox (flipped box handled); usual 0.001 matrix unchanged; corpus text-layer: only dotnet-csharp emoji Type3 cells move, now matching pdftotext; Closes #1585) | 2026-12-29T23:44Z
#1589 | fixed | claude/issues-1585-1589-pdf-font-decoding (a /Differences name shared by several codes no longer overrides an identity ToUnicode; synthetic repros, attachments 403; Closes #1589) | 2026-12-29T23:44Z
#1587 | fixed | claude/issue-1587-xls-tolerant-cfb (cfb-crate Cfb/Io error → Workbook stream read by backend/cfb.rs, re-wrapped alone, calamine retried; synthetic misordered-directory repro, attachment 403; 0/671 md+json diffs; Closes #1587) | 2026-12-29T23:54Z
#1590 | claimed | claude/issue-1590-html-table-in-open-p | 2026-12-30T00:11Z
#1586 | fixed | claude/issue-1586-jats-nested-table (own rows only, inner table flattened into its cell's plain text; documented divergence from docling (skips the table); 0/562 corpus diffs; Closes #1586) | 2026-12-30T00:18Z
#1591 | fixed | claude/issues-1591-1592-1593-xlsx-notices-links (PARTIAL: oversized sheet → page_skipped notice, also from_sparse error; part 2 (read sparse sheet without dense grid) open — commit says Refs #1591) | 2026-12-30T00:32Z
#1593 | fixed | claude/issues-1591-1592-1593-xlsx-notices-links (formulas with <f> and no value counted per sheet → page_incomplete notice; t=str empty <v> not counted; 0/671 diffs; Closes #1593) | 2026-12-30T00:32Z
#1590 | fixed | claude/issue-1590-html-table-in-open-p (quirks-mode <p> holding a <table> walked as blocks in html_tree + flat walk; own fixture table_after_open_p.html; 1/672 diffs = the new fixture only; Closes #1590) | 2026-12-30T01:00Z
#1598 | claimed | claude/issues-1598-1602-odf-comments | 2026-12-30T01:16Z
#1602 | claimed | claude/issues-1598-1602-odf-comments | 2026-12-30T01:16Z
#1600 | claimed | claude/issue-1600-odt-footnote-runs | 2026-12-30T02:11Z
#1598 | fixed | claude/issues-1598-1602-odf-comments (officeooo:annotation on a slide → notes comment_section comment-slide{p}-{n} after the slide, skipped by walk + title check; documented divergence (docling#4648); synthetic repro, attachment 403; 1/673 md + 2/673 json diffs = the new fixtures only; Closes #1598) | 2026-12-30T02:23Z
#1602 | fixed | claude/issues-1598-1602-odf-comments (thread on an inline group placed beside it under its parent, runs carry the ref (DOCX shape); md/text no longer lose it, HTML no longer glues it; documented divergence; Closes #1602) | 2026-12-30T02:23Z
#1601 | claimed | claude/issue-1601-odf-metafile-pictures | 2026-12-30T02:30Z
#1607 | claimed | claude/issue-1607-epub-doctype | 2026-12-30T03:17Z
#1608 | claimed | claude/issues-1608-1612-rtf-furniture-lists | 2026-12-30T03:24Z
#1612 | claimed | claude/issues-1608-1612-rtf-furniture-lists | 2026-12-30T03:24Z
#1600 | fixed | claude/issue-1600-odt-footnote-runs (note paragraphs read with runs_of, one line each; linked note → inline group of footnote runs (DOCX shape); footnotes.odt endnote now keeps its paragraph break; synthetic repro, attachment 403; 0/672 md + 2/672 json diffs (footnotes.odt + new fixture); Closes #1600) | 2026-12-30T03:38Z
#1607 | fixed | claude/issue-1607-epub-doctype (container.xml + package document parsed with allow_dtd unless <!ENTITY, ODF's rule; parse error no longer reported as 'no rootfile'; synthetic repros, attachment 403; 0/671 md+json diffs; Closes #1607) | 2026-12-30T04:00Z
#1601 | fixed | claude/issue-1601-odf-metafile-pictures (undeclared .wmf/.emf alone in its frame → rendered picture (placeholder kept if no render); preview beside object/bitmap stays out; image_parts decodes only usable parts; documented divergence; synthetic repro, attachment 403; 1/672 md+json diffs = new fixture; Closes #1601) | 2026-12-30T04:26Z
#1608 | fixed | claude/issues-1608-1612-rtf-furniture-lists (header/footer groups → furniture section groups 'page header'/'page footer' after body, deduped, page-number fields dropped; md default unchanged; 4/671 json diffs = RTF fixtures gaining their furniture; synthetic repro, attachment 403; Closes #1608) | 2026-12-30T04:43Z
#1612 | fixed | claude/issues-1608-1612-rtf-furniture-lists (letter/roman marker closed by . or ) kept as text prefix of a bullet, docling's '- a) Apples'; 0/671 md diffs; Closes #1612) | 2026-12-30T04:43Z
#1609 | claimed | claude/issue-1609-docx-table-in-textbox | 2026-12-30T04:43Z
#1610 | claimed | claude/issue-1610-md-cell-pictures | 2026-12-30T05:16Z
#1609 | fixed | claude/issue-1609-docx-table-in-textbox (box holding a w:tbl walked in document order, table via handle_tables; box without a table unchanged; documented divergence ahead of docling#6357; synthetic DML+VML repro, attachment 403; 0/671 md+json diffs; Closes #1609) | 2026-12-30T05:23Z
#1610 | fixed | claude/issue-1610-md-cell-pictures (Markdown writer pairs a rich cell's <!-- image --> markers with its cell_blocks pictures under embedded/referenced; placeholder unchanged; 0/671 md+json diffs; embedded md: 14/675 diffs, all picture-in-cell fixtures; synthetic/corpus repro, attachment 403; Closes #1610) | 2026-12-30T06:33Z
#1611 | claimed | claude/issue-1611-docx-numbered-cells | 2026-12-30T06:33Z
#1611 | fixed | claude/issue-1611-docx-numbered-cells (plain cell with one visibly numbered paragraph gets list_marker ahead of its text, counter shared with body lists; documented divergence from docling; own fixture docx_numbered_cells.docx (python-docx), attachment 403; 1/676 md+json diffs = new fixture; Closes #1611) | 2026-12-30T07:14Z
#1616 | claimed | claude/issues-1616-1627-slide-furniture | 2026-12-30T07:16Z
#1627 | claimed | claude/issues-1616-1627-slide-furniture | 2026-12-30T07:16Z
#1618 | claimed | claude/issue-1618-docx-code-check-order | 2026-12-30T08:02Z
#1617 | claimed | claude/issue-1617-metafile-font-bytes | 2026-12-30T08:02Z
#1616 | fixed | claude/issues-1616-1627-slide-furniture (ODP master-page shapes + footer-decl/date-time-decl named by the slide → furniture under the slide, drawing-page display flags honoured; documented divergence; LibreOffice-written fixture, attachment 403; 0/673 md + 2/673 json diffs = new fixtures; Closes #1616) | 2026-12-30T08:22Z
#1627 | fixed | claude/issues-1616-1627-slide-furniture (PPTX non-placeholder text boxes of layout/master → slide furniture, showMasterSp honoured, parts read once with placeholder map + text prefilter (+0.9% instr); python-pptx fixture; Closes #1627) | 2026-12-30T08:22Z
#1618 | fixed | claude/issue-1618-docx-code-check-order (list/cell/monospace refusals before the code-signal regexes, same answer; 0/671 md+json diffs; docx_rich_tables_01 -50% instr; no new test (pure reorder, corpus is the net); Closes #1618) | 2026-12-30T08:49Z
#1592 | claimed | claude/issue-1592-xlsx-cell-links | 2026-12-30T09:16Z
#1617 | fixed | claude/issue-1617-metafile-font-bytes (usvg font_resolver swaps a selected face's File source for its bytes in the same slot, db kept per process; 20x20-text EMF docx 128→103 ms, font opens 2448→109, output identical; 0/671 md+json diffs; Closes #1617) | 2026-12-30T09:18Z
#1592 | fixed | claude/issue-1592-xlsx-cell-links (<hyperlink> via sheet rels → RichTableCell over linked text item (docling#5850 shape), range/location/internal rules; literal HYPERLINK() formula too (documented extension); own fixture, attachment 403; 1/679 md+json diffs = new fixture; instr flat; Closes #1592) | 2026-12-30T10:22Z
#1619 | claimed | claude/issues-1619-1620-item-tree-cost | 2026-12-30T10:23Z
#1620 | claimed | claude/issues-1619-1620-item-tree-cost | 2026-12-30T10:23Z
#1622 | claimed | claude/issue-1622-pandoc-streaming | 2026-12-30T11:16Z
#1625 | claimed | claude/issues-1625-1626-1628-docx-table-cells | 2026-12-30T11:21Z
#1626 | claimed | claude/issues-1625-1626-1628-docx-table-cells | 2026-12-30T11:21Z
#1628 | claimed | claude/issues-1625-1626-1628-docx-table-cells | 2026-12-30T11:21Z
#1619 | fixed | claude/issues-1619-1620-item-tree-cost (PARTIAL step 1: TreeKind Table/Picture image+chart/Track image boxed + TreeItem source/revision/code_meta boxed; TreeItem 1056→568 B, 300k-run DOCX peak 495→355 MB; step 2 (group remaining rare fields) open — commit says Refs #1619) | 2026-12-30T11:27Z
#1620 | fixed | claude/issues-1619-1620-item-tree-cost (TableTally running count in md/docx/html tree walkers; 48k tables 6.0→0.75 s; 0/678 md+json diffs; Closes #1620) | 2026-12-30T11:27Z
#1622 | fixed | claude/issue-1622-pandoc-streaming (PARTIAL: AST written as walked + plain-table rows streamed, byte-identical 0/678; 40k-row sheet 1324->297 MB, 1.9MB md 597->329 MB; docling JSON Value (copy 1) remains — commit says Refs #1622) | 2026-12-30T12:06Z
#1625 | fixed | claude/issues-1625-1626-1628-docx-table-cells (cell whose text is all inside w:hyperlink → rich cell, link kept; link beside plain text stays plain for docx_rich_tables_01 HTML-reference parity; documented divergence; Closes #1625) | 2026-12-30T12:18Z
#1626 | fixed | claude/issues-1625-1626-1628-docx-table-cells (Caption-styled paragraph right above a table → table caption (plain text relabelled, run group wrapped in empty caption item); documented divergence; Closes #1626) | 2026-12-30T12:18Z
#1628 | fixed | claude/issues-1625-1626-1628-docx-table-cells (cell with comment range/reference → rich cell, comment linked + written by Pandoc; own python-docx fixture, attachment 403; 2/679 md+json+pandoc diffs = new fixture + pandoc_table_cell_hyperlink; Closes #1628) | 2026-12-30T12:18Z
#1624 | claimed | claude/issue-1624-pdf-page-plan | 2026-12-30T13:16Z
#1633 | claimed | claude/issue-1633-msg-codepage | 2026-12-30T13:27Z
#1624 | fixed | claude/issue-1624-pdf-page-plan (PARTIAL step: refine_regions gains dedup_pictures + scan merge_overlapping_regulars (repro 4→1 region); page_plan module under ocr-prep: text_less/bitmap_regions, detector_rect, uncovered/words_and_ocr_cells, worker calls them; native output unchanged; option 2 plan type, picture/table selection, fp32 retry, quality open — commit says Refs #1624; continue when merged) | 2026-12-30T13:40Z
#1633 | fixed | claude/issue-1633-msg-codepage (no 3FFD → locale 3FF1 ANSI page, then 3FDE, then 1252; 8-bit body invalid in 3FDE → message page; documented divergence; POI files verified (4 fixed, cyrillic unchanged); 0/679 md+json diffs; Closes #1633) | 2026-12-30T14:00Z
#1629 | claimed | claude/issue-1629-internal-link-anchors | 2026-12-30T14:01Z
#1629 | fixed | claude/issue-1629-internal-link-anchors (PARTIAL: HTML/EPUB reader keeps id/<a name> targeted by internal links as TreeItem::anchors; HTML writer writes linked anchors (heading id / span id), Pandoc gets them too; JSON unchanged; 0/679 md+json, 3/679 html diffs (link-target fixtures); wiki_duck +4% instr; LaTeX/Typst/Markdown + file-qualified EPUB open — commit says Refs #1629) | 2026-12-30T14:30Z
#1632 | claimed | claude/issue-1632-md-inline-html-format | 2026-12-30T15:16Z
#1634 | claimed | claude/issue-1634-ppt-powerpoint4 | 2026-12-30T16:31Z
#1632 | fixed | claude/issue-1632-md-inline-html-format (closed inline format tags paired among a block's runs → script/bold/italic/underline/strike, code/kbd/samp around text → code span; unclosed unchanged; cell with one is rich; documented divergence until docling#5204; own fixture, attachment 403; 2/680 md+json+html diffs = html_blocks.md (<b>x</b> cell) + new fixture; instr flat; Closes #1632) | 2026-12-30T16:46Z
#1640 | claimed | claude/issue-1640-xlsx-gap-sheet-names | 2026-12-30T17:03Z
#1629 | claimed | claude/issue-1629-anchors-latex-typst-md (step 2 after #1679 merged: LaTeX/Typst/Markdown + file-qualified EPUB) | 2026-12-30T17:16Z
#1634 | fixed | claude/issue-1634-ppt-powerpoint4 (new ppt4.rs reads PP40 stream: object dir → slides → page texts (title/body/other, place, cp1252, para runs bullet+level); emitted via by_position + assemble_slide; sniff knows PP40; POI pp40only.ppt: 87 slides, 586 distinct words = Python's; formatting/notes not read; synthetic unit test, attachment 403; 0/680 md+json diffs; instr flat; Closes #1634) | 2026-12-30T17:50Z
#1640 | fixed | claude/issue-1640-xlsx-gap-sheet-names (gap_tolerance: docling's stepped flood fill + split gap, XLSX/XLSM/XLSB/XLS; xlsx_07 15/2/1, POI 45544 37/10 = Python; sheet_headings: Markdown-only doc flag, '## name' per body sheet group, streamer too, headings = upstream groundtruth on 14 workbooks; all surfaces + docs; ODS gap not done; 0/680 md+json diffs; instr flat; Closes #1640) | 2026-12-30T18:45Z
#1629 | fixed | claude/issue-1629-anchors-latex-typst-md (PARTIAL step 2: tree lowering emits Node::Anchor for linked destinations (not in lists/cells); LaTeX \hyperref/\label/\phantomsection, Typst #link(<x>)/heading label/#metadata, resolved at export end via placeholders so a Typst link never targets a missing label; 0/681 md+json+html, 4/681 latex+typst diffs (internal-link fixtures, all Typst compile); list-item/cell destinations, Markdown, file-qualified EPUB open — commit says Refs #1629) | 2026-12-30T19:06Z
#1629 | claimed | claude/issue-1629-anchors-md-epub (step 3 after #1687 merged: Markdown anchors, list-item/cell destinations, file-qualified EPUB) | 2026-12-31T09:16Z
#1629 | fixed | claude/issue-1629-anchors-md-epub (PARTIAL step 3: EPUB id reused by a later chapter renamed <stem>_<id> with its #id / file#id links, so each link leads to its own chapter; unique-id books keep docling hrefs; 0/682 md+json+html diffs, instr flat; whole-document links (chapter2.xhtml), Markdown anchors, list-item/cell destinations open — commit says Refs #1629; continue when merged) | 2026-12-31T10:39Z
#1693 | claimed | claude/issue-1693-input-formats (step 1: FB2/OPML/BibTeX) | 2027-01-01T23:16Z
#1694 | claimed | claude/issue-1694-mcp-convert-batch | 2027-01-02T00:04Z
#1693 | fixed | claude/issue-1693-input-formats (PARTIAL step 1: FB2 (fb2.rs: title/authors/annotation/cover, sections→headings, inline formatting+links, poems, epigraphs, tables, base64 binaries→pictures, notes body→footnotes, XML-declared encoding) + OPML (opml.rs: nested lists, htmlUrl/url/xmlUrl links, 'Title (feed)'); own fixtures; 2/685 md+json diffs = the new fixtures; instr flat; BibTeX, JPEG 2000, .opus open — commit says Refs #1693; continue when merged) | 2027-01-02T00:51Z
#1694 | fixed | claude/issue-1694-mcp-convert-batch (convert_batch MCP tool behind new --allow-write DIR (unlisted without it); paths/dirs/globs under --root, ≤1000 files; outputs confined to DIR (lexical + per-level creation, symlink-safe, O_EXCL, overwrite opt-in, never over inputs); JSON summary; partial failure continues; docling-cli tests 85/85; MCP-only, conversion outputs untouched; Closes #1694) | 2027-01-02T01:04Z
#1695 | needs-info | Homebrew tap needs maintainer decisions first: tap repo (e.g. docling-project/homebrew-tap) + a push token secret for release.yml; release ships only aarch64-apple-darwin (cli-binaries.yml), no Intel mac binary — formula would be arm64-only | 2027-01-02T01:05Z
#1697 | claimed | claude/issues-1697-1698-pptx-inline-groups | 2027-01-02T01:20Z
#1698 | claimed | claude/issues-1697-1698-pptx-inline-groups | 2027-01-02T01:20Z
#1697 | fixed | claude/issues-1697-1698-pptx-inline-groups (inline group enters its first located run's page in tree lowering + docling-JSON reader; python-pptx fixture + unit test; 3/684 md+json diffs = new fixture + 2 pptx fixtures losing doubled spaces; instr flat; Closes #1697) | 2027-01-02T02:45Z
#1698 | fixed | claude/issues-1697-1698-pptx-inline-groups (PPTX tree sets inline_whitespace, runs already edge-trimmed; no legacy join space; same diffs; Closes #1698) | 2027-01-02T02:45Z
#1693 | claimed | claude/issue-1693-bibtex (step 2 after #1701 merged: BibTeX) | 2027-01-02T08:26Z
#1693 | fixed | claude/issue-1693-bibtex (PARTIAL step 2: BibTeX — bibtex.rs tree-only backend, list item per entry in plain-style order + other fields nested, @string/#/months, LaTeX accents decoded; all surfaces + docs; own fixture + 4 corpus arXiv .bib all entries parsed; 5/691 md+json diffs = the .bib files; instr flat; JPEG 2000, .opus open — commit says Refs #1693; continue when merged) | 2027-01-02T09:23Z
#1693 | claimed | claude/issue-1693-jp2-opus (step 3 after #1704 merged: JPEG 2000, .opus) | 2027-01-02T11:16Z
#1705 | claimed | claude/issue-1705-wasm-text-layer-mode | 2027-01-02T11:16Z
#1705 | fixed | claude/issue-1705-wasm-text-layer-mode (demo-only: 'Text layer only' select off/flat/structured → convert_with_options text_layer_only, model controls disabled + note, no OCR fallback, ?text_layer_only in URL; verified in headless Chromium with the real wasm; no crate source touched; Closes #1705) | 2027-01-02T11:29Z
#1693 | fixed | claude/issue-1693-jp2-opus (step 3, completes the issue: JPEG 2000 .jp2/.j2k/.jpx as image input via existing hayro-jpeg2000 (render::jpx::decode_rgb, caps before decode, panic caught), content sniff + mime; .opus/audio/opus routed to audio (ffmpeg fallback, no new dep); e2e jp2 vs webp twin with models; 0/691 md+json diffs, instr flat; Closes #1693) | 2027-01-02T12:59Z
#1710 | claimed | claude/issue-1710-nix-flake | 2027-01-02T17:17Z
#1710 | fixed | claude/issue-1710-nix-flake (flake.nix: CLI package built with ort-load-dynamic + nixpkgs onnxruntime via wrapper ORT_DYLIB_PATH, aws-lc/oniguruma buildInputs, overlay, app, devShell, checks.smoke; built+smoke-checked on x86_64-linux with nixpkgs-unstable 2026-12-31; PDF layout/tables/OCR verified with downloaded models on ORT 1.32; no flake.lock (github nixpkgs unreachable here); nixpkgs PR itself left to maintainer; docs only otherwise, no crate source touched) | 2027-01-02T17:33Z
