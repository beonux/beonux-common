-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # Numbers and texts in bytes

A model of `core/src/fields.rs`. Bytes are a list, a length is a natural number, and `size`
stands for the bytes of a number: 8 for a number, 4 for the length of a text. How four or
eight bytes make a number is left to Rust. -/

namespace CommonProofs.Fields

variable {Byte : Type}

/-- `Reader::number`: the bytes of the number, and what is left. -/
def number (size : Nat) (left : List Byte) : Option (List Byte × List Byte) :=
  if size ≤ left.length then some (left.splitAt size) else none

/-- The rest of `Reader::text`, when `length` was read. -/
def text (length most : Nat) (left : List Byte) : Option (List Byte × List Byte) :=
  if length ≤ left.length ∧ length ≤ most then some (left.splitAt length) else none

/-- A number that is read has its size, and it was there, directly before what is left. -/
theorem number_lies_inside {size : Nat} {left read rest : List Byte}
    (h : number size left = some (read, rest)) : read ++ rest = left ∧ read.length = size := by
  unfold number at h
  split at h <;> simp only [List.splitAt_eq, Option.some.injEq, Prod.mk.injEq, reduceCtorEq] at h
  obtain ⟨rfl, rfl⟩ := h
  exact ⟨List.take_append_drop .., by simp; omega⟩

/-- A text that is read was there too, and it is no longer than the app allows. -/
theorem text_lies_inside {length most : Nat} {left read rest : List Byte}
    (h : text length most left = some (read, rest)) :
    read ++ rest = left ∧ read.length = length ∧ length ≤ most := by
  unfold text at h
  split at h <;> simp only [List.splitAt_eq, Option.some.injEq, Prod.mk.injEq, reduceCtorEq] at h
  obtain ⟨rfl, rfl⟩ := h
  exact ⟨List.take_append_drop .., by simp; omega, by omega⟩

/-- Every number takes bytes away, so a list of them has an end. -/
theorem number_takes {size : Nat} {left read rest : List Byte} (some_size : 0 < size)
    (h : number size left = some (read, rest)) : rest.length < left.length := by
  have ⟨all, length⟩ := number_lies_inside h
  rw [← all, List.length_append]; omega

/-- What a `Writer` wrote comes back, whatever follows it. -/
theorem number_comes_back (bytes rest : List Byte) :
    number bytes.length (bytes ++ rest) = some (bytes, rest) := by
  simp [number]

/-- So does a text that is not longer than the app allows. -/
theorem text_comes_back {most : Nat} (bytes rest : List Byte) (fits : bytes.length ≤ most) :
    text bytes.length most (bytes ++ rest) = some (bytes, rest) := by
  simp [text, fits]

/-- `Writer::add_text` goes back from the wanted length to the end of a whole letter. -/
def cut (whole : Nat → Bool) : Nat → Nat
  | 0 => 0
  | n + 1 => if whole (n + 1) then n + 1 else cut whole n

/-- It stops, the text is not longer than wanted, and it ends with a whole letter. -/
theorem cut_is_whole {whole : Nat → Bool} (start : whole 0) (wanted : Nat) :
    cut whole wanted ≤ wanted ∧ whole (cut whole wanted) := by
  induction wanted with
  | zero => exact ⟨Nat.le_refl 0, start⟩
  | succ n ih =>
    unfold cut
    split
    · exact ⟨Nat.le_refl _, by assumption⟩
    · exact ⟨by omega, ih.2⟩

/-- No longer start of the text would do. -/
theorem cut_is_longest {whole : Nat → Bool} {wanted other : Nat}
    (is_whole : whole other) (fits : other ≤ wanted) : other ≤ cut whole wanted := by
  induction wanted with
  | zero => omega
  | succ n ih =>
    unfold cut
    split
    · exact fits
    · rename_i no
      have : other ≠ n + 1 := fun same => no (same ▸ is_whole)
      exact ih (by omega)

end CommonProofs.Fields
