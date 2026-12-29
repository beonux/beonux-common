-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The filter for system calls answers every call as the table says

A model of `program` in `core/src/filter.rs` and of how the kernel runs it. The
filter is a list of steps; a comparison can skip some of those that follow. The
proofs hold for any table of refused calls and for every number a program can
pass, so they stay true when a call is added to a table. -/

namespace Lock

/-- What a step does. `yes` and `no` are the steps to skip after a comparison. -/
inductive Do where
  | load
  | equal (yes no : Nat)
  | atLeast (yes no : Nat)
  | hasBit (yes no : Nat)
  | answer

structure Step where
  what : Do
  value : Nat

/-- What the kernel tells the filter of one call. -/
structure Call where
  number : Nat
  arch : Nat
  first : Nat
  second : Nat

/-- The part of a call at this place of `struct seccomp_data`. -/
def Call.at (c : Call) (place : Nat) : Nat :=
  if place = 0 then c.number
  else if place = 4 then c.arch
  else if place = 16 then c.first
  else if place = 24 then c.second
  else 0

/-- Run the steps: skip some, hold one number. `none` when the list ends without an answer. -/
def run : List Step → Nat → Nat → Call → Option Nat
  | [], _, _, _ => none
  | _ :: rest, skip + 1, held, c => run rest skip held c
  | ⟨.load, v⟩ :: rest, 0, _, c => run rest 0 (c.at v) c
  | ⟨.equal yes no, v⟩ :: rest, 0, held, c => run rest (if held = v then yes else no) held c
  | ⟨.atLeast yes no, v⟩ :: rest, 0, held, c => run rest (if v ≤ held then yes else no) held c
  | ⟨.hasBit yes no, v⟩ :: rest, 0, held, c => run rest (if held &&& v = 0 then no else yes) held c
  | ⟨.answer, v⟩ :: _, 0, _, _ => some v

/-- One kind of processor. -/
structure Machine where
  arch : Nat
  secondSet : Option Nat
  clone : Nat
  ioctl : Nat
  refused : List Nat

def allow : Nat := 0x7fff0000
def kill : Nat := 0x80000000
def refuse : Nat := 0x00050001
def absent : Nat := 0x00050026
def clone3 : Nat := 435
def thread : Nat := 0x00010000
def pushes : Nat := 0x5412
def pastes : Nat := 0x541c

def twice (first : Option Nat) (rest : List Step) : List Step :=
  match first with
  | some first => ⟨.atLeast 0 1, first⟩ :: ⟨.answer, kill⟩ :: rest
  | none => rest

def table : List Nat → List Step → List Step
  | [], rest => rest
  | number :: more, rest => ⟨.equal 0 1, number⟩ :: ⟨.answer, refuse⟩ :: table more rest

def last (m : Machine) : List Step :=
  [⟨.equal 0 1, clone3⟩, ⟨.answer, absent⟩,
   ⟨.equal 0 4, m.clone⟩, ⟨.load, 16⟩, ⟨.hasBit 0 1, thread⟩, ⟨.answer, allow⟩, ⟨.answer, refuse⟩,
   ⟨.equal 0 4, m.ioctl⟩, ⟨.load, 24⟩, ⟨.equal 1 0, pushes⟩, ⟨.equal 0 1, pastes⟩, ⟨.answer, refuse⟩,
   ⟨.answer, allow⟩]

/-- `program` -/
def program (m : Machine) : List Step :=
  ⟨.load, 4⟩ :: ⟨.equal 1 0, m.arch⟩ :: ⟨.answer, kill⟩ :: ⟨.load, 0⟩ ::
    twice m.secondSet (table m.refused (last m))

/-- What a call that is in no table gets. -/
def expectedLast (m : Machine) (c : Call) : Nat :=
  if c.number = clone3 then absent
  else if c.number = m.clone then (if c.first &&& thread = 0 then refuse else allow)
  else if c.number = m.ioctl then (if c.second = pushes ∨ c.second = pastes then refuse else allow)
  else allow

/-- The answer a person would write down for a call. -/
def expected (m : Machine) (c : Call) : Nat :=
  if c.arch ≠ m.arch then kill
  else if ∃ first, m.secondSet = some first ∧ first ≤ c.number then kill
  else if c.number ∈ m.refused then refuse
  else expectedLast m c

theorem run_table (numbers : List Nat) (rest : List Step) (held : Nat) (c : Call) :
    run (table numbers rest) 0 held c = if held ∈ numbers then some refuse else run rest 0 held c := by
  induction numbers with
  | nil => simp [table]
  | cons number more ih =>
    by_cases same : held = number
    · simp [table, run, same]
    · simp [table, run, same, ih]

theorem run_last (m : Machine) (c : Call) : run (last m) 0 c.number c = some (expectedLast m c) := by
  unfold expectedLast
  by_cases a : c.number = clone3
  · simp [last, run, a]
  by_cases b : c.number = m.clone
  · by_cases t : c.first &&& thread = 0 <;> simp_all [last, run, Call.at]
  by_cases d : c.number = m.ioctl
  · by_cases p : c.second = pushes
    · simp_all [last, run, Call.at]
    by_cases q : c.second = pastes <;> simp_all [last, run, Call.at]
  simp [last, run, a, b, d]

/-- Every call gets the answer that is written down for it, and there always is one. -/
theorem every_call_is_answered (m : Machine) (c : Call) : run (program m) 0 0 c = some (expected m c) := by
  have rest := run_last m c
  unfold expected
  by_cases a : c.arch = m.arch
  · cases s : m.secondSet with
    | none =>
      by_cases r : c.number ∈ m.refused <;> simp [program, twice, run, run_table, Call.at, a, s, r, rest]
    | some first =>
      by_cases f : first ≤ c.number
      · simp [program, twice, run, Call.at, a, s, f]
      · by_cases r : c.number ∈ m.refused <;>
          simp [program, twice, run, run_table, Call.at, a, s, f, r, rest]
  · simp [program, run, Call.at, a]

/-- A call of the table never gets through, whatever it is told and on whatever processor. -/
theorem a_refused_call_never_passes (m : Machine) (c : Call) (h : c.number ∈ m.refused) :
    run (program m) 0 0 c = some kill ∨ run (program m) 0 0 c = some refuse := by
  rw [every_call_is_answered]
  unfold expected
  split
  · exact Or.inl rfl
  split
  · exact Or.inl rfl
  · exact Or.inr (by simp [h])

/-- `clone` that does not ask for a thread starts nothing. -/
theorem no_new_process (m : Machine) (c : Call) (h : c.number = m.clone) (t : c.first &&& thread = 0) :
    run (program m) 0 0 c ≠ some allow := by
  rw [every_call_is_answered]
  unfold expected expectedLast
  simp only [h, t, if_true]
  repeat' split
  all_goals decide

end Lock
