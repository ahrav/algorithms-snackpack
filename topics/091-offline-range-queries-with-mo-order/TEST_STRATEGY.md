# Test strategy

Scope and contract. Count distinct dense IDs on a shared snapshot.
Preserve every half-open range and output slot. Reject invalid inputs in
the specified priority order before executing a plan.

Primary technique. Compare each ordinary and profiled answer vector with
a fresh ordered set per original slice. The oracle neither moves a window
nor sorts requests. Secondary techniques use exact error checks, known
movement counts and longer histories.

Domain and bounds. Exercise all 68,851 ordered range pairs on every binary
array of length zero through six. Include empty input, repeated ranges,
the eight-item trace and all 160 prefixes of a deterministic sequence
on 97 items. Run the ten fixed benchmark shapes before timing.
Replay with the commands in README.md.

A green run establishes agreement on these inputs. Large alphabets, memory
exhaustion and edits remain outside the contract. No delegated checks.
A future threshold variant needs exact one-to-two and two-to-one examples.

## Invariant audit

| Claim | Plausible violation | Independent observation and comparator |
| --- | --- | --- |
| Boundaries and precedence | Accept ID equal to alphabet size or a reversed range | Exact error kind and index for [0,3] with alphabet 3 and [1,0) on one item |
| Fresh scan | Keep stamps from an earlier request | Two copies of [0,1) both answer one by fresh set |
| Last copy | Decrement distinct on every drop | [0,2) to [1,2) over AA stays at one |
| Caller order | Write to a fixed slot | Empty then singleton must return [0,1] |
| Sweep | Leave stale marks | [1,2) over AA still counts one |
| Work profile | Substitute the classic width for Snake | Width four and 14 edits on the eight-item trace versus 32 in input order |
| History | Reuse stale state after a jump | Compare every answer by index on every tested prefix, including disjoint pairs |

Mutation backstop. Seven isolated local builds changed the domain check,
reversed-range check, scan stamp, removal rule, output slot, stale mark
and width respectively. Each compiled and failed at least one test.
