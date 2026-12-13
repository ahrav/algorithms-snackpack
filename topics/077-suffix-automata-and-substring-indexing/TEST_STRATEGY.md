# Test strategy

Compare both layouts and the windows scan with an independent model
that verifies bytes backwards from each possible end. Enumerate all
511 binary texts through length eight and 127 patterns through length
six, using bytes 0 and 255. Check presence before freezing and exact
counts after. Compare online membership on each prefix of a mixed text.
Exercise every byte, overlong and absent patterns, overlaps, and a chain
with 4094 clones. Check every benchmark pattern in a separate process.

## Invariant audit

| Violation | Discriminating witness |
|---|---|
| Seed a clone with one | In abb, b occurs twice |
| Use reverse creation order | In abb, the root must receive both b endpoints before adding its extra boundary |
| Drop the leading empty boundary | Empty text and pattern count once |
| Discard copied transitions | In abb, bb remains reachable from the clone |

All four single edits compiled separately and failed assertions in the
binary enumeration. The exhaustive bounds leave larger inputs sampled.
Tests assume sufficient memory and representable state identifiers.
