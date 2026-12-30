-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The parts of a picture

A model of `Picture::parts` in `core/src/handover/words.rs`: brightness, then
the colours in one part, or in two parts of half the row, or everything in
one part. -/

namespace Handover

/-- `words::LARGEST` -/
def largest : Nat := 16384

structure Part where
  start : Nat
  row : Nat
  rows : Nat

/-- The first byte behind a part. -/
def Part.stop (p : Part) : Nat := p.start + p.row * p.rows

/-- `words::Points` -/
inductive Points where
  | nv12 | p010 | i420 | bgra

/-- How many bytes a row needs for its points, in pairs where two share their colour. -/
def Points.least (width : Nat) : Points → Nat
  | .nv12 | .i420 => 2 * ((width + 1) / 2)
  | .p010 => 4 * ((width + 1) / 2)
  | .bgra => 4 * width

/-- The row of the colours, and how many rows the second and the third part have. -/
def Points.colours (row half : Nat) : Points → Nat × Nat × Nat
  | .nv12 | .p010 => (row, half, 0)
  | .i420 => (row / 2, half, half)
  | .bgra => (row, 0, 0)

/-- `Picture::parts` -/
def parts (points : Points) (width height row : Nat) : Option (Part × Part × Part) :=
  if 1 ≤ width ∧ width ≤ largest ∧ 1 ≤ height ∧ height ≤ largest
      ∧ points.least width ≤ row ∧ row ≤ 4 * largest ∧ row % 2 = 0 then
    let light := row * height
    let c := points.colours row ((height + 1) / 2)
    some (⟨0, row, height⟩, ⟨light, c.1, c.2.1⟩, ⟨light + c.1 * c.2.1, c.1, c.2.2⟩)
  else none

/-- What is known when there are parts. -/
theorem parts_some {points : Points} {width height row : Nat} {p : Part × Part × Part}
    (h : parts points width height row = some p) :
    (1 ≤ width ∧ width ≤ largest ∧ 1 ≤ height ∧ height ≤ largest
      ∧ points.least width ≤ row ∧ row ≤ 4 * largest ∧ row % 2 = 0)
    ∧ p = (⟨0, row, height⟩,
        ⟨row * height, (points.colours row ((height + 1) / 2)).1, (points.colours row ((height + 1) / 2)).2.1⟩,
        ⟨row * height + (points.colours row ((height + 1) / 2)).1 * (points.colours row ((height + 1) / 2)).2.1,
          (points.colours row ((height + 1) / 2)).1, (points.colours row ((height + 1) / 2)).2.2⟩) := by
  unfold parts at h
  dsimp only at h
  by_cases ok : 1 ≤ width ∧ width ≤ largest ∧ 1 ≤ height ∧ height ≤ largest
      ∧ points.least width ≤ row ∧ row ≤ 4 * largest ∧ row % 2 = 0
  · rw [ite_eq_left ok] at h
    exact ⟨ok, (Option.some.inj h).symm⟩
  · rw [ite_eq_right ok] at h
    cases h

/-- `Piece::bytes` for a picture. -/
def bytes (p : Part × Part × Part) : Nat := max p.2.1.stop p.2.2.stop

/-- The parts lie behind each other, none reaches into the next, and all are inside the piece. -/
theorem parts_do_not_touch {points : Points} {width height row : Nat} {p : Part × Part × Part}
    (h : parts points width height row = some p) :
    p.1.start = 0 ∧ p.1.stop = p.2.1.start ∧ p.2.1.stop = p.2.2.start
      ∧ p.1.stop ≤ bytes p ∧ p.2.1.stop ≤ bytes p ∧ p.2.2.stop ≤ bytes p := by
  obtain ⟨_, rfl⟩ := parts_some h
  refine ⟨rfl, by simp [Part.stop], rfl, ?_, Nat.le_max_left _ _, Nat.le_max_right _ _⟩
  exact Nat.le_trans (by simp [Part.stop]) (Nat.le_max_left _ _)

/-- Every row has room for its points: brightness for each point and colour for each pair, or
four bytes for each point. -/
theorem rows_are_long_enough {points : Points} {width height row : Nat} {p : Part × Part × Part}
    (h : parts points width height row = some p) :
    points.least width ≤ p.1.row ∧ (points = .i420 → (width + 1) / 2 ≤ p.2.1.row)
      ∧ (points = .nv12 → 2 * ((width + 1) / 2) ≤ p.2.1.row)
      ∧ (points = .p010 → 4 * ((width + 1) / 2) ≤ p.2.1.row) := by
  obtain ⟨ok, rfl⟩ := parts_some h
  cases points <;> simp [Points.least, Points.colours] at ok ⊢ <;> omega

/-- No number runs over, not even where a size has 32 bits. -/
theorem bytes_are_few {points : Points} {width height row : Nat} {p : Part × Part × Part}
    (h : parts points width height row = some p) : bytes p ≤ 1610612736 := by
  obtain ⟨⟨_, _, _, high, _, wide, _⟩, rfl⟩ := parts_some h
  simp only [largest] at high wide
  have half : (height + 1) / 2 ≤ 8192 := by omega
  have light : row * height ≤ 65536 * 16384 := Nat.mul_le_mul (by omega) high
  have full : row * ((height + 1) / 2) ≤ 65536 * 8192 := Nat.mul_le_mul (by omega) half
  have part : row / 2 * ((height + 1) / 2) ≤ 32768 * 8192 := Nat.mul_le_mul (by omega) half
  cases points <;> simp [bytes, Part.stop, Points.colours] <;> omega

end Handover
