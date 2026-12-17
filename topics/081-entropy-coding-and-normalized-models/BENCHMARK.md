benchmark_required: true

The experiment compares complete-frame size and warm encode/decode time for
raw bytes, fixed two-bit packing, canonical Huffman, a 32-bit arithmetic range
coder with bit renormalization, and bytewise rANS. The alphabet is four symbols.
These educational codecs use a common positive frequency total of 256.

Freeze this protocol, Rust source, fixtures, oracle and runner before selection.
The matrix is 16/256/4096 symbols x uniform/skew/shift/single x current/stale
model x encode/decode, giving 48 timing cells per host. Skew uses a deterministic
approximately 94% A distribution. Shift changes from A to D at the midpoint.
The stale model is fixed at [253,1,1,1]; current rebuilds a model from the entire
block. This tests block-level model reuse. A true adaptive/context model and
separate half-block frames remain explicit revisit work.

Each process prepares one input and checks a round trip outside the timer.
Encode includes input validation, histogram and normalization for current
coded models, coding setup, frame allocation, metadata, and payload production.
Decode includes header/model parsing, code or lookup construction, output
allocation and all decoded writes. Both include result destruction inside
the timer. Input generation, process startup, initial frame construction,
correctness checks, stdout serialization and the Python oracle are outside.
Each process times 512/64/8 repetitions for the three lengths respectively.
Those repetitions are subsamples, never independent statistical observations.

The treatment, analysis and replication unit is a fresh process in one balanced
round. The fixed schedule uses seed 81 to permute six labels (including raw-aa).
Six rotations followed by their reversals give twelve complete rounds. Every
label occupies every position twice and each pair occurs in both orders six
times. There are two discarded warmup rounds. Each host executes 3456 measured
and 576 warmup processes. Pin to the first allowed CPU. Reset process state
between observations; shared host load remains an uncontrolled nuisance.

There is no pilot or adaptive stopping. Report ns per whole block as the median
and min/max of twelve independent process means. Intervals are descriptive
ranges, with no population confidence claim. Name the observed lowest-median
candidate, then separately select it only if every same-round ratio versus
every competitor exceeds 1.05. Keep a compressed-only comparison alongside
the raw-inclusive comparison. Ties and unstable separations stay unresolved.
These fixed comparisons make no familywise statistical significance claim.

Raw and raw-aa invoke identical source paths and the same binary through all
scheduling and parsing steps. A/A passes the descriptive stability screen only
when its median ratio lies in [1/1.05,1.05] and every round ratio lies in
[0.8,1.25]. A failing cell receives no speed selection. Mechanical identity,
paired order and completeness are checked separately from this screen.

Retain every attempt. A nonzero exit, malformed result, oracle disagreement,
timeout or incomplete round fails that cell closed; timing success does not
replace reliability evidence. Stop on the first execution failure, retain the
partial run, and repair before starting a separately named run. No samples are
silently excluded beyond the two declared warmup rounds.

Size is a deterministic frame-length measurement. Raw costs 5+n bytes. Packed
costs 5+ceil(2n/8). Coded methods cost 17+ceil(payload_bits/8); rANS state bytes
are already part of its payload. Size ties remain ties. A production Huffman
length header could be smaller; this experiment retains a common model header.

Record compiler, kernel, CPU model/features, available CPUs, affinity, build
flags and binary/source/runner hashes. Native builds use -O -C target-cpu=native
with edition 2024. Inspect generated assembly for arithmetic and bit loops.
Operation bounds come from code and are derived: histogram visits n symbols;
Huffman traverses at most three bits per symbol; range coding uses two interval
products and at most a bounded number of renormalizations per symbol; rANS uses
one quotient/remainder pair per symbol, bounded byte output/refill and a 256-byte
decode table. Allocation counts and hardware counters are unmeasured. Generated
code supports instruction observations, never a host-specific causal speed claim.
