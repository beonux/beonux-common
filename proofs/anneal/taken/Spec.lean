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

/-- For all thirty-two cases, `taken` answers yes exactly when the piece fits,
the locked process has the place, and, if the piece belongs to the current
turn, that turn is not over and its time does not go back. -/
def tells (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::taken" id ∧
    ∀ fits there now ended forward : Bool,
      ∃ yes : Bool,
        Returns program id [.bool fits, .bool there, .bool now, .bool ended, .bool forward]
          (.bool yes) ∧
        (yes = true ↔ fits = true ∧ there = true ∧
          (now = true → ended = false ∧ forward = true))

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, tells⟩

end Spec

end
