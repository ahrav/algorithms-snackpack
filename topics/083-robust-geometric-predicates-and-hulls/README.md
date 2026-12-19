# 083 Robust geometric predicates and convex hulls

Keep the middle point of a genuine left turn. A rounded zero can erase it.

## A corner one unit from a zero determinant

Take A = (0,0), B = (N,N-1), C = (N+1,N) with N = 2^30 in a plane
whose y coordinate increases upward. The two products of coordinate
differences are N² and (N-1)(N+1). Both round to N² in binary64. Their
exact difference is +1, so B belongs on the lower boundary. Applying a
tolerance after rounding still loses B. Run from the workspace root.

```sh
cargo run -p topic-083 --example trace
cargo test -p topic-083 --all-targets
```

The trace asserts that a rounded-zero decision gives [A,C]. All three
exact implementations return [A,B,C]. Reversing the last two points
reverses the sign. Repeating one point produces a real zero.

## Contract and arithmetic

For signed 32-bit coordinates compare (Bx-Ax)(Cy-Ay) with (By-Ay)(Cx-Ax).
Greater, equal and less mean left, straight and right respectively.

- `wide` converts to i128 before subtracting. Each difference has magnitude
  below 2^32, each product below 2^64 and the determinant below 2^65.
  A late cast can overflow during subtraction. Full-range i64 coordinates
  need a separate proof or more precision.
- `filtered` first computes both products in binary64. The differences
  are exact integers in this domain. Rounding each product to the same
  format preserves weak order. A strict comparison is decisive. On equality
  compute `wide` from the inputs. If every test ties, as on a straight
  line, every call pays for both stages. A general floating-point predicate
  needs bounds on subtraction errors too. See
  [Shewchuk's adaptive predicates](https://www.cs.cmu.edu/~quake/robust.html).
- `area` compares the two cyclic sums of three coordinate products, each
  product computed in i64 and accumulated in i128. Expansion cancels the
  repeated Ax times Ay term and gives the same signed double area.

## From a sign to an ordered boundary

[Andrew's scan](https://doi.org/10.1016/0020-0190%2879%2990072-3)
sorts distinct points by x then y. For each new point pop the previous
endpoint while the last three would turn right or stay straight. On the
lower scan such a middle point lies above or on the chord. The reversed
scan applies the same rule to the upper boundary. Repeat after each pop.
A point can leave one scan and still belong to the other.

Return extreme vertices counterclockwise from the lexicographic minimum,
with no repeated closing point. Empty and singleton sets retain their size.
A straight line yields the two ends. Joining both halves without their last
points handles the common ends. Keeping all edge samples needs a different
tie policy and a separate all-collinear case.

For n inputs, sorting costs O(n log n). Each unique point enters and leaves
at most once per pass, giving O(n) scan time and space. Here three points
give six pushes and two turn tests. The reference walk scans all n points
for each of h vertices, nine visits for this triangle.

Use direct widening for whole hulls here. The filter won some isolated
x86 batches. See [the measured choices](measurements/README.md).
A revisit could compare general floating-point adaptive exact predicates,
including error bounds, and an all-boundary-points contract.
