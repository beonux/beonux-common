-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The parts of a picture

A model of `Picture::parts` in `core/src/handover/words.rs`: brightness, then
the colours in one part, or in two parts of half the row. -/

namespace Handover

/-- `words::LARGEST` -/
def largest : Nat := 16384

structure Part where
  start : Nat
  row : Nat
  rows : Nat

/-- The first byte behind a part. -/
def Part.stop (p : Part) : Nat := p.start + p.row * p.rows

/-- `Picture::parts`. `deep` is P010 with two bytes for each value, `three` is I420. -/
def parts (deep three : Bool) (width height row : Nat) : Option (Part × Part × Part) :=
  let least := if deep then 2 * width else width
  if 1 ≤ width ∧ width ≤ largest ∧ 1 ≤ height ∧ height ≤ largest
      ∧ least ≤ row ∧ row ≤ 4 * largest ∧ row % 2 = 0 then
    let light := row * height
    let half := (height + 1) / 2
    let colour := if three then row / 2 else row
    let third := if three then half else 0
    some (⟨0, row, height⟩, ⟨light, colour, half⟩, ⟨light + colour * half, colour, third⟩)
  else none

/-- What is known when there are parts. -/
theorem parts_some {deep three : Bool} {width height row : Nat} {p : Part × Part × Part}
    (h : parts deep three width height row = some p) :
    (1 ≤ width ∧ width ≤ largest ∧ 1 ≤ height ∧ height ≤ largest
      ∧ (if deep then 2 * width else width) ≤ row ∧ row ≤ 4 * largest ∧ row % 2 = 0)
    ∧ p = (⟨0, row, height⟩, ⟨row * height, if three then row / 2 else row, (height + 1) / 2⟩,
        ⟨row * height + (if three then row / 2 else row) * ((height + 1) / 2),
          if three then row / 2 else row, if three then (height + 1) / 2 else 0⟩) := by
  unfold parts at h
  dsimp only at h
  by_cases ok : 1 ≤ width ∧ width ≤ largest ∧ 1 ≤ height ∧ height ≤ largest
      ∧ (if deep then 2 * width else width) ≤ row ∧ row ≤ 4 * largest ∧ row % 2 = 0
  · rw [ite_eq_left ok] at h
    exact ⟨ok, (Option.some.inj h).symm⟩
  · rw [ite_eq_right ok] at h
    cases h

/-- `Piece::bytes` for a picture. -/
def bytes (p : Part × Part × Part) : Nat := max p.2.1.stop p.2.2.stop

/-- The parts lie behind each other, none reaches into the next, and all are inside the piece. -/
theorem parts_do_not_touch {deep three : Bool} {width height row : Nat} {p : Part × Part × Part}
    (h : parts deep three width height row = some p) :
    p.1.start = 0 ∧ p.1.stop = p.2.1.start ∧ p.2.1.stop = p.2.2.start
      ∧ p.1.stop ≤ bytes p ∧ p.2.1.stop ≤ bytes p ∧ p.2.2.stop ≤ bytes p := by
  obtain ⟨_, rfl⟩ := parts_some h
  refine ⟨rfl, by simp [Part.stop], rfl, ?_, Nat.le_max_left _ _, Nat.le_max_right _ _⟩
  exact Nat.le_trans (by simp [Part.stop]) (Nat.le_max_left _ _)

/-- Every row has room for its points: brightness for each point, colour for each pair. -/
theorem rows_are_long_enough {deep three : Bool} {width height row : Nat} {p : Part × Part × Part}
    (h : parts deep three width height row = some p) :
    width ≤ p.1.row ∧ (three = true → (width + 1) / 2 ≤ p.2.1.row)
      ∧ (three = false → 2 * ((width + 1) / 2) ≤ p.2.1.row) := by
  obtain ⟨ok, rfl⟩ := parts_some h
  cases deep <;> cases three <;> simp at ok ⊢ <;> omega

/-- No number runs over, not even where a size has 32 bits. -/
theorem bytes_are_few {deep three : Bool} {width height row : Nat} {p : Part × Part × Part}
    (h : parts deep three width height row = some p) : bytes p ≤ 1610612736 := by
  obtain ⟨⟨_, _, _, high, _, wide, _⟩, rfl⟩ := parts_some h
  simp only [largest] at high wide
  have half : (height + 1) / 2 ≤ 8192 := by omega
  have light : row * height ≤ 65536 * 16384 := Nat.mul_le_mul (by omega) high
  have full : row * ((height + 1) / 2) ≤ 65536 * 8192 := Nat.mul_le_mul (by omega) half
  have part : row / 2 * ((height + 1) / 2) ≤ 32768 * 8192 := Nat.mul_le_mul (by omega) half
  cases three <;> simp [bytes, Part.stop] <;> omega

end Handover
