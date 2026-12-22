//! Which legs *this install* has, decided once for both pre-run commands.
//!
//! `--estimate` (`00261`) and `--phases` (`00274`) each built the probe and each parsed
//! `DATA_CRUNCHER_VISION` — the same truthy-string test written twice, and untested, so the two commands
//! could agree about a book only by luck. The probe is a fact about the install rather than a preference
//! (`route::Availability`'s own note: *"Every field is a fact about the install rather than a preference"*),
//! so it is a module with a name and a test surface.
//!
//! **It reads the environment and the PATH, and nothing else.** No network call and no model load: the
//! vision flag is the caller's statement of what the endpoint is, because the development model answers
//! `500 image input is not supported` and the server names the mmproj as the fix — so probing the network
//! would make the probe depend on the network.

use extract::engine::route::Availability;
use ocr::policy::Policy;

/// The values the vision flag reads as a leg being present.
const PRESENT: &[&str] = &["1", "true", "yes", "on"];

/// Whether one environment value reads as present, in any of the spellings above.
fn present(value: &str) -> bool {
    PRESENT.contains(&value.trim().to_ascii_lowercase().as_str())
}

/// Whether the endpoint carries image input (`00255`: the hard pages are the ones it reads).
pub fn vision() -> bool {
    std::env::var("DATA_CRUNCHER_VISION").map(|value| present(&value)).unwrap_or(false)
}

/// Whether the document-understanding model is installed (`00279`, `00286`).
pub fn structure() -> bool {
    std::env::var("DATA_CRUNCHER_DOCLING_MODEL")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false)
}

/// What this machine can run — the recognition binary on the PATH, and the two named legs.
pub fn from_environment() -> Availability {
    Availability {
        ocr: Policy::from_environment(None).executable.is_some(),
        vision: vision(),
        structure: structure(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vision_flag_reads_every_spelling_a_reader_might_write() {
        for value in ["1", "true", "yes", "on", "TRUE", "Yes", "  on  "] {
            assert!(present(value), "{value:?} names a leg");
        }
    }

    #[test]
    fn anything_else_is_no_leg() {
        for value in ["0", "false", "no", "off", "", "maybe", "1,2"] {
            assert!(!present(value), "{value:?} does not name a leg");
        }
    }

    #[test]
    fn an_unset_variable_is_no_leg_rather_than_a_guess() {
        // `unwrap_or(false)` is the whole argument: a leg that is not named is not assumed, and the report
        // says which legs exist rather than the reader finding out mid-run (`00264`).
        assert!(!present(""), "an empty value names nothing");
    }
}