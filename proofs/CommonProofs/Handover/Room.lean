-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The sound always finds a place

A model of `Reader::room` in `core/src/handover/reader.rs`. Pictures and sound
share the places. The window keeps a picture until the sound has come to it, so
pictures must never take every place. -/

namespace Handover

/-- How many places are free, hold a picture, or hold sound. -/
structure Room where
  free : Nat
  pictures : Nat
  sounds : Nat

inductive Step (spare : Nat) : Room → Room → Prop where
  /-- `room(turn, spare)`: only when more than `spare` places are free. -/
  | picture {r} : r.free > spare → Step spare r { r with free := r.free - 1, pictures := r.pictures + 1 }
  /-- `room(turn, 0)` -/
  | sound {r} : r.free > 0 → Step spare r { r with free := r.free - 1, sounds := r.sounds + 1 }
  | pictureBack {r} : r.pictures > 0 → Step spare r { r with free := r.free + 1, pictures := r.pictures - 1 }
  | soundBack {r} : r.sounds > 0 → Step spare r { r with free := r.free + 1, sounds := r.sounds - 1 }

inductive Steps (spare : Nat) : Room → Room → Prop where
  | none {r} : Steps spare r r
  | more {a b c} : Steps spare a b → Step spare b c → Steps spare a c

/-- Whatever happened before: when the window has played its sound, at least `spare` places are
free, although it may still hold every picture. -/
theorem sound_finds_a_place {count spare : Nat} (few : spare ≤ count) {r : Room}
    (h : Steps spare ⟨count, 0, 0⟩ r) (played : r.sounds = 0) : spare ≤ r.free := by
  have all : r.free + r.pictures + r.sounds = count ∧ r.pictures + spare ≤ count := by
    clear played
    generalize s : (⟨count, 0, 0⟩ : Room) = start at h
    induction h with
    | none => subst s; simp; omega
    | more _ step ih =>
      cases step <;> simp_all <;> omega
  omega

/-- Without a spare place they can wait for each other for ever: pictures have every place. -/
theorem without_spare_it_can_stop (count : Nat) : Steps 0 ⟨count, 0, 0⟩ ⟨0, count, 0⟩ := by
  have go : ∀ n, n ≤ count → Steps 0 ⟨count, 0, 0⟩ ⟨count - n, n, 0⟩ := by
    intro n
    induction n with
    | zero => intro _; exact .none
    | succ n ih =>
      intro h
      have := Steps.more (ih (by omega)) (.picture (by simp; omega))
      simpa [Nat.sub_sub] using this
  simpa using go count (Nat.le_refl _)

end Handover
