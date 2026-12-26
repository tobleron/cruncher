//! The similarity measure `difflib` gives, ported (task 00244, Phase 5).
//!
//! `protected_terms` asks whether an unknown word is a near-miss typo of a dictionary word,
//! using `difflib.get_close_matches(word, words, n=1, cutoff=0.82)`, and `get_close_matches`
//! asks whether `SequenceMatcher.ratio()` clears the cutoff. `ratio()` is `2M / T` over the
//! matching blocks of the two sequences.
//!
//! This is the Ratcliff-Obershelp recursion — the longest common run, then the same on each
//! side of it. `difflib` additionally applies the `j2left`/`j3left` heuristic inside
//! `find_longest_match`, which can only find *fewer* matching blocks than the plain
//! recursion, so a ratio computed here is an upper bound. The parity test measures how often
//! the two agree over the corpus's real tokens rather than assuming it.

/// The longest common run of `x[i..]` and `y[j..]`, as `(i, j, length)` in difflib's order:
/// the earliest `i`, then the earliest `j` within it.
///
/// Generic over the element because [`matching_blocks`] runs it over tokens and `ratio` over
/// characters — one alignment, two callers.
fn longest_match<T: PartialEq>(x: &[T], x_start: usize, x_end: usize, y: &[T], y_start: usize, y_end: usize) -> (usize, usize, usize) {
    let mut best = (x_start, y_start, 0usize);
    // difflib's `previous`/`j2len` bookkeeping; a plain O(n·m) walk gives the same answer for
    // the lengths involved here (dictionary words), so the heuristics are left out.
    let mut lengths = vec![0usize; (x_end - x_start) * (y_end - y_start).max(1)];
    for i in x_start..x_end {
        for j in y_start..y_end {
            if x[i] == y[j] {
                let previous = if i > x_start && j > y_start {
                    lengths[(i - x_start - 1) * (y_end - y_start) + (j - y_start - 1)]
                } else {
                    0
                };
                lengths[(i - x_start) * (y_end - y_start) + (j - y_start)] = previous + 1;
                if previous + 1 > best.2 {
                    best = (i - previous, j - previous, previous + 1);
                }
            } else {
                lengths[(i - x_start) * (y_end - y_start) + (j - y_start)] = 0;
            }
        }
    }
    best
}

fn matching_chars(x: &[char], y: &[char]) -> usize {
    let (i, j, size) = longest_match(x, 0, x.len(), y, 0, y.len());
    if size == 0 {
        return 0;
    }
    matching_chars(&x[..i], &y[..j]) + size + matching_chars(&x[i + size..], &y[j + size..])
}

/// `SequenceMatcher.get_matching_blocks()`: the `(i, j, size)` triples, ordered by their position
/// in `a`, and no zero-length block.
///
/// **The same plain recursion `ratio` is computed from**, so a report and a ratio come off one
/// alignment and cannot disagree about what two texts share. difflib's `j2left`/`j3left` heuristics
/// can only find *fewer* blocks, which is why the module header calls `ratio` an upper bound; the
/// same holds here.
///
/// **`autojunk` is off**, which is the right setting for a report and not a detail: difflib treats a
/// token seen in more than 1 % of a sequence of 200 or more elements as junk, and in prose the
/// commonest tokens are exactly the ones an editor changes. `00255`'s scorer runs with
/// `autojunk=False` for the same reason.
pub fn matching_blocks<T: PartialEq>(a: &[T], b: &[T]) -> Vec<(usize, usize, usize)> {
    let mut blocks = Vec::new();
    collect(a, b, 0, a.len(), 0, b.len(), &mut blocks);
    blocks.sort_by_key(|(start, _, _)| *start);
    blocks
}

/// The recursion behind [`matching_blocks`]: the longest run in the range, then the same on each
/// side of it.
fn collect<T: PartialEq>(
    a: &[T],
    b: &[T],
    a_start: usize,
    a_end: usize,
    b_start: usize,
    b_end: usize,
    out: &mut Vec<(usize, usize, usize)>,
) {
    let (i, j, size) = longest_match(a, a_start, a_end, b, b_start, b_end);
    if size == 0 {
        return;
    }
    collect(a, b, a_start, i, b_start, j, out);
    // `longest_match` returns positions in the whole slice, not in the range it was handed, so the
    // block is pushed as it stands — the way `matching_chars` slices with `i` and `j`.
    out.push((i, j, size));
    collect(a, b, i + size, a_end, j + size, b_end, out);
}

/// `SequenceMatcher(a, b).ratio()`: `2M / T`, and `1.0` for two empty sequences.
pub fn ratio(a: &str, b: &str) -> f64 {
    let left: Vec<char> = a.chars().collect();
    let right: Vec<char> = b.chars().collect();
    let total = left.len() + right.len();
    if total == 0 {
        return 1.0;
    }
    2.0 * matching_chars(&left, &right) as f64 / total as f64
}

/// Whether any candidate clears the cutoff, `get_close_matches(word, candidates, n, cutoff)`
/// reduced to the question the term rule asks.
///
/// `real_quick_ratio()` runs first, exactly as `get_close_matches` does: it is `2·min(len) /
/// (len1 + len2)`, an upper bound on `ratio`, so a candidate below the cutoff there cannot clear
/// it later. Against a 300 000-word system list that prefilter is the difference between a pass
/// that finishes and one that does not.
pub fn has_match_near(word: &str, candidates: &[String], cutoff: f64) -> bool {
    let word_length = word.chars().count();
    candidates.iter().any(|candidate| {
        let candidate_length = candidate.chars().count();
        let total = candidate_length + word_length;
        if total == 0 || (2.0 * candidate_length.min(word_length) as f64 / total as f64) < cutoff {
            return false;
        }
        ratio(candidate, word) >= cutoff
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_and_disjoint_sequences_measure_the_way_difflib_does() {
        assert!((ratio("charter", "charter") - 1.0).abs() < 1e-12);
        assert!((ratio("", "") - 1.0).abs() < 1e-12);
        // 2M/T: "river" and "wiver" share 4 of 10 characters.
        assert!((ratio("river", "wiver") - 0.8).abs() < 1e-12);
        assert_eq!(ratio("abc", "xyz"), 0.0);
    }

    #[test]
    fn a_near_miss_is_distinguished_from_a_different_word() {
        let dictionary = vec!["charter".to_string(), "river".to_string()];
        assert!(has_match_near("charder", &dictionary, 0.82));
        assert!(has_match_near("river", &dictionary, 0.82));
        assert!(!has_match_near("xypzq", &dictionary, 0.82));
    }

    #[test]
    fn the_blocks_are_the_runs_the_ratio_counts() {
        let left: Vec<char> = "the river charter".chars().collect();
        let right: Vec<char> = "the river chartur".chars().collect();
        let blocks = matching_blocks(&left, &right);

        // The two shared runs, in order, and the total is what `ratio`'s numerator counts.
        assert_eq!(blocks.iter().map(|(_, _, size)| size).sum::<usize>(), matching_chars(&left, &right));
        assert!(blocks.iter().all(|(_, _, size)| *size > 0), "no zero-length block");
        assert!(blocks.windows(2).all(|pair| pair[0].0 < pair[1].0), "ordered by their position in `a`");
    }

    #[test]
    fn disjoint_and_empty_sequences_have_no_blocks() {
        assert!(matching_blocks::<char>(&[], &[]).is_empty());
        let left: Vec<char> = "abc".chars().collect();
        let right: Vec<char> = "xyz".chars().collect();
        assert!(matching_blocks(&left, &right).is_empty());
    }
}