-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The sound and the pictures always find a place

A model of `Reader::room` and `Reader::room_for_sound` in `core/src/handover/reader.rs`.
Pictures and sound share the places. The window keeps a picture until the sound has come to
it, so pictures must never take every place. A fast sound must not take them all either. -/

namespace Handover

/-- How many places are free, hold a picture, or hold sound. -/
structure Room where
  free : Nat
  pictures : Nat
  sounds : Nat

inductive Step (count spare : Nat) : Room → Room → Prop where
  /-- `room(turn, spare)`: only when more than `spare` places are free. -/
  | picture {r} : r.free > spare →
      Step count spare r { r with free := r.free - 1, pictures := r.pictures + 1 }
  /-- `room_for_sound(turn, spare)`: only while there is less sound than `count - spare - 1`. -/
  | sound {r} : r.free > 0 → r.sounds < count - spare - 1 →
      Step count spare r { r with free := r.free - 1, sounds := r.sounds + 1 }
  | pictureBack {r} : r.pictures > 0 →
      Step count spare r { r with free := r.free + 1, pictures := r.pictures - 1 }
  | soundBack {r} : r.sounds > 0 →
      Step count spare r { r with free := r.free + 1, sounds := r.sounds - 1 }

inductive Steps (count spare : Nat) : Room → Room → Prop where
  | none {r} : Steps count spare r r
  | more {a b c} : Steps count spare a b → Step count spare b c → Steps count spare a c

/-- No place is lost, and neither kind has more than it may. -/
theorem shares {count spare : Nat} (few : spare < count) {r : Room}
    (h : Steps count spare ⟨count, 0, 0⟩ r) :
    r.free + r.pictures + r.sounds = count ∧ r.pictures + spare ≤ count ∧ r.sounds + spare < count := by
  generalize s : (⟨count, 0, 0⟩ : Room) = start at h
  induction h with
  | none => subst s; simp; omega
  | more _ step ih => cases step <;> simp_all <;> omega

/-- Whatever happened before: when the window has played its sound, at least `spare` places are
free and sound may take one, although the window may still hold every picture. -/
theorem sound_finds_a_place {count spare : Nat} (few : spare + 1 < count) {r : Room}
    (h : Steps count spare ⟨count, 0, 0⟩ r) (played : r.sounds = 0) :
    spare ≤ r.free ∧ r.sounds < count - spare - 1 := by
  have := shares (by omega) h
  omega

/-- And when it has shown its pictures, the next one may take a place, however much sound the
window holds. -/
theorem picture_finds_a_place {count spare : Nat} (few : spare < count) {r : Room}
    (h : Steps count spare ⟨count, 0, 0⟩ r) (shown : r.pictures = 0) : spare < r.free := by
  have := shares few h
  omega

/-- Without a spare place they can wait for each other for ever: pictures have every place. -/
theorem without_spare_it_can_stop (count : Nat) : Steps count 0 ⟨count, 0, 0⟩ ⟨0, count, 0⟩ := by
  have go : ∀ n, n ≤ count → Steps count 0 ⟨count, 0, 0⟩ ⟨count - n, n, 0⟩ := by
    intro n
    induction n with
    | zero => intro _; exact .none
    | succ n ih =>
      intro h
      have := Steps.more (ih (by omega)) (.picture (by simp; omega))
      simpa [Nat.sub_sub] using this
  simpa using go count (Nat.le_refl _)

end Handover
