# Suffix arrays, induced sorting, and longest common prefixes

A static byte corpus can serve many substring queries by storing every
nonempty suffix start in lexicographic order. Suffixes that start with a
given pattern form one half-open interval. For `banana`, `ana` occupies
ranks `[1, 3)`, and the locations in suffix order are `[3, 1]`.

## Contract

Input and patterns are arbitrary byte slices. Offsets are zero-based byte
positions. Every overlapping occurrence is retained. The empty pattern
matches all stored starts, excluding the end of the text. Empty text has
no stored starts. The output interval indexes the suffix array, which
orders offsets by their suffixes. The LCP array stores the number of equal
leading bytes with the preceding suffix. Its first entry is zero.

## Construction

- **Direct comparison.** Sort offsets by their suffix byte slices. A suffix
  comparison can read linear bytes, giving a quadratic-logarithmic upper
  bound on byte comparison work. Start here for short texts.
- **Prefix doubling.** Rank a prefix twice as long using the pair of ranks
  for its two halves. Reserve rank zero for the missing half. Stable
  counting passes turn each round into linear work with a dense key range.
  The number of rounds is at most logarithmic.
- **SA-IS.** Map bytes to 1 through 256 and append the unique zero sentinel.
  Classify positions right to left. Seed the leftmost S-type positions at
  bucket tails, induce L predecessors forward from bucket heads, and induce
  S predecessors in reverse from bucket tails. Name the sampled substrings
  through the next sampled position, including its type. Recursively resolve
  ties before the final induction. The sample has at most half the parent
  length and recursive name alphabets are dense. Work is linear for bytes.
- **Kasai LCP.** Use inverse ranks to visit the sorted predecessor while
  scanning text offsets. Carry one less byte of the previous prefix into
  the next step, resetting on rank zero. Successful byte comparisons total
  linear work. Direct adjacent comparison instead rereads equal bytes.
- **Query.** Compare against the pattern-length prefix of each probed suffix.
  Two binary searches give an exact interval. Counting uses its length.
  Visiting the locations costs linear work in the number of hits.
  The minimum of adjacent LCP entries between two ranks gives their shared
  prefix length. Faster LCP-aware pattern search needs a separate query path.

Compare scanning and building for short-lived text. Sweep alphabet spread,
repetition, index reuse and memory before choosing a builder. Count queries
and ordered location queries have different output costs.

```bash
cargo test -p suffix-arrays-and-lcp --all-targets
cargo run --release -p suffix-arrays-and-lcp --example banana
python3 topics/074-suffix-arrays-and-lcp/measurements/run.py
```

Sources: [Manber and Myers, suffix array construction and queries](https://users.cs.fiu.edu/~giri/teach/6936/S10/SuffixArrays_MyersManber.pdf),
[Nong, Zhang and Chan, induced sorting](https://www.cin.ufpe.br/~paguso/courses/if767/bib/Nong_2011.pdf),
[Kasai et al., adjacent longest common prefixes](https://users.ime.usp.br/~cris/aulas/19_1_6957/KasaiLAAP2001-LCP.pdf).
