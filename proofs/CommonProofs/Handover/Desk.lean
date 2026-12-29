-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # Who has which place

A model of `core/src/handover/desk.rs`. The locked process sends records, and
the window keeps a desk. `held` is not in the program: it stands for the pieces
that the window has and has not given back. -/

namespace Handover

/-- `desk::PATIENCE` -/
def patience : Nat := 256

/-- `Piece::kind` -/
inductive Kind where
  | picture | sound | bytes
deriving DecidableEq

/-- `desk::Desk`, without the fault that it remembers. -/
structure Desk where
  /-- The places that the locked process may fill. -/
  out : Nat → Bool
  /-- The places that the window has. -/
  held : Nat → Bool
  count : Nat
  size : Nat
  turn : Nat
  /-- When the last piece of each kind was due. -/
  last : Kind → Nat
  ended : Bool
  idle : Nat

/-- What a record says, after its bytes were read. -/
inductive Word where
  | piece (place time : Nat) (kind : Kind) (bytes : Nat)
  | end
  | note

/-- Change one value. -/
def put (f : Nat → Bool) (place : Nat) (value : Bool) : Nat → Bool :=
  fun p => if p = place then value else f p

/-- `Desk::new` -/
def Desk.new (count size : Nat) : Desk :=
  { out := fun p => decide (p < count), held := fun _ => false, count, size,
    turn := 0, last := fun _ => 0, ended := false, idle := 0 }

/-- `Desk::hear` for a desk that is not broken. Nothing when a rule is broken.
A piece of an older turn goes straight back, as `Window::hear` does. -/
def Desk.hear (d : Desk) (turn : Nat) : Word → Option Desk
  | .piece place time kind bytes =>
    if turn > d.turn then none
    else if turn = d.turn then
      if bytes > d.size ∨ d.ended = true ∨ time < d.last kind ∨ d.out place = false then none
      else some { d with
        out := put d.out place false, held := put d.held place true, idle := 0,
        last := fun k => if k = kind then time else d.last k }
    else if d.idle + 1 > patience ∨ bytes > d.size ∨ d.out place = false then none
    else some { d with idle := d.idle + 1 }
  | .end =>
    if turn > d.turn ∨ d.idle + 1 > patience then none
    else some { d with idle := d.idle + 1, ended := d.ended || decide (turn = d.turn) }
  | .note =>
    if turn > d.turn ∨ d.idle + 1 > patience then none
    else some { d with idle := d.idle + 1 }

/-- `Desk::give_back`, for a place that the window has. -/
def Desk.giveBack (d : Desk) (place : Nat) : Desk :=
  if d.held place then { d with out := put d.out place true, held := put d.held place false } else d

/-- `Desk::new_turn` -/
def Desk.newTurn (d : Desk) : Desk :=
  { d with turn := d.turn + 1, last := fun _ => 0, ended := false, idle := 0 }

/-- Each place of the memory is with one side and never with both, and no other place exists. -/
def Desk.Sound (d : Desk) : Prop :=
  ∀ p, (p < d.count → d.out p = !d.held p) ∧ (d.count ≤ p → d.out p = false ∧ d.held p = false)

theorem sound_new (count size : Nat) : (Desk.new count size).Sound := by
  intro p; simp [Desk.new]

theorem sound_giveBack {d : Desk} (h : d.Sound) (place : Nat) : (d.giveBack place).Sound := by
  unfold Desk.giveBack
  split
  · intro p
    have hp := h p
    by_cases e : p = place
    · subst e
      refine ⟨fun _ => by simp [put], fun far => ?_⟩
      have := (hp.2 far).2; simp_all
    · simpa [put, e] using hp
  · exact h

theorem sound_newTurn {d : Desk} (h : d.Sound) : d.newTurn.Sound := h

theorem sound_hear {d d' : Desk} (h : d.Sound) {turn : Nat} {w : Word}
    (heard : d.hear turn w = some d') : d'.Sound := by
  cases w with
  | piece place time kind bytes =>
    simp only [Desk.hear] at heard
    split at heard
    · cases heard
    · split at heard
      · split at heard
        · cases heard
        · rename_i ok
          cases heard
          intro p
          have hp := h p
          by_cases e : p = place
          · subst e
            refine ⟨fun _ => by simp [put], fun far => ?_⟩
            have := (hp.2 far).1; simp_all
          · simpa [put, e] using hp
      · split at heard
        · cases heard
        · cases heard; exact h
  | «end» => simp only [Desk.hear] at heard; split at heard <;> cases heard; exact h
  | note => simp only [Desk.hear] at heard; split at heard <;> cases heard; exact h

/-- A piece that is accepted lies inside the memory, in a place that the window did not have,
and is due no earlier than the last of its kind. -/
theorem piece_is_right {d d' : Desk} (h : d.Sound) {place time bytes : Nat} {kind : Kind}
    (heard : d.hear d.turn (.piece place time kind bytes) = some d') :
    place * d.size + bytes ≤ d.count * d.size ∧ d.held place = false ∧ d'.held place = true
      ∧ d.last kind ≤ time ∧ d'.last kind = time ∧ ∀ other, other ≠ kind → d'.last other = d.last other := by
  simp only [Desk.hear, gt_iff_lt, Nat.lt_irrefl, ite_false, ite_true] at heard
  split at heard
  · cases heard
  · rename_i ok
    cases heard
    simp only [not_or, Nat.not_lt, Bool.not_eq_false] at ok
    obtain ⟨fits, _, later, free⟩ := ok
    have near : place < d.count := by
      apply Nat.lt_of_not_le; intro far
      have := ((h place).2 far).1; simp_all
    have mine := (h place).1 near
    refine ⟨?_, by simp_all, by simp [put], later, by simp, fun other no => by simp [no]⟩
    calc place * d.size + bytes ≤ place * d.size + d.size := by omega
      _ = (place + 1) * d.size := by rw [Nat.succ_mul]
      _ ≤ d.count * d.size := Nat.mul_le_mul_right _ near

/-- A record is of use when it is a piece of the current turn. -/
def ofUse (turn : Nat) : Nat × Word → Bool
  | (t, .piece ..) => decide (t = turn)
  | _ => false

/-- Take in one record after the other, giving nothing back in between. -/
def Desk.hearAll (d : Desk) : List (Nat × Word) → Option Desk
  | [] => some d
  | (t, w) :: rest => (d.hear t w).bind (·.hearAll rest)

theorem idle_grows {d d' : Desk} {t : Nat} {w : Word} (h : d.hear t w = some d')
    (no : ofUse d.turn (t, w) = false) :
    d'.idle = d.idle + 1 ∧ d.idle + 1 ≤ patience ∧ d'.turn = d.turn := by
  cases w with
  | piece place time kind bytes =>
    have other : t ≠ d.turn := by simpa [ofUse] using no
    simp only [Desk.hear, ite_eq_right other] at h
    split at h
    · cases h
    · split at h
      · cases h
      · cases h; simp_all <;> omega
  | «end» => simp only [Desk.hear] at h; split at h <;> cases h; simp_all <;> omega
  | note => simp only [Desk.hear] at h; split at h <;> cases h; simp_all <;> omega

/-- However the locked process mixes old pieces, notes and ends: after 256 of them in a row
the film is over. So `Window::hear` always comes back. -/
theorem no_flood {d d' : Desk} {records : List (Nat × Word)}
    (h : d.hearAll records = some d') (no : ∀ r ∈ records, ofUse d.turn r = false) :
    records.length ≤ patience - d.idle := by
  induction records generalizing d with
  | nil => simp
  | cons r rest ih =>
    obtain ⟨t, w⟩ := r
    simp only [Desk.hearAll, Option.bind_eq_some_iff] at h
    obtain ⟨next, one, more⟩ := h
    have step := idle_grows one (no _ (by simp))
    have := ih more (fun r hr => step.2.2 ▸ no r (by simp [hr]))
    simp only [List.length_cons]; omega

end Handover
