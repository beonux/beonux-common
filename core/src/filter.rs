// SPDX-License-Identifier: MIT OR Apache-2.0
//! The filter for system calls, as data.
//!
//! A process that reads a file of a stranger may not start a program, reach another
//! program or the network, or look into another process. The kernel runs the filter as a
//! list of small instructions, so this file only makes that list. Every jump goes one step
//! or over one block, so the list can be read from top to bottom.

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
    /// `ioctl`, which can also type into a terminal.
    pub ioctl: u32,
    /// The calls that are always refused, by name.
    pub refused: &'static [(&'static str, u32)],
}

/// `clone3` hides its flags from a filter. "Not there" makes the C library use `clone`.
pub const CLONE3: u32 = 435;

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
const TIOCSTI: u32 = 0x5412;
const TIOCLINUX: u32 = 0x541c;

/// 64-bit Intel and AMD.
pub const X86_64: Machine = Machine {
    arch: 0xc000_003e,
    second_set: Some(0x4000_0000),
    clone: 56,
    ioctl: 16,
    refused: &[
        ("socket", 41),
        ("connect", 42),
        ("bind", 49),
        ("fork", 57),
        ("vfork", 58),
        ("execve", 59),
        ("ptrace", 101),
        ("pivot_root", 155),
        ("chroot", 161),
        ("mount", 165),
        ("umount2", 166),
        ("init_module", 175),
        ("kexec_load", 246),
        ("add_key", 248),
        ("request_key", 249),
        ("keyctl", 250),
        ("unshare", 272),
        ("perf_event_open", 298),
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
        ("io_uring_setup", 425),
        ("open_tree", 428),
        ("move_mount", 429),
        ("fsopen", 430),
        ("fsmount", 432),
        ("fspick", 433),
        ("pidfd_open", 434),
        ("pidfd_getfd", 438),
        ("mount_setattr", 442),
    ],
};

/// 64-bit Arm.
pub const AARCH64: Machine = Machine {
    arch: 0xc000_00b7,
    second_set: None,
    clone: 220,
    ioctl: 29,
    refused: &[
        ("umount2", 39),
        ("mount", 40),
        ("pivot_root", 41),
        ("chroot", 51),
        ("unshare", 97),
        ("kexec_load", 104),
        ("init_module", 105),
        ("ptrace", 117),
        ("socket", 198),
        ("bind", 200),
        ("connect", 203),
        ("add_key", 217),
        ("request_key", 218),
        ("keyctl", 219),
        ("execve", 221),
        ("perf_event_open", 241),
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
        ("io_uring_setup", 425),
        ("open_tree", 428),
        ("move_mount", 429),
        ("fsopen", 430),
        ("fsmount", 432),
        ("fspick", 433),
        ("pidfd_open", 434),
        ("pidfd_getfd", 438),
        ("mount_setattr", 442),
    ],
};

const fn step(code: u16, yes: u8, no: u8, value: u32) -> Step {
    Step { code, yes, no, value }
}

/// The whole filter for one kind of processor.
#[must_use]
pub fn program(machine: &Machine) -> Vec<Step> {
    let mut steps = vec![
        step(LOAD, 0, 0, ARCH),
        step(EQUAL, 1, 0, machine.arch),
        step(ANSWER, 0, 0, KILL),
        step(LOAD, 0, 0, CALL),
    ];
    if let Some(first) = machine.second_set {
        steps.extend([step(AT_LEAST, 0, 1, first), step(ANSWER, 0, 0, KILL)]);
    }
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
        // Two orders of a terminal put words into it, as if a person had typed them.
        step(EQUAL, 0, 4, machine.ioctl),
        step(LOAD, 0, 0, SECOND),
        step(EQUAL, 1, 0, TIOCSTI),
        step(EQUAL, 0, 1, TIOCLINUX),
        step(ANSWER, 0, 0, REFUSE),
        step(ANSWER, 0, 0, ALLOW),
    ]);
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run the filter as the kernel does, for a call with its first two values.
    fn answer(machine: &Machine, arch: u32, call: u32, first: u32, second: u32) -> u32 {
        let steps = program(machine);
        let (mut at, mut held) = (0, 0);
        loop {
            let now = steps[at];
            let holds = match now.code {
                LOAD => {
                    held = match now.value {
                        CALL => call,
                        ARCH => arch,
                        FIRST => first,
                        SECOND => second,
                        other => panic!("loads {other}"),
                    };
                    false
                }
                EQUAL => held == now.value,
                AT_LEAST => held >= now.value,
                HAS_BIT => held & now.value != 0,
                ANSWER => return now.value,
                other => panic!("no such step {other}"),
            };
            at += 1 + usize::from(if holds { now.yes } else { now.no });
        }
    }

    #[test]
    fn every_number_gets_the_answer_of_the_table() {
        for machine in [&X86_64, &AARCH64] {
            for call in 0..2048 {
                let refused = machine.refused.iter().any(|&(_, number)| number == call);
                let expected = match call {
                    CLONE3 => ABSENT,
                    _ if refused || call == machine.clone => REFUSE,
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
    fn nothing_types_into_a_terminal() {
        for machine in [&X86_64, &AARCH64] {
            let ioctl = |order| answer(machine, machine.arch, machine.ioctl, 0, order);
            assert_eq!(ioctl(TIOCSTI), REFUSE);
            assert_eq!(ioctl(TIOCLINUX), REFUSE);
            assert_eq!(ioctl(0x5413), ALLOW);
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
        }
        let mut intel = names(&X86_64);
        intel.retain(|name| !["fork", "vfork"].contains(name)); // Arm has only clone
        assert_eq!(intel, names(&AARCH64));
    }
}
