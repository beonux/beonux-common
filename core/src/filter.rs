// SPDX-License-Identifier: MIT OR Apache-2.0
//! The filter for system calls, as data.
//!
//! A process that reads a file of a stranger may not start a program, reach another
//! program or the network, or look into another process. It may not change who can read a
//! file either, or its owner, times and notes: Landlock holds back what is in a file, not
//! these. The kernel runs the filter as a list of small instructions, so this file only
//! makes that list. Every jump goes one step or over one block, so the list can be read from
//! top to bottom.

/// One instruction, in the form the kernel takes (`struct sock_filter`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// What to do.
    pub code: u16,
    /// Steps to skip when a comparison holds.
    pub yes: u8,
    /// Steps to skip when it does not.
    pub no: u8,
    /// The number the instruction works with.
    pub value: u32,
}

/// The numbers of one kind of processor.
#[derive(Debug)]
pub struct Machine {
    /// How the kernel names it (`AUDIT_ARCH_*`).
    pub arch: u32,
    /// The first number of a second set of calls that must not be a way around, if there is one.
    pub second_set: Option<u32>,
    /// `clone`, which starts threads and also processes.
    pub clone: u32,
    /// `socketpair`, which makes streams and also letters that go to any address.
    pub socketpair: u32,
    /// `tgkill`, which a program uses to end itself and can also use to end another.
    pub tgkill: u32,
    /// Calls that name a process first, where zero means the one that calls.
    pub of_itself: &'static [(&'static str, u32)],
    /// `fcntl`, which can also have a signal sent to another program.
    pub fcntl: u32,
    /// `ioctl`, which can also type into a terminal.
    pub ioctl: u32,
    /// The calls that are always refused, by name.
    pub refused: &'static [(&'static str, u32)],
}

/// `clone3` hides its flags from a filter. "Not there" makes the C library use `clone`.
pub const CLONE3: u32 = 435;

/// This call and all later ones are "not there". Linux adds calls at the end, and one that
/// nobody has looked at may be a way around: 463 is a new way to write a note on a file. The C
/// library does without them, as on an older Linux.
pub const NEWER: u32 = 463;

/// Let the call through.
pub const ALLOW: u32 = 0x7fff_0000;
/// Stop the whole process.
pub const KILL: u32 = 0x8000_0000;
/// Answer "not permitted" (`EPERM`).
pub const REFUSE: u32 = 0x0005_0001;
/// Answer "no such call" (`ENOSYS`).
pub const ABSENT: u32 = 0x0005_0026;

const LOAD: u16 = 0x20;
const EQUAL: u16 = 0x15;
const AT_LEAST: u16 = 0x35;
const HAS_BIT: u16 = 0x45;
const ANSWER: u16 = 0x06;

// Where the kernel puts the parts of a call (`struct seccomp_data`), low halves first.
const CALL: u32 = 0;
const ARCH: u32 = 4;
const FIRST: u32 = 16;
const SECOND: u32 = 24;

const CLONE_THREAD: u32 = 0x0001_0000;
const THIS_COMPUTER: u32 = 1;
/// The kinds of sockets that send letters have this bit, and streams do not.
const LETTERS: u32 = 2;
/// Two orders of a terminal put words into it, as if a person had typed them. Two of a socket
/// say who gets its signals. Two of a file change its marks.
const ORDERS: &[u32] = &[0x5412, 0x541c, 0x8901, 0x8902, 0x4008_6602, 0x401c_5820];
/// Who gets the signals of an open file, and which signal (`F_SETOWN`, `F_SETSIG`, `F_SETOWN_EX`).
const SIGNALS: &[u32] = &[8, 10, 15];

/// 64-bit Intel and AMD.
pub const X86_64: Machine = Machine {
    arch: 0xc000_003e,
    second_set: Some(0x4000_0000),
    clone: 56,
    socketpair: 53,
    tgkill: 234,
    of_itself: &[
        ("sched_setparam", 142),
        ("sched_setscheduler", 144),
        ("sched_setaffinity", 203),
        ("prlimit64", 302),
        ("sched_setattr", 314),
    ],
    fcntl: 72,
    ioctl: 16,
    refused: &[
        ("shmget", 29),
        ("shmat", 30),
        ("shmctl", 31),
        ("socket", 41),
        ("connect", 42),
        ("bind", 49),
        ("fork", 57),
        ("vfork", 58),
        ("execve", 59),
        ("kill", 62),
        ("semget", 64),
        ("semop", 65),
        ("semctl", 66),
        ("msgget", 68),
        ("msgsnd", 69),
        ("msgrcv", 70),
        ("msgctl", 71),
        ("chmod", 90),
        ("fchmod", 91),
        ("chown", 92),
        ("fchown", 93),
        ("lchown", 94),
        ("ptrace", 101),
        ("rt_sigqueueinfo", 129),
        ("utime", 132),
        ("setpriority", 141),
        ("pivot_root", 155),
        ("chroot", 161),
        ("mount", 165),
        ("umount2", 166),
        ("init_module", 175),
        ("setxattr", 188),
        ("lsetxattr", 189),
        ("fsetxattr", 190),
        ("getxattr", 191),
        ("lgetxattr", 192),
        ("listxattr", 194),
        ("llistxattr", 195),
        ("removexattr", 197),
        ("lremovexattr", 198),
        ("fremovexattr", 199),
        ("tkill", 200),
        ("semtimedop", 220),
        ("utimes", 235),
        ("mq_open", 240),
        ("mq_unlink", 241),
        ("kexec_load", 246),
        ("add_key", 248),
        ("request_key", 249),
        ("keyctl", 250),
        ("ioprio_set", 251),
        ("inotify_add_watch", 254),
        ("migrate_pages", 256),
        ("fchownat", 260),
        ("futimesat", 261),
        ("fchmodat", 268),
        ("unshare", 272),
        ("move_pages", 279),
        ("utimensat", 280),
        ("rt_tgsigqueueinfo", 297),
        ("perf_event_open", 298),
        ("fanotify_init", 300),
        ("open_by_handle_at", 304),
        ("setns", 308),
        ("process_vm_readv", 310),
        ("process_vm_writev", 311),
        ("kcmp", 312),
        ("finit_module", 313),
        ("kexec_file_load", 320),
        ("bpf", 321),
        ("execveat", 322),
        ("userfaultfd", 323),
        ("pidfd_send_signal", 424),
        ("io_uring_setup", 425),
        ("open_tree", 428),
        ("move_mount", 429),
        ("fsopen", 430),
        ("fsmount", 432),
        ("fspick", 433),
        ("pidfd_open", 434),
        ("pidfd_getfd", 438),
        ("process_madvise", 440),
        ("mount_setattr", 442),
        ("fchmodat2", 452),
    ],
};

/// 64-bit Arm.
pub const AARCH64: Machine = Machine {
    arch: 0xc000_00b7,
    second_set: None,
    clone: 220,
    socketpair: 199,
    tgkill: 131,
    of_itself: &[
        ("sched_setparam", 118),
        ("sched_setscheduler", 119),
        ("sched_setaffinity", 122),
        ("prlimit64", 261),
        ("sched_setattr", 274),
    ],
    fcntl: 25,
    ioctl: 29,
    refused: &[
        ("setxattr", 5),
        ("lsetxattr", 6),
        ("fsetxattr", 7),
        ("getxattr", 8),
        ("lgetxattr", 9),
        ("listxattr", 11),
        ("llistxattr", 12),
        ("removexattr", 14),
        ("lremovexattr", 15),
        ("fremovexattr", 16),
        ("inotify_add_watch", 27),
        ("ioprio_set", 30),
        ("umount2", 39),
        ("mount", 40),
        ("pivot_root", 41),
        ("chroot", 51),
        ("fchmod", 52),
        ("fchmodat", 53),
        ("fchownat", 54),
        ("fchown", 55),
        ("utimensat", 88),
        ("unshare", 97),
        ("kexec_load", 104),
        ("init_module", 105),
        ("ptrace", 117),
        ("kill", 129),
        ("tkill", 130),
        ("rt_sigqueueinfo", 138),
        ("setpriority", 140),
        ("mq_open", 180),
        ("mq_unlink", 181),
        ("msgget", 186),
        ("msgctl", 187),
        ("msgrcv", 188),
        ("msgsnd", 189),
        ("semget", 190),
        ("semctl", 191),
        ("semtimedop", 192),
        ("semop", 193),
        ("shmget", 194),
        ("shmctl", 195),
        ("shmat", 196),
        ("socket", 198),
        ("bind", 200),
        ("connect", 203),
        ("add_key", 217),
        ("request_key", 218),
        ("keyctl", 219),
        ("execve", 221),
        ("migrate_pages", 238),
        ("move_pages", 239),
        ("rt_tgsigqueueinfo", 240),
        ("perf_event_open", 241),
        ("fanotify_init", 262),
        ("open_by_handle_at", 265),
        ("setns", 268),
        ("process_vm_readv", 270),
        ("process_vm_writev", 271),
        ("kcmp", 272),
        ("finit_module", 273),
        ("bpf", 280),
        ("execveat", 281),
        ("userfaultfd", 282),
        ("kexec_file_load", 294),
        ("pidfd_send_signal", 424),
        ("io_uring_setup", 425),
        ("open_tree", 428),
        ("move_mount", 429),
        ("fsopen", 430),
        ("fsmount", 432),
        ("fspick", 433),
        ("pidfd_open", 434),
        ("pidfd_getfd", 438),
        ("process_madvise", 440),
        ("mount_setattr", 442),
        ("fchmodat2", 452),
    ],
};

const fn step(code: u16, yes: u8, no: u8, value: u32) -> Step {
    Step { code, yes, no, value }
}

/// A call that may go on when its first value is `right`, and is refused otherwise.
fn only_with(call: u32, right: u32) -> [Step; 5] {
    [
        step(EQUAL, 0, 4, call),
        step(LOAD, 0, 0, FIRST),
        step(EQUAL, 0, 1, right),
        step(ANSWER, 0, 0, ALLOW),
        step(ANSWER, 0, 0, REFUSE),
    ]
}

/// A call that may go on unless its second value is one of `orders`.
fn all_but(call: u32, orders: &[u32]) -> Vec<Step> {
    let block = 2 * orders.len() as u8 + 2;
    let mut steps = vec![step(EQUAL, 0, block, call), step(LOAD, 0, 0, SECOND)];
    for &order in orders {
        steps.extend([step(EQUAL, 0, 1, order), step(ANSWER, 0, 0, REFUSE)]);
    }
    steps.push(step(ANSWER, 0, 0, ALLOW));
    steps
}

/// The whole filter for one kind of processor. `me` is the number of the process that it is
/// for, the only one that it may send a signal to.
#[must_use]
pub fn program(machine: &Machine, me: u32) -> Vec<Step> {
    let mut steps = vec![
        step(LOAD, 0, 0, ARCH),
        step(EQUAL, 1, 0, machine.arch),
        step(ANSWER, 0, 0, KILL),
        step(LOAD, 0, 0, CALL),
    ];
    if let Some(first) = machine.second_set {
        steps.extend([step(AT_LEAST, 0, 1, first), step(ANSWER, 0, 0, KILL)]);
    }
    steps.extend([step(AT_LEAST, 0, 1, NEWER), step(ANSWER, 0, 0, ABSENT)]);
    for &(_, number) in machine.refused {
        steps.extend([step(EQUAL, 0, 1, number), step(ANSWER, 0, 0, REFUSE)]);
    }
    steps.extend([
        step(EQUAL, 0, 1, CLONE3),
        step(ANSWER, 0, 0, ABSENT),
        // A new thread is fine, a new process is not.
        step(EQUAL, 0, 4, machine.clone),
        step(LOAD, 0, 0, FIRST),
        step(HAS_BIT, 0, 1, CLONE_THREAD),
        step(ANSWER, 0, 0, ALLOW),
        step(ANSWER, 0, 0, REFUSE),
        // A stream has two ends. A letter can go to any program of the person.
        step(EQUAL, 0, 6, machine.socketpair),
        step(LOAD, 0, 0, SECOND),
        step(HAS_BIT, 3, 0, LETTERS),
        step(LOAD, 0, 0, FIRST),
        step(EQUAL, 0, 1, THIS_COMPUTER),
        step(ANSWER, 0, 0, ALLOW),
        step(ANSWER, 0, 0, REFUSE),
    ]);
    steps.extend(only_with(machine.tgkill, me));
    for &(_, number) in machine.of_itself {
        steps.extend(only_with(number, 0));
    }
    steps.extend(all_but(machine.fcntl, SIGNALS));
    steps.extend(all_but(machine.ioctl, ORDERS));
    steps.push(step(ANSWER, 0, 0, ALLOW));
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: u32 = 4711;

    /// Run the filter as the kernel does, for a call with its first two values.
    fn answer(machine: &Machine, arch: u32, call: u32, first: u32, second: u32) -> u32 {
        let steps = program(machine, ME);
        let (mut at, mut held) = (0, 0);
        loop {
            let now = steps[at];
            let holds = match now.code {
                LOAD => {
                    let parts = [(CALL, call), (ARCH, arch), (FIRST, first), (SECOND, second)];
                    held = parts.iter().find(|part| part.0 == now.value).expect("a known part").1;
                    false
                }
                EQUAL => held == now.value,
                AT_LEAST => held >= now.value,
                HAS_BIT => held & now.value != 0,
                code => {
                    assert_eq!(code, ANSWER);
                    return now.value;
                }
            };
            at += 1 + usize::from(if holds { now.yes } else { now.no });
        }
    }

    #[test]
    fn every_number_gets_the_answer_of_the_table() {
        for machine in [&X86_64, &AARCH64] {
            let asked = [machine.clone, machine.socketpair, machine.tgkill];
            for call in 0..2048 {
                let refused = machine.refused.iter().any(|&(_, number)| number == call);
                let expected = match call {
                    CLONE3 | NEWER.. => ABSENT,
                    _ if refused || asked.contains(&call) => REFUSE,
                    _ => ALLOW,
                };
                assert_eq!(answer(machine, machine.arch, call, 0, 0), expected, "{call}");
            }
        }
    }

    #[test]
    fn a_thread_may_start_and_a_process_may_not() {
        for machine in [&X86_64, &AARCH64] {
            let clone = |flags| answer(machine, machine.arch, machine.clone, flags, 0);
            assert_eq!(clone(0x003d_0f00), ALLOW); // what the C library asks for a thread
            assert_eq!(clone(0x0120_0011), REFUSE); // and for a process
        }
    }

    #[test]
    fn a_stream_may_be_made_and_a_socket_for_letters_may_not() {
        for machine in [&X86_64, &AARCH64] {
            let pair = |family, kind| answer(machine, machine.arch, machine.socketpair, family, kind);
            for flags in [0, 0x800, 0x8_0000, 0x8_0800] {
                assert_eq!(pair(1, 1 | flags), ALLOW, "a stream");
                assert_eq!(pair(1, 5 | flags), ALLOW, "a stream of records");
                assert_eq!(pair(1, 2 | flags), REFUSE, "letters");
                assert_eq!(pair(1, 3 | flags), REFUSE, "raw, which Linux makes to letters");
                assert_eq!(pair(30, 1 | flags), REFUSE, "another family");
            }
        }
    }

    #[test]
    fn a_process_ends_and_limits_only_itself() {
        for machine in [&X86_64, &AARCH64] {
            let told = |call, process| answer(machine, machine.arch, call, process, 0);
            assert_eq!(told(machine.tgkill, ME), ALLOW);
            for other in [0, 1, ME + 1, u32::MAX] {
                assert_eq!(told(machine.tgkill, other), REFUSE);
            }
            for &(name, call) in machine.of_itself {
                assert_eq!(told(call, 0), ALLOW, "{name}");
                assert_eq!(told(call, ME + 1), REFUSE, "{name}");
            }
        }
    }

    #[test]
    fn nothing_types_into_a_terminal_or_has_signals_sent() {
        for machine in [&X86_64, &AARCH64] {
            let ioctl = |order| answer(machine, machine.arch, machine.ioctl, 0, order);
            let fcntl = |order| answer(machine, machine.arch, machine.fcntl, 0, order);
            assert!(ORDERS.iter().all(|&order| ioctl(order) == REFUSE));
            assert!(SIGNALS.iter().all(|&order| fcntl(order) == REFUSE));
            assert_eq!(ioctl(0x5413), ALLOW);
            assert_eq!(ioctl(8), ALLOW, "an order of the other call");
            assert_eq!(fcntl(0x5412), ALLOW, "and the other way round");
            assert_eq!(fcntl(1030), ALLOW, "a copy of an open file");
        }
    }

    #[test]
    fn another_set_of_calls_is_no_way_around() {
        assert_eq!(answer(&X86_64, AARCH64.arch, 0, 0, 0), KILL);
        assert_eq!(answer(&X86_64, 0x4000_0003, 0, 0, 0), KILL); // 32-bit
        assert_eq!(answer(&X86_64, X86_64.arch, 0x4000_0000 + 59, 0, 0), KILL);
    }

    #[test]
    fn no_call_is_listed_twice_and_both_lists_say_the_same() {
        let names = |machine: &Machine| {
            let mut names: Vec<_> = machine.refused.iter().map(|&(name, _)| name).collect();
            names.sort_unstable();
            names
        };
        for machine in [&X86_64, &AARCH64] {
            assert!(machine.refused.windows(2).all(|two| two[0].1 < two[1].1));
            assert!(machine.of_itself.windows(2).all(|two| two[0].1 < two[1].1));
        }
        // Arm has only the newer form of these.
        const OLD: [&str; 8] = [
            "fork",
            "vfork",
            "chmod",
            "chown",
            "lchown",
            "utime",
            "utimes",
            "futimesat",
        ];
        let mut intel = names(&X86_64);
        intel.retain(|name| !OLD.contains(name));
        assert_eq!(intel, names(&AARCH64));
    }
}
