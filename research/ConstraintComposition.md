Right. Constraints interact at two points: when spaces meet in composition, and when constraints accumulate through subspace chains. Let me work through both.

## 1. Space Composition

```
F1 := A => B where P
F2 := B where Q => C
```

F1 produces B constrained by P. F2 requires B constrained by Q. For `F1 . F2` to be valid, the B that F1 produces must be within the B that F2 accepts. This means P must imply Q, or at least be compatible with Q.

Three cases:

**P implies Q (P ⊆ Q):**
```
F1 := A => Nat where n > 5
F2 := Nat where n > 0 => C

-- n > 5 implies n > 0
-- F1 . F2 is valid, no residual constraint
-- the composed arrow: A => C
```

The stronger constraint subsumes the weaker one. Composition is clean.

**P and Q are compatible but neither implies the other:**
```
F1 := A => Nat where n > 0
F2 := Nat where n < 100 => C

-- n > 0 does not imply n < 100
-- n < 100 does not imply n > 0
-- but (n > 0 && n < 100) is satisfiable
-- F1 . F2 is valid with combined constraint: n > 0 && n < 100
```

The intersection of the two constraint regions is non-empty. Composition works, but the effective constraint at the boundary is the conjunction `P && Q`. This conjunction propagates forward — C was produced from values satisfying both.

**P and Q are incompatible:**
```
F1 := A => Nat where n > 100
F2 := Nat where n < 50 => C

-- n > 100 && n < 50 is unsatisfiable
-- F1 . F2 is INVALID — no value can pass through the boundary
```

The intersection is empty. The verifier rejects the composition. At layers 0-2, this is decidable. At layer 3, incompatibility becomes an assumption: "assumed compatible."

So the composition rule is:

```
(A => B where P) . (B where Q => C)

if    P && Q is satisfiable:  valid, effective constraint at B is P && Q
if    P && Q is unsatisfiable: invalid composition
if    decidability unknown:    assumed compatible, tracked as obligation
```

## 2. Constraint Stacking

```
X := Y where U
Z := X where G
```

Z is a subspace of X, which is a subspace of Y. The constraints accumulate:

```
Z :: X :: Y

Z carries: U && G
X carries: U
Y carries: (none from these definitions)
```

Same three cases:

**G is consistent with U:**
```
X := Nat where n > 0
Z := X where n < 100

-- Z carries: n > 0 && n < 100
-- satisfiable, Z is a valid non-empty subspace
```

**G strengthens U redundantly:**
```
X := Nat where n > 0
Z := X where n > 5

-- Z carries: n > 0 && n > 5
-- simplifies to: n > 5
-- valid, Z is a narrower subspace of X
```

**G contradicts U:**
```
X := Nat where n > 100
Z := X where n < 50

-- Z carries: n > 100 && n < 50
-- unsatisfiable
-- Z = Void (empty subspace)
```

Z being Void isn't necessarily an error — it might be intentional (an impossible case). But the verifier should flag it: "this space has no inhabitants."

## The General Rule

Whenever two constraints P and Q meet — whether through composition or stacking — there are exactly three operations the verifier performs:

```
Constraint interaction (P meets Q):

1. Conjunction:       P && Q (the combined constraint)
2. Satisfiability:    is P && Q satisfiable?
3. Implication:       does P => Q? does Q => P?

Results:
  P && Q satisfiable, P => Q:    Q is redundant, effective constraint is P
  P && Q satisfiable, Q => P:    P is redundant, effective constraint is Q  
  P && Q satisfiable, neither:   both needed, effective constraint is P && Q
  P && Q unsatisfiable:          empty intersection (Void or invalid composition)
```

And the stratified decidability:

```
Layer 0 (structural):   P and Q are subspace declarations
  -- satisfiability = is the intersection of two coproducts non-empty?
  -- always decidable
  -- example: Shape :: [A | B] && Shape :: [B | C]  =>  Shape :: [B]

Layer 1 (equality):     P and Q are equality constraints
  -- satisfiability = unification
  -- decidable
  -- example: Width = Height && Height = Depth  =>  Width = Height = Depth

Layer 2 (arithmetic):   P and Q are linear arithmetic
  -- satisfiability = linear programming / Presburger arithmetic
  -- decidable (expensive)
  -- example: n > 0 && n < 100  =>  0 < n < 100

Layer 3 (arbitrary):    P and Q are opaque predicates
  -- satisfiability = unknown
  -- tracked as assumption
  -- example: isValid(x) && isComplete(x)  =>  assumed compatible
```

## Interaction With the Lattice

The constraint conjunction `P && Q` at a space boundary is itself a lattice operation. The space of values satisfying P is a subspace. The space of values satisfying Q is a subspace. Their conjunction is the meet:

```
(S where P) ∧ (S where Q) = S where (P && Q)
```

And this is just the product in your lattice, since product is meet and meet of subspaces is intersection:

```
[S where P , S where Q] = S where (P && Q)
```

By product idempotency `[S , S] = S`, the space collapses to one copy of S with the combined constraint. This is consistent — constraint interaction is a product operation on constrained subspaces.

Similarly for coproduct:

```
[S where P | S where Q] = S where (P || Q)
```

By coproduct idempotency `[S | S] = S`, with the disjunction of constraints. The coproduct gives you the union of the constraint regions.

So constraint interaction doesn't need new rules — it falls out of the lattice operations you already have:

```
Product of constrained spaces   = conjunction of constraints
Coproduct of constrained spaces = disjunction of constraints
Subspace stacking                = conjunction (accumulation)
Composition boundary             = conjunction (compatibility check)
```

The only new thing is the verifier's obligation to check satisfiability of the conjunction, stratified by decidability layer.