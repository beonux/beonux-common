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
  | mask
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
  | ⟨.mask, v⟩ :: rest, 0, held, c => run rest 0 (held &&& v) c
  | ⟨.answer, v⟩ :: _, 0, _, _ => some v

/-- One kind of processor. -/
structure Machine where
  arch : Nat
  secondSet : Option Nat
  clone : Nat
  socketpair : Nat
  tgkill : Nat
  ofItself : List Nat
  fcntl : Nat
  ioctl : Nat
  refused : List Nat

def allow : Nat := 0x7fff0000
def kill : Nat := 0x80000000
def refuse : Nat := 0x00050001
def absent : Nat := 0x00050026
def clone3 : Nat := 435
def thread : Nat := 0x00010000
def newer : Nat := 463
def letters : Nat := 2
def typing : List Nat := [0x5412, 0x541c]
def letter : Nat := 0xff00
def makers : List Nat := [0x5400, 0x6400, 0x6200, 0x3e00]
def onFiles : List Nat := [0, 1, 2, 3, 4, 1027, 1030, 1031, 1032, 1033, 1034]
def whole : Nat := 0xffffffff

def twice (first : Option Nat) (rest : List Step) : List Step :=
  match first with
  | some first => ⟨.atLeast 0 1, first⟩ :: ⟨.answer, kill⟩ :: rest
  | none => rest

/-- Each of these numbers gets the answer `said`. -/
def each (said : Nat) : List Nat → List Step → List Step
  | [], rest => rest
  | number :: more, rest => ⟨.equal 0 1, number⟩ :: ⟨.answer, said⟩ :: each said more rest

def table : List Nat → List Step → List Step := each refuse

/-- `only_with` -/
def onlyWith (call right : Nat) (rest : List Step) : List Step :=
  ⟨.equal 0 4, call⟩ :: ⟨.load, 16⟩ :: ⟨.equal 0 1, right⟩ :: ⟨.answer, allow⟩ :: ⟨.answer, refuse⟩ :: rest

def ofItself : List Nat → List Step → List Step
  | [], rest => rest
  | number :: more, rest => onlyWith number 0 (ofItself more rest)

/-- `only_orders` -/
def onlyOrders (call : Nat) (refused : List Nat) (mask : Nat) (allowed : List Nat) (rest : List Step) :
    List Step :=
  ⟨.equal 0 (2 * (refused.length + allowed.length) + 3), call⟩ :: ⟨.load, 24⟩ ::
    each refuse refused (⟨.mask, mask⟩ :: each allow allowed (⟨.answer, refuse⟩ :: rest))

def onlyThread (clone : Nat) (rest : List Step) : List Step :=
  ⟨.equal 0 4, clone⟩ :: ⟨.load, 16⟩ :: ⟨.hasBit 0 1, thread⟩ :: ⟨.answer, allow⟩ :: ⟨.answer, refuse⟩ :: rest

def onlyStream (socketpair : Nat) (rest : List Step) : List Step :=
  ⟨.equal 0 6, socketpair⟩ :: ⟨.load, 24⟩ :: ⟨.hasBit 3 0, letters⟩ :: ⟨.load, 16⟩ :: ⟨.equal 0 1, 1⟩ ::
    ⟨.answer, allow⟩ :: ⟨.answer, refuse⟩ :: rest

def last (m : Machine) (me : Nat) : List Step :=
  ⟨.equal 0 1, clone3⟩ :: ⟨.answer, absent⟩ ::
    onlyThread m.clone (onlyStream m.socketpair (onlyWith m.tgkill me (ofItself m.ofItself
      (onlyOrders m.fcntl [] whole onFiles (onlyOrders m.ioctl typing letter makers [⟨.answer, allow⟩])))))

/-- `program` -/
def program (m : Machine) (me : Nat) : List Step :=
  ⟨.load, 4⟩ :: ⟨.equal 1 0, m.arch⟩ :: ⟨.answer, kill⟩ :: ⟨.load, 0⟩ ::
    twice m.secondSet (⟨.atLeast 0 1, newer⟩ :: ⟨.answer, absent⟩ :: table m.refused (last m me))

/-- What a call that is in no table gets. -/
def expectedLast (m : Machine) (me : Nat) (c : Call) : Nat :=
  if c.number = clone3 then absent
  else if c.number = m.clone then (if c.first &&& thread = 0 then refuse else allow)
  else if c.number = m.socketpair then (if c.second &&& letters = 0 ∧ c.first = 1 then allow else refuse)
  else if c.number = m.tgkill then (if c.first = me then allow else refuse)
  else if c.number ∈ m.ofItself then (if c.first = 0 then allow else refuse)
  else if c.number = m.fcntl then (if c.second &&& whole ∈ onFiles then allow else refuse)
  else if c.number = m.ioctl then (if c.second ∉ typing ∧ c.second &&& letter ∈ makers then allow else refuse)
  else allow

/-- The answer a person would write down for a call. -/
def expected (m : Machine) (me : Nat) (c : Call) : Nat :=
  if c.arch ≠ m.arch then kill
  else if ∃ first, m.secondSet = some first ∧ first ≤ c.number then kill
  else if newer ≤ c.number then absent
  else if c.number ∈ m.refused then refuse
  else expectedLast m me c

theorem run_each (said : Nat) (numbers : List Nat) (rest : List Step) (held : Nat) (c : Call) :
    run (each said numbers rest) 0 held c = if held ∈ numbers then some said else run rest 0 held c := by
  induction numbers with
  | nil => simp [each]
  | cons number more ih =>
    by_cases same : held = number
    · simp [each, run, same]
    · simp [each, run, same, ih]

theorem run_table (numbers : List Nat) (rest : List Step) (held : Nat) (c : Call) :
    run (table numbers rest) 0 held c = if held ∈ numbers then some refuse else run rest 0 held c :=
  run_each refuse numbers rest held c

/-- A jump over a whole table ends right behind it. -/
theorem skip_each (said : Nat) (numbers : List Nat) (rest : List Step) (more held : Nat) (c : Call) :
    run (each said numbers rest) (2 * numbers.length + more) held c = run rest more held c := by
  induction numbers with
  | nil => simp [each]
  | cons number others ih =>
    have two : 2 * (number :: others).length + more = (2 * others.length + more) + 1 + 1 := by
      simp only [List.length_cons]; omega
    rw [two]
    simpa [each, run] using ih

theorem run_only_with (call right : Nat) (rest : List Step) (c : Call) :
    run (onlyWith call right rest) 0 c.number c =
      if c.number = call then some (if c.first = right then allow else refuse) else run rest 0 c.number c := by
  by_cases a : c.number = call <;> by_cases b : c.first = right <;> simp_all [onlyWith, run, Call.at]

theorem run_of_itself (numbers : List Nat) (rest : List Step) (c : Call) :
    run (ofItself numbers rest) 0 c.number c =
      if c.number ∈ numbers then some (if c.first = 0 then allow else refuse) else run rest 0 c.number c := by
  induction numbers with
  | nil => simp [ofItself]
  | cons number more ih =>
    rw [ofItself, run_only_with, ih]
    by_cases same : c.number = number <;> simp [same]

theorem run_only_orders (call : Nat) (refused : List Nat) (mask : Nat) (allowed : List Nat)
    (rest : List Step) (c : Call) :
    run (onlyOrders call refused mask allowed rest) 0 c.number c =
      if c.number = call then
        some (if c.second ∉ refused ∧ c.second &&& mask ∈ allowed then allow else refuse)
      else run rest 0 c.number c := by
  by_cases a : c.number = call
  · by_cases b : c.second ∈ refused <;> by_cases d : c.second &&& mask ∈ allowed <;>
      simp [onlyOrders, run, run_each, Call.at, a, b, d]
  · have first := skip_each refuse refused (⟨.mask, mask⟩ :: each allow allowed (⟨.answer, refuse⟩ :: rest))
      (2 * allowed.length + 2) c.number c
    have second := skip_each allow allowed (⟨.answer, refuse⟩ :: rest) 1 c.number c
    have sum : 2 * (refused.length + allowed.length) + 3 =
        (2 * refused.length + (2 * allowed.length + 2)) + 1 := by omega
    simp only [onlyOrders, run, a, ite_false, sum]
    rw [first]
    simpa [run] using second

theorem run_only_thread (clone : Nat) (rest : List Step) (c : Call) :
    run (onlyThread clone rest) 0 c.number c =
      if c.number = clone then some (if c.first &&& thread = 0 then refuse else allow)
      else run rest 0 c.number c := by
  by_cases a : c.number = clone <;> by_cases b : c.first &&& thread = 0 <;>
    simp_all [onlyThread, run, Call.at]

theorem run_only_stream (socketpair : Nat) (rest : List Step) (c : Call) :
    run (onlyStream socketpair rest) 0 c.number c =
      if c.number = socketpair then some (if c.second &&& letters = 0 ∧ c.first = 1 then allow else refuse)
      else run rest 0 c.number c := by
  by_cases a : c.number = socketpair <;> by_cases b : c.second &&& letters = 0 <;>
    by_cases d : c.first = 1 <;> simp_all [onlyStream, run, Call.at]

theorem run_last (m : Machine) (me : Nat) (c : Call) :
    run (last m me) 0 c.number c = some (expectedLast m me c) := by
  unfold expectedLast
  by_cases a : c.number = clone3
  · simp [last, run, a]
  simp only [last, run, a, ite_false]
  rw [run_only_thread, run_only_stream, run_only_with, run_of_itself, run_only_orders, run_only_orders]
  simp only [run, List.not_mem_nil, not_false_eq_true, true_and]
  repeat' split
  all_goals first | rfl | contradiction

/-- Every call gets the answer that is written down for it, and there always is one. -/
theorem every_call_is_answered (m : Machine) (me : Nat) (c : Call) :
    run (program m me) 0 0 c = some (expected m me c) := by
  have rest := run_last m me c
  unfold expected
  by_cases a : c.arch = m.arch
  · by_cases n : newer ≤ c.number
    · cases s : m.secondSet with
      | none => simp [program, twice, run, Call.at, a, s, n]
      | some first => by_cases f : first ≤ c.number <;> simp [program, twice, run, Call.at, a, s, f, n]
    · cases s : m.secondSet with
      | none =>
        by_cases r : c.number ∈ m.refused <;>
          simp [program, twice, run, run_table, Call.at, a, s, n, r, rest]
      | some first =>
        by_cases f : first ≤ c.number
        · simp [program, twice, run, Call.at, a, s, f]
        · by_cases r : c.number ∈ m.refused <;>
            simp [program, twice, run, run_table, Call.at, a, s, f, n, r, rest]
  · simp [program, run, Call.at, a]

/-- A call of the table never gets through, whatever it is told and on whatever processor. -/
theorem a_refused_call_never_passes (m : Machine) (me : Nat) (c : Call) (h : c.number ∈ m.refused) :
    run (program m me) 0 0 c ≠ some allow := by
  rw [every_call_is_answered]
  unfold expected
  simp only [h, ite_true]
  repeat' split
  all_goals decide

/-- Nor does a call that Linux added after the last one that was looked at. -/
theorem a_newer_call_never_passes (m : Machine) (me : Nat) (c : Call) (h : newer ≤ c.number) :
    run (program m me) 0 0 c ≠ some allow := by
  rw [every_call_is_answered]
  unfold expected
  simp only [h, ite_true]
  repeat' split
  all_goals decide

/-- `clone` that does not ask for a thread starts nothing. -/
theorem no_new_process (m : Machine) (me : Nat) (c : Call) (h : c.number = m.clone)
    (t : c.first &&& thread = 0) : run (program m me) 0 0 c ≠ some allow := by
  rw [every_call_is_answered]
  unfold expected expectedLast
  simp only [h, t, ite_true]
  repeat' split
  all_goals decide

/-- No socket is made that sends letters to any address. -/
theorem no_letters (m : Machine) (me : Nat) (c : Call) (h : c.number = m.socketpair)
    (other : m.socketpair ≠ m.clone) (t : c.second &&& letters ≠ 0) :
    run (program m me) 0 0 c ≠ some allow := by
  rw [every_call_is_answered]
  unfold expected expectedLast
  simp only [h, t, other, false_and, ite_false, ite_true]
  repeat' split
  all_goals decide

/-- Nobody but the makers of the list gets an order, so no file system does. -/
theorem no_order_to_a_file_system (m : Machine) (me : Nat) (c : Call) (h : c.number = m.ioctl)
    (other : m.ioctl ∉ [m.clone, m.socketpair, m.tgkill, m.fcntl] ++ m.ofItself)
    (t : c.second &&& letter ∉ makers) : run (program m me) 0 0 c ≠ some allow := by
  simp only [List.mem_append, List.mem_cons, List.not_mem_nil, or_false, not_or] at other
  obtain ⟨⟨a, b, d, e⟩, f⟩ := other
  rw [every_call_is_answered]
  unfold expected expectedLast
  simp only [h, t, a, b, d, e, f, and_false, ite_false, ite_true]
  repeat' split
  all_goals decide

/-- No signal goes to another process. -/
theorem no_signal_to_another (m : Machine) (me : Nat) (c : Call) (h : c.number = m.tgkill)
    (clone : m.tgkill ≠ m.clone) (pair : m.tgkill ≠ m.socketpair) (t : c.first ≠ me) :
    run (program m me) 0 0 c ≠ some allow := by
  rw [every_call_is_answered]
  unfold expected expectedLast
  simp only [h, t, clone, pair, ite_false, ite_true]
  repeat' split
  all_goals decide

end Lock
