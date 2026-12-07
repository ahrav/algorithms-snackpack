# Test strategy

The immutable contract operates on occurrences. A reverse linear scan gives
the last qualifying position independently of block routing, bitvectors and
binary search. The external replay also compares every timed fixture query to
raw Python indexing or `bisect_right`. It checks both timed digests per process.

| Invariant | Regression discrimination |
| --- | --- |
| An occurrence has its own one and low bits | Exhaustive nondecreasing inputs of length 0 to 6 over 0 to 6 identify collapsed repeats, incorrect high shifts and false matches |
| Earlier partitions with equal maxima are eligible | A duplicate run spanning three full partitions rejects a non-strict directory boundary |
| A bitmap bucket closes at its own zero | Empty buckets, below-minimum probes and an all-zero high bucket exercise zero selection and the terminal delimiter |
| Packed lows cross word boundaries intact | A long wide sample checks every decoded occurrence around packed word boundaries and samples predecessor across directory groups |
| A full-width gap fits and input is ordered | The unsigned extreme exercises the tenth byte. Descending input must return an error. Access past the end yields no occurrence |

The suite also covers the final short partition and multiword high bitmaps
with runs of all ones. These are exhaustive only within the named small bound.
