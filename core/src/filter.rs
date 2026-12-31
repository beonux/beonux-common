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
const MASK: u16 = 0x54;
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
/// Two orders of a terminal put words into it, as if a person had typed them.
const TYPING: &[u32] = &[0x5412, 0x541c];
/// The second byte of an order of `ioctl` says who made it.
const LETTER: u32 = 0xff00;
/// Only these may get orders: terminals and pipes (`T`), the graphics chip (`d`), its pictures
/// (`b`) and what tells that one is finished (`>`). So no file system gets any. One of their
/// orders makes a file that is open for reading unchangeable for ever.
const MAKERS: &[u32] = &[0x5400, 0x6400, 0x6200, 0x3e00];
/// All that `fcntl` may do: copy an open file, ask whether two are the same, read and set its
/// flags, the size of a pipe and the seals of a memory. No signals, locks, leases and watches.
const ON_FILES: &[u32] = &[0, 1, 2, 3, 4, 1027, 1030, 1031, 1032, 1033, 1034];
const WHOLE: u32 = u32::MAX;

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
        ("flock", 73),
        ("chmod", 90),
        ("fchmod", 91),
        ("chown", 92),
        ("fchown", 93),
        ("lchown", 94),
        ("ptrace", 101),
        ("syslog", 103),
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
        ("statmount", 457),
        ("listmount", 458),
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
        ("flock", 32),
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
        ("syslog", 116),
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
        ("statmount", 457),
        ("listmount", 458),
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

/// A call that may go on when the part `mask` of its second value is one of `allowed`, and the
/// whole of it none of `refused`.
fn only_orders(call: u32, refused: &[u32], mask: u32, allowed: &[u32]) -> Vec<Step> {
    let block = 2 * (refused.len() + allowed.len()) as u8 + 3;
    let each = |values: &[u32], said: u32| {
        let steps = values
            .iter()
            .flat_map(|&value| [step(EQUAL, 0, 1, value), step(ANSWER, 0, 0, said)]);
        steps.collect::<Vec<_>>()
    };
    let mut steps = vec![step(EQUAL, 0, block, call), step(LOAD, 0, 0, SECOND)];
    steps.extend(each(refused, REFUSE));
    steps.push(step(MASK, 0, 0, mask));
    steps.extend(each(allowed, ALLOW));
    steps.push(step(ANSWER, 0, 0, REFUSE));
    steps
}

/// The beginning: another processor or another set of calls ends the process, and a call that is newer than this list
/// is not there.
fn known_calls_only(machine: &Machine) -> Vec<Step> {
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
    steps
}

/// Threads and no processes, streams and no letters.
fn threads_and_streams(machine: &Machine) -> [Step; 14] {
    [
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
    ]
}

/// The whole filter for one kind of processor. `me` is the number of the process that it is
/// for, the only one that it may send a signal to.
#[must_use]
pub fn program(machine: &Machine, me: u32) -> Vec<Step> {
    let mut steps = known_calls_only(machine);
    for &(_, number) in machine.refused {
        steps.extend([step(EQUAL, 0, 1, number), step(ANSWER, 0, 0, REFUSE)]);
    }
    steps.extend(threads_and_streams(machine));
    steps.extend(only_with(machine.tgkill, me));
    for &(_, number) in machine.of_itself {
        steps.extend(only_with(number, 0));
    }
    steps.extend(only_orders(machine.fcntl, &[], WHOLE, ON_FILES));
    steps.extend(only_orders(machine.ioctl, TYPING, LETTER, MAKERS));
    steps.push(step(ANSWER, 0, 0, ALLOW));
    steps
}

#[cfg(test)]
mod tests;
