# Constant arrows

For a point `a` of a type `A`, the constant function on the directed interval
takes both endpoints to `a`.

```rzk
#lang rzk-1

#define constant (A : U) (a : A)
  : 2 → A
  := \ t → a
```

## Checking the endpoints

We can use `constant` in a later block. Both equalities hold by reflexivity.

```rzk
#define at-source (A : U) (a : A)
  : constant A a 0₂ = a
  := refl

#define at-target (A : U) (a : A)
  : constant A a 1₂ = a
  := refl
```

The same function can be written with an explicit argument.

```text
constant A a t = a
```
