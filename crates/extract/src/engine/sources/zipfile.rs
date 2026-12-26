//! The zip leg shared by the two archive formats (task 00249): DOCX and EPUB.
//!
//! One concern — opening an archive, reading one entry's bytes out of it, and decoding
//! those bytes — so both readers name their own failures and share only the access. The
//! error mapping stays with the callers because the reference's messages differ: DOCX folds
//! every failure into one `malformed DOCX: …`, EPUB names which of its three files was
//! missing.
//!
//! `decode` is `errors="replace"`, the reference's own reading (`book.read(...).decode
//! ("utf-8", errors="replace")`), so a stray byte becomes U+FFFD instead of an error.

use std::fs::File;
use std::path::Path;

use zip::result::ZipError;
use zip::ZipArchive;

use crate::error::ExtractError;

/// Open an archive from disk. A file that is not a zip answers [`ZipError::Io`] or
/// [`ZipError::InvalidArchive`], which the caller names as malformed.
pub fn open(source: &Path) -> Result<ZipArchive<File>, ExtractError> {
    let failure = |cause| super::failed(format!("could not read {}: {cause}", source.display()));
    let file = std::fs::File::open(source).map_err(failure)?;
    ZipArchive::new(file).map_err(|cause| super::failed(format!("could not read {}: {cause}", source.display())))
}

/// One entry's bytes. [`ZipError::FileNotFound`] is the reference's `KeyError`, so a caller
/// can tell "the file is not in the archive" from "the archive could not be read".
pub fn read_bytes<R>(archive: &mut ZipArchive<R>, name: &str) -> Result<Vec<u8>, ZipError>
where
    R: std::io::Read + std::io::Seek,
{
    let mut entry = archive.by_name(name)?;
    let mut bytes = Vec::with_capacity(entry.size() as usize);
    std::io::Read::read_to_end(&mut entry, &mut bytes)?;
    Ok(bytes)
}

/// Bytes to text with the reference's replacement reading.
pub fn decode(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A zip archive built in memory, for the readers' own tests.
///
/// The four formats have **no fixtures in the repository** — the live archive carries four
/// EPUBs and nothing else non-PDF (measured 2026-12-14: 13 `original.*` files, 9 PDFs and 4
/// EPUBs, no DOCX, no TXT, no HTML) — so a DOCX and a hand-built EPUB have to be written
/// here to be tested at all, and the writer is the same one the product's reader uses.
#[cfg(test)]
pub fn fixture(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        writer.start_file(*name, zip::write::SimpleFileOptions::default()).expect("the entry opens");
        std::io::Write::write_all(&mut writer, bytes).expect("the entry writes");
    }
    writer.finish().expect("the archive closes").into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stray_byte_is_replaced_not_refused() {
        assert_eq!(decode(&[b'a', 0xFF, b'b']), "a\u{FFFD}b");
    }

    #[test]
    fn a_fixture_archive_reads_back_the_entry_it_was_written_with() {
        let bytes = fixture(&[("word/document.xml", b"<w:document/>")]);
        let mut archive = ZipArchive::new(std::io::Cursor::new(&bytes)).expect("the fixture is a zip");
        assert_eq!(decode(&read_bytes(&mut archive, "word/document.xml").expect("the entry")), "<w:document/>");
        assert!(matches!(read_bytes(&mut archive, "missing.xml"), Err(ZipError::FileNotFound)));
    }

    #[test]
    fn a_file_that_is_not_a_zip_is_a_named_failure_not_a_panic() {
        let path = std::env::temp_dir().join("cruncher-00249-not-a-zip.docx");
        std::fs::write(&path, b"not a zip").expect("the scratch file writes");
        let error = open(&path).expect_err("junk is not an archive");
        assert!(error.to_string().contains("zip"), "the failure names the archive: {error}");
    }
}