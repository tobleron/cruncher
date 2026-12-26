//! Binding Pdfium — once per process (task 00249, step 3).
//!
//! The native library is **not** built by `pdfium-render`; the crate's own README
//! (`~/.cargo/registry/src/*/pdfium-render-0.9.7/README.md:205`) says it will not build
//! Pdfium for you, and `brew` carries no `pdfium` formula (measured 2026-12-14). So the
//! library is resolved at runtime: [`PDFIUM_LIBRARY`] names a file or a directory, and
//! with nothing named the platform's own library name is looked for.
//!
//! Two constraints the measurement forced, both recorded in the task file's step 2:
//!
//! - **One bind per process.** A second `bind_to_*` call answers
//!   `PdfiumLibraryBindingsAlreadyInitialized`, so the bindings live in a `OnceLock`
//!   rather than being taken per document — which is why the probe ran one process per
//!   book.
//! - **`Pdfium` is `Send + Sync`** (`pdfium-render/src/pdfium.rs:750,753`), so a static
//!   holding one is sound, and the CLI may hand the engine to several threads.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pdfium_render::prelude::{Pdfium, PdfiumError};

use crate::error::ExtractError;

/// The environment variable naming the Pdfium library: a file, or a directory whose
/// platform library name is joined onto it.
pub const PDFIUM_LIBRARY: &str = "DATA_CRUNCHER_PDFIUM";

/// The bindings, and the message of a failed bind — a failure is remembered, so a
/// missing library is reported the same way every time rather than retried.
static BINDINGS: OnceLock<Result<Pdfium, String>> = OnceLock::new();

/// Whether the engine can run on this machine: the library binds, or it does not.
///
/// The failure is remembered by [`BINDINGS`], so asking is cheap after the first call and a
/// caller that asks per document does not re-attempt a bind that already failed.
pub fn available() -> Result<(), String> {
    bound().map(|_| ())
}

/// The process's Pdfium bindings, bound on first use.
pub fn pdfium() -> Result<&'static Pdfium, ExtractError> {
    bound().map_err(|message| ExtractError::Engine { message })
}

/// The one way into the bindings.
///
/// **Every** caller goes through here, because [`Pdfium::bind_to_library`] answers
/// `PdfiumLibraryBindingsAlreadyInitialized` once the library has been taken — and `Pdfium::new`
/// is what takes it. Measured 2026-12-14: `available()` calling `bind()` directly made every
/// document fail, since the client asks whether the library is available before it asks for it.
fn bound() -> Result<&'static Pdfium, String> {
    BINDINGS.get_or_init(bind).as_ref().map_err(|message| message.clone())
}

fn bind() -> Result<Pdfium, String> {
    match resolve(std::env::var(PDFIUM_LIBRARY).ok().as_deref()) {
        Ok(None) => Ok(Pdfium::new(Pdfium::bind_to_system_library().map_err(|cause| unbound(None, &cause))?)),
        Ok(Some(path)) => Ok(Pdfium::new(Pdfium::bind_to_library(&path).map_err(|cause| unbound(Some(&path), &cause))?)),
        Err(message) => Err(message),
    }
}

/// The library [`PDFIUM_LIBRARY`] names, as a path.
///
/// `None` means "not named" — the platform library name is used instead. An empty or
/// blank value is not named either; anything else is a path, and a **directory** is looked
/// in for the library, so pointing the variable at an unpacked `pdfium-mac-arm64.tgz` works
/// without spelling out the file inside it.
pub fn resolve(configured: Option<&str>) -> Result<Option<PathBuf>, String> {
    let value = configured.map(str::trim).filter(|value| !value.is_empty());
    let Some(value) = value else { return Ok(None) };
    let path = PathBuf::from(value);
    if path.is_dir() {
        return Ok(Some(library_in(&path)));
    }
    Ok(Some(path))
}

/// Where the platform library lives inside an unpacked release archive.
///
/// `bblanchon/pdfium-binaries` unpacks to `lib/libpdfium.dylib`, and an unpacking that put
/// it at the top level is equally plausible, so both homes are candidates and the one that
/// holds the file wins. When neither does, the first candidate is returned anyway, so a
/// failed bind names a path rather than a directory (measured 2026-12-14: naming the archive
/// root with the plain join failed `dlopen` on `<dir>/libpdfium.dylib`).
fn library_in(directory: &Path) -> PathBuf {
    let named = Pdfium::pdfium_platform_library_name_at_path(directory);
    let file = named.file_name().map(Path::new);
    let candidates: Vec<PathBuf> = match file {
        Some(file) => vec![directory.join(file), directory.join("lib").join(file)],
        None => vec![named],
    };
    let first = candidates.first().cloned();
    candidates.into_iter().find(|candidate| candidate.is_file()).or(first).unwrap_or_else(|| directory.to_path_buf())
}

fn unbound(path: Option<&PathBuf>, cause: &PdfiumError) -> String {
    let looked_for = match path {
        Some(path) => path.display().to_string(),
        None => "the platform's own library name".to_string(),
    };
    // The closing sentence is what `00282` changed. It used to say the Python service stays
    // reachable while the library is missing, which described an automatic fall into the
    // reference; nothing falls into it now, so the message says the run stops and names the
    // variable that would have prevented it (task `00282`, step 2).
    format!(
        "{PDFIUM_LIBRARY} could not bind Pdfium at {looked_for}: {cause}. \
         Pdfium is a native library this crate does not build — unpack one and name it in \
         {PDFIUM_LIBRARY} (a file, or the directory holding it), then run again. Nothing else \
         reads a PDF: the run stops here rather than answering through the Python reference, \
         which is reached only by DATA_CRUNCHER_EXTRACTION_ENGINE=python."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_named_means_the_platform_library() {
        assert!(matches!(resolve(None), Ok(None)));
        assert!(matches!(resolve(Some("   ")), Ok(None)));
    }

    #[test]
    fn a_file_is_taken_as_it_is() {
        let resolved = resolve(Some("/tmp/pdfium/libpdfium.dylib")).expect("a path resolves");
        assert_eq!(resolved, Some(PathBuf::from("/tmp/pdfium/libpdfium.dylib")));
    }

    #[test]
    fn an_unpacked_archive_is_found_in_its_own_layout() {
        // The measured unpacking: `bblanchon/pdfium-binaries` chromium/8206 gives
        // `lib/libpdfium.dylib`, so naming the archive root has to land inside `lib/`.
        let directory = scratch();
        std::fs::create_dir_all(directory.join("lib")).expect("the archive layout is made");
        std::fs::write(directory.join("lib/libpdfium.dylib"), []).expect("the library is placed");

        let resolved = resolve(Some(directory.to_str().expect("a path"))).expect("a path resolves");
        let found = resolved.expect("a directory names a library");
        assert_eq!(found.parent(), Some(directory.join("lib").as_path()), "{found:?}");

        std::fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn a_directory_without_the_library_still_names_a_path() {
        // Neither home holds a file: the answer is a path, not a directory, so a failed bind
        // says where it looked instead of pointing at an empty directory.
        let resolved = resolve(Some(env!("CARGO_MANIFEST_DIR"))).expect("a path resolves");
        let named = resolved.expect("a directory names a library");
        assert_eq!(named.parent(), Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))));
        assert!(!named.is_dir(), "{} is the directory itself", named.display());
    }

    /// A scratch directory for the layouts above, cleared first so a re-run is not a collision.
    fn scratch() -> PathBuf {
        let path = std::env::temp_dir().join("cruncher-00249-native-test");
        std::fs::remove_dir_all(&path).ok();
        path
    }

    #[test]
    fn asking_and_using_agree_whichever_order_they_come_in() {
        // The client asks whether the library is available before it asks for it, so the two
        // must answer the same way — a second bind is `PdfiumLibraryBindingsAlreadyInitialized`,
        // and that is what made every document fail (task 00249, step 3; measured 2026-12-14).
        let asked = available();
        let used = pdfium().map_err(|error| match error {
            ExtractError::Engine { message } => message,
            other => other.to_string(),
        });
        assert_eq!(asked.is_ok(), used.is_ok(), "the question and the answer must agree");
        if asked.is_err() {
            assert_eq!(asked, used.map(|_| ()), "the same failure is named twice");
        }
    }

    #[test]
    fn a_failed_bind_names_where_it_looked_and_what_to_do() {
        let message = unbound(Some(&PathBuf::from("/tmp/no-pdfium")), &PdfiumError::UnrecognizedPath);
        assert!(message.contains("/tmp/no-pdfium"));
        assert!(message.contains(PDFIUM_LIBRARY));
        assert!(message.contains("does not build"));
    }
}