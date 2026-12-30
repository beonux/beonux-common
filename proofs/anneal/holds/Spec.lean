-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- `id` is the number Anneal gave the function called `name`. -/
def Named (program : Program) (name : String) (id : Nat) : Prop :=
  ∃ body, Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = name

/-- Given `args`, function `id` returns `result`. -/
def Returns (program : Program) (id : Nat) (args : List Val) (result : Val) : Prop :=
  Behavior (entryProgForBody program id) { args := args }
    (.returned ⟨result, ⟨[]⟩⟩)

/-- A `u32` holding `n`. -/
def number (n : Nat) : Val := .scalar ⟨.i32, false, BitVec.ofNat 128 n⟩

/-- For all three numbers, `holds` answers yes exactly when the text lies inside
the bytes that are left and is not longer than the app allows. -/
def tells (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::holds" id ∧
    ∀ left length most : Nat, left < 2 ^ 32 → length < 2 ^ 32 → most < 2 ^ 32 →
      ∃ yes : Bool, Returns program id [number left, number length, number most] (.bool yes) ∧
        (yes = true ↔ length ≤ left ∧ length ≤ most)

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, tells⟩

end Spec

end
