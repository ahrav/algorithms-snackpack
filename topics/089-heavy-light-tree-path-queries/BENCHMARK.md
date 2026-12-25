benchmark_required: true

## Question and budget

Compare complete 2048-operation traces on a fixed rooted tree. W walks
parents. B uses oriented 32-slot blocks. T uses a bidirectional segment
tree. A is a duplicate W in the same image. The independent undirected
traversal checks every answer at two input values before timing. Require
the complete coefficient vectors to agree on both the original and the
reset trace. Stop on any mismatch.

Generate vertex i with multiplier 2(i+1)+1 and offset (i+1) squared.
Use 32-bit wrapping operations. Each trace starts the unsigned 32-bit
xor-shift generator at 89, shifting left 13, right 17 and left 5 in turn.
Draw two indices modulo n per operation. For updates draw an odd multiplier
and an offset from two more draws. Start numbering operations at zero.

| Trace | n | Parents above vertex zero | Replacements |
|---|---:|---|---|
| tiny | 7 | balanced binary tree | every 16th starting at 0 |
| short | 64 | line | same |
| medium | 512 | line | same |
| chain | 8192 | line | same |
| star | 8192 | all attach to root | same |
| balanced | 8192 | floor((i-1)/2) | same |
| comb | 8192 | line of 4096 with one leaf per vertex | same |
| local | 8192 | line, both endpoints in one aligned group of eight | same |
| mixed | 8192 | line | even indices |
| writes | 8192 | line | all except the last in each 64 |

The line stresses the walk. Stars and local queries stress the cost of
looking up short ranges. The balanced tree can cross many light edges.
Record query, replacement and path vertex counts and retained vector bytes.
Count buffer requests from the fixed construction and output code. Keep the
linked disassembly. Make no allocator call, hardware event or cache claims.

## Boundaries

* Build includes index allocation, construction, consumption and destruction.
* First includes construction, replay, answer vector allocation, consumption
  and destruction of both index and output.
* Warm builds once, runs one entire trace, then restores every written slot
  before timing a second replay. Include answer allocation, consumption
  and drop. Exclude final index teardown. No query or update needs scratch
  allocation after construction.

All three exclude process launch, input generation, checks and printing.
First means first use in a fresh process. Page cache and CPU state may
persist. Pin the first allowed logical CPU. Compile once per host with
Rust 1.99.0, edition 2024, optimization 3 and native CPU features.

## Selection before measurement

Use six paired blocks in each cell. Seed 89 randomizes cell order per
round and the six pairs of outside labels per cell without replacement.
Shuffle the inner two, randomly reflect, then run the order and its reverse.
Each position sees each label three times. Each application is one fresh
process with the same trace. Mirroring balances additive linear position
drift. Assume negligible carryover. Average the two times per label per
block. Report the median and inclusive quartiles of six block means.
Operations within a process are subsamples.

Choose a candidate only if its median paired time ratio is at most 0.95
against each rival and it wins at least five of six blocks against each.
If either duplicate walk beats its counterpart by this rule, withhold
the cell. The duplicate checks scheduling and analysis through the same
path. It cannot establish null calibration. Stop on failure or 30-second
process timeout. Keep attempted records. Require a complete schedule.

One descriptive look at 30 cells and 1440 processes per host. No pilot
variance, power target, confidence bound, family error claim, pooling or
tail estimate. Scope the decisions to these builds, inputs and hosts.
The receipt records source, linked binary, environment and archive hashes.
