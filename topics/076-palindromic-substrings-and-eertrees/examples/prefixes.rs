//! Inspect both positional and distinct answers.
use palindromic_substrings_and_eertrees::{enumerate, expand, manacher, tree_counts, tree_summary};
fn main() {
    let s = b"ababaabbacb";
    let (summary, counts) = enumerate(s);
    assert_eq!(summary, expand(s));
    assert_eq!(summary, manacher(s));
    assert_eq!(summary, tree_summary(s));
    assert_eq!(counts, tree_counts(s));
    println!("{:?} {} {counts:?}", summary.longest, summary.occurrences);
}
