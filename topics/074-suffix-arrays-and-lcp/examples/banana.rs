//! Find every occurrence of a byte pattern in `banana`.

use suffix_arrays_and_lcp::{adjacent_kasai, induced, match_range};

fn main() {
    let text = b"banana";
    let offsets = induced(text);
    let ranks = match_range(text, &offsets, b"ana");
    println!("suffixes: {offsets:?}");
    println!("LCP: {:?}", adjacent_kasai(text, &offsets));
    println!("matches in suffix order: {:?}", &offsets[ranks]);
}
