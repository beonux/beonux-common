-- SPDX-License-Identifier: MIT OR Apache-2.0
import CommonProofs.Handover.Shape

/-! # A picture in a buffer of the graphics card

A model of `Card::fits` in `core/src/handover/card.rs` for the two planes that
people see, light and colour. What the card has packed is known to its driver
only. -/

namespace Handover

/-- `card::Plane` -/
structure Plane where
  start : Nat
  row : Nat

/-- The part of `Card::fits` about light and colour, in a buffer of `size` bytes. -/
def cardFits (points : Points) (width height size : Nat) (light colour : Plane) : Prop :=
  1 ≤ width ∧ width ≤ largest ∧ 1 ≤ height ∧ height ≤ largest
    ∧ (points.least width ≤ light.row ∧ light.row ≤ 4 * largest
      ∧ light.start + light.row * height ≤ size)
    ∧ (points.least width ≤ colour.row ∧ colour.row ≤ 4 * largest
      ∧ colour.start + colour.row * ((height + 1) / 2) ≤ size)

/-- Every byte of every point lies inside the buffer: in row `y` of the light, and in the row
that it shares with a neighbour for its colour. -/
theorem points_are_inside {points : Points} {width height size : Nat} {light colour : Plane}
    (h : cardFits points width height size light colour) {y byte : Nat} (row : y < height)
    (inRow : byte < points.least width) :
    light.start + light.row * y + byte < size ∧ colour.start + colour.row * (y / 2) + byte < size := by
  obtain ⟨_, _, _, _, ⟨wide, _, inside⟩, ⟨wide', _, inside'⟩⟩ := h
  have next : light.row * y + light.row ≤ light.row * height := by
    rw [← Nat.mul_succ]; exact Nat.mul_le_mul_left _ row
  have next' : colour.row * (y / 2) + colour.row ≤ colour.row * ((height + 1) / 2) := by
    rw [← Nat.mul_succ]; exact Nat.mul_le_mul_left _ (by omega)
  constructor <;> omega

/-- No sum in `Card::fits` runs over: a start has 32 bits, and the sum has 64. -/
theorem sums_are_small {row rows start : Nat} (few : row < 2 ^ 32) (high : rows ≤ largest)
    (near : start < 2 ^ 32) : start + row * rows < 2 ^ 64 := by
  have : row * rows ≤ 2 ^ 32 * 16384 := Nat.mul_le_mul (Nat.le_of_lt few) high
  omega

end Handover
