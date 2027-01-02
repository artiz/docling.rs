//! #1693: a JPEG 2000 file (`.jp2`, `.j2k`, `.jpx`) is an image input, read
//! through layout and OCR like a PNG. The fixture is the upstream
//! `webp-test.webp` page re-encoded by OpenJPEG (Pillow, 38 dB, 32 KB), so
//! it carries the same text as the WebP.
//!
//! The routing needs no model; the conversion skips on a checkout without
//! `.models/`, so model-free CI stays green.

#![cfg(feature = "pdf")]

use std::path::{Path, PathBuf};

use docling::{DocumentConverter, InputFormat, SourceDocument};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

const FIXTURE: &str = "crates/docling/tests/fixtures/jpeg2000/webp-test.jp2";

#[test]
fn jpeg2000_routes_by_extension_and_content() {
    let bytes = std::fs::read(repo_root().join(FIXTURE)).expect("jp2 fixture");
    assert_eq!(InputFormat::detect(&bytes), Some(InputFormat::Image));
    let named = SourceDocument::from_named_bytes("scan.jp2", bytes.clone(), None).unwrap();
    assert_eq!(named.format, InputFormat::Image);
    // A file with no usable name routes by its signature box.
    let nameless = SourceDocument::from_named_bytes("upload", bytes, None).unwrap();
    assert_eq!(nameless.format, InputFormat::Image);
    assert!(InputFormat::supported_extensions().contains(&"jp2"));
}

#[test]
fn jpeg2000_page_ocrs_like_its_webp_twin() {
    let root = repo_root();
    for needed in [".models/layout_heron_int8.onnx", ".models/ocr_det.onnx"] {
        if !root.join(needed).exists() {
            eprintln!("skipping jpeg2000 e2e: {needed} not found");
            return;
        }
    }
    // Model resolution is CWD-relative; tests run from the crate dir.
    std::env::set_current_dir(&root).expect("chdir to repo root");
    let md = |path: &str| {
        DocumentConverter::new()
            .convert(SourceDocument::from_file(path).expect(path))
            .expect(path)
            .document
            .export_to_markdown()
    };
    let jp2 = md(FIXTURE);
    for needle in ["Docling bundles PDF document conversion", "Markdown"] {
        assert!(jp2.contains(needle), "{needle:?} missing:\n{jp2}");
    }
    // Same page, same text: the decode hands layout and OCR the picture.
    let webp = md("tests/data/webp/sources/webp-test.webp");
    let words = |s: &str| s.split_whitespace().count();
    let (a, b) = (words(&jp2), words(&webp));
    assert!(
        a.abs_diff(b) * 20 <= b,
        "jp2 {a} words vs webp {b}:\n{jp2}\n---\n{webp}"
    );
}
