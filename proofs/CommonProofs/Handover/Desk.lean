-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # Who has which place

A model of `core/src/handover/desk.rs`. The locked process sends records, and
the window keeps a desk. `held` and `cardHeld` are not in the program: they stand
for what the window has and has not given back. -/

namespace Handover

/-- `desk::PATIENCE` -/
def patience : Nat := 256

/-- `Piece::kind` -/
inductive Kind where
  | picture | sound | bytes
deriving DecidableEq

/-- `words::Buffer` -/
inductive Buffer where
  | known | new | first
deriving DecidableEq

/-- `desk::Desk`, without the fault that it remembers. -/
structure Desk where
  /-- The places that the locked process may fill. -/
  out : Nat → Bool
  /-- The places that the window has. -/
  held : Nat → Bool
  count : Nat
  size : Nat
  /-- The buffers of the graphics card that the locked process may fill. -/
  cardOut : Nat → Bool
  /-- The buffers that the window has. -/
  cardHeld : Nat → Bool
  cardCount : Nat
  /-- The buffers that the window has seen. -/
  known : Nat → Bool
  turn : Nat
  /-- When the last piece of each kind was due. -/
  last : Kind → Nat
  ended : Bool
  idle : Nat

/-- What a record says, after its bytes were read. -/
inductive Word where
  | piece (place time : Nat) (kind : Kind) (bytes : Nat)
  | card (place time : Nat) (buffer : Buffer)
  | end
  | note

/-- Change one value. -/
def put (f : Nat → Bool) (place : Nat) (value : Bool) : Nat → Bool :=
  fun p => if p = place then value else f p

/-- `Desk::new`. `cards` is 0, or 32 after `Desk::open_cards`. -/
def Desk.new (count size cards : Nat) : Desk :=
  { out := fun p => decide (p < count), held := fun _ => false, count, size,
    cardOut := fun p => decide (p < cards), cardHeld := fun _ => false, cardCount := cards,
    known := fun _ => false,
    turn := 0, last := fun _ => 0, ended := false, idle := 0 }

/-- The buffers that the window knows after a record. -/
def nowKnown (known : Nat → Bool) (place : Nat) : Buffer → Nat → Bool
  | .first => put (fun _ => false) place true
  | _ => put known place true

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
  | .card place time buffer =>
    if turn > d.turn then none
    else if (buffer = .known ∧ d.known place = false) ∨ d.cardOut place = false then none
    else if turn = d.turn then
      if d.ended = true ∨ time < d.last .picture then none
      else some { d with
        cardOut := put d.cardOut place false, cardHeld := put d.cardHeld place true, idle := 0,
        known := nowKnown d.known place buffer,
        last := fun k => if k = .picture then time else d.last k }
    else if d.idle + 1 > patience then none
    else some { d with idle := d.idle + 1, known := nowKnown d.known place buffer }
  | .end =>
    if turn > d.turn ∨ d.idle + 1 > patience then none
    else some { d with idle := d.idle + 1, ended := d.ended || decide (turn = d.turn) }
  | .note =>
    if turn > d.turn ∨ d.idle + 1 > patience then none
    else some { d with idle := d.idle + 1 }

/-- `Desk::give_back`, for a place that the window has. -/
def Desk.giveBack (d : Desk) (place : Nat) : Desk :=
  if d.held place then { d with out := put d.out place true, held := put d.held place false } else d

/-- `Desk::give_back_card`, for a buffer that the window has. -/
def Desk.giveBackCard (d : Desk) (place : Nat) : Desk :=
  if d.cardHeld place then
    { d with cardOut := put d.cardOut place true, cardHeld := put d.cardHeld place false }
  else d

/-- `Desk::new_turn` -/
def Desk.newTurn (d : Desk) : Desk :=
  { d with turn := d.turn + 1, last := fun _ => 0, ended := false, idle := 0 }

/-- Each of `count` things is with one side and never with both, and there are no others. -/
def Shared (count : Nat) (out held : Nat → Bool) : Prop :=
  ∀ p, (p < count → out p = !held p) ∧ (count ≤ p → out p = false ∧ held p = false)

/-- The places of the memory, and the buffers of the graphics card. -/
def Desk.Sound (d : Desk) : Prop :=
  Shared d.count d.out d.held ∧ Shared d.cardCount d.cardOut d.cardHeld

/-- One thing changes hands. -/
theorem shared_put {count : Nat} {out held : Nat → Bool} (h : Shared count out held) {place : Nat}
    (near : place < count) (value : Bool) :
    Shared count (put out place value) (put held place (!value)) := by
  intro p
  by_cases e : p = place
  · subst e
    exact ⟨fun _ => by simp [put], fun far => by omega⟩
  · simpa [put, e] using h p

/-- Whatever one side has does exist. -/
theorem near_of {count : Nat} {out held : Nat → Bool} (h : Shared count out held) {place : Nat}
    (has : out place = true ∨ held place = true) : place < count := by
  apply Nat.lt_of_not_le; intro far
  have := (h place).2 far; simp_all

theorem sound_new (count size cards : Nat) : (Desk.new count size cards).Sound := by
  constructor <;> intro p <;> simp [Desk.new]

theorem sound_giveBack {d : Desk} (h : d.Sound) (place : Nat) : (d.giveBack place).Sound := by
  unfold Desk.giveBack
  split
  · rename_i has
    exact ⟨shared_put h.1 (near_of h.1 (.inr has)) true, h.2⟩
  · exact h

theorem sound_giveBackCard {d : Desk} (h : d.Sound) (place : Nat) : (d.giveBackCard place).Sound := by
  unfold Desk.giveBackCard
  split
  · rename_i has
    exact ⟨h.1, shared_put h.2 (near_of h.2 (.inr has)) true⟩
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
          simp only [not_or, Bool.not_eq_false] at ok
          exact ⟨shared_put h.1 (near_of h.1 (.inl ok.2.2.2)) false, h.2⟩
      · split at heard
        · cases heard
        · cases heard; exact h
  | card place time buffer =>
    simp only [Desk.hear] at heard
    split at heard
    · cases heard
    · split at heard
      · cases heard
      · rename_i ok
        simp only [not_or, Bool.not_eq_false] at ok
        split at heard
        · split at heard
          · cases heard
          · cases heard
            exact ⟨h.1, shared_put h.2 (near_of h.2 (.inl ok.2)) false⟩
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
    have near : place < d.count := near_of h.1 (.inl free)
    have mine := (h.1 place).1 near
    refine ⟨?_, by simp_all, by simp [put], later, by simp, fun other no => by simp [no]⟩
    calc place * d.size + bytes ≤ place * d.size + d.size := by omega
      _ = (place + 1) * d.size := by rw [Nat.succ_mul]
      _ ≤ d.count * d.size := Nat.mul_le_mul_right _ near

/-- The buffers that the window has open, `Buffers::opened`. When a record says that a buffer
comes, `Window::take_in` opens it, or the film ends. -/
def nowOpen (opened : Nat → Bool) (place : Nat) : Buffer → Nat → Bool
  | .known => opened
  | .new => put opened place true
  | .first => put (fun _ => false) place true

/-- When the window accepts a picture on the graphics card, it did not have that buffer, it has it
open now, and the picture is due no earlier than the last one, wherever that was. And it goes on
to have every buffer open whose number it would accept. -/
theorem card_is_right {d d' : Desk} (h : d.Sound) {opened : Nat → Bool}
    (all : ∀ p, d.known p = true → opened p = true) {place time : Nat} {buffer : Buffer}
    (heard : d.hear d.turn (.card place time buffer) = some d') :
    place < d.cardCount ∧ d.cardHeld place = false ∧ d'.cardHeld place = true
      ∧ nowOpen opened place buffer place = true
      ∧ (∀ p, d'.known p = true → nowOpen opened place buffer p = true)
      ∧ d.last .picture ≤ time ∧ d'.last .picture = time := by
  simp only [Desk.hear, gt_iff_lt, Nat.lt_irrefl, ite_false, ite_true] at heard
  split at heard
  · cases heard
  · split at heard
    · cases heard
    · rename_i ok later
      cases heard
      simp only [not_or, not_and, Bool.not_eq_false, Nat.not_lt] at ok later
      have near := near_of h.2 (.inl ok.2)
      have mine := (h.2 place).1 near
      refine ⟨near, by simp_all, by simp [put], ?_, ?_, later.2, by simp⟩
      · cases buffer <;> simp [nowOpen, put]
        exact all _ (ok.1 rfl)
      · intro p
        cases buffer <;> simp only [nowKnown, nowOpen, put] <;> intro has <;> split at has <;> simp_all

/-- The same for a picture from before a jump: its buffer is opened too, as later records may
name it. -/
theorem old_card_is_known {d d' : Desk} {opened : Nat → Bool}
    (all : ∀ p, d.known p = true → opened p = true) {turn place time : Nat} {buffer : Buffer}
    (old : turn < d.turn) (heard : d.hear turn (.card place time buffer) = some d') :
    (∀ p, d'.known p = true → nowOpen opened place buffer p = true) ∧ d'.cardHeld = d.cardHeld := by
  simp only [Desk.hear, gt_iff_lt, Nat.lt_asymm old, Nat.ne_of_lt old, ite_false] at heard
  split at heard
  · cases heard
  · split at heard
    · cases heard
    · rename_i ok _
      cases heard
      simp only [not_or, not_and, Bool.not_eq_false] at ok
      refine ⟨fun p => ?_, rfl⟩
      cases buffer <;> simp only [nowKnown, nowOpen, put] <;> intro has <;> split at has <;> simp_all

/-- A record is of use when it is a piece or a picture of the current turn. -/
def ofUse (turn : Nat) : Nat × Word → Bool
  | (t, .piece ..) => decide (t = turn)
  | (t, .card ..) => decide (t = turn)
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
  | card place time buffer =>
    have other : t ≠ d.turn := by simpa [ofUse] using no
    simp only [Desk.hear, ite_eq_right other] at h
    split at h
    · cases h
    · split at h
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
