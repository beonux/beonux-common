// SPDX-License-Identifier: MIT OR Apache-2.0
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
            MASK => {
                held &= now.value;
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
        let asked = [machine.clone, machine.socketpair, machine.tgkill, machine.ioctl];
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
fn only_the_graphics_chip_and_a_terminal_get_orders() {
    for machine in [&X86_64, &AARCH64] {
        let ioctl = |order| answer(machine, machine.arch, machine.ioctl, 0, order);
        for letter in 0..=0xff_u32 {
            let expected = if [0x54, 0x64, 0x62, 0x3e].contains(&letter) {
                ALLOW
            } else {
                REFUSE
            };
            for rest in [0, 0x01, 0x4004_0001, 0xc0ff_00ff] {
                assert_eq!(ioctl(rest | letter << 8), expected, "{letter:#x} {rest:#x}");
            }
        }
        for typing in [0x5412, 0x541c] {
            assert_eq!(ioctl(typing), REFUSE);
        }
        // Never to be changed again, marks of a file, a part of Btrfs, marks on FAT.
        for order in [0x4080_6685, 0x4008_6602, 0x401c_5820, 0x5000_940e, 0x4004_7211] {
            assert_eq!(ioctl(order), REFUSE, "{order:#x}");
        }
    }
}

#[test]
fn an_open_file_can_be_copied_but_not_locked_or_watched() {
    for machine in [&X86_64, &AARCH64] {
        let fcntl = |order| answer(machine, machine.arch, machine.fcntl, 0, order);
        for order in 0..2048 {
            let expected = if ON_FILES.contains(&order) { ALLOW } else { REFUSE };
            assert_eq!(fcntl(order), expected, "{order}");
        }
        for order in [6, 7, 8, 10, 15, 37, 38, 1024, 1026, 1036, 1038, 1040, 0x1_0000] {
            assert_eq!(
                fcntl(order),
                REFUSE,
                "a lock, a signal, a lease, a watch or a hint: {order}"
            );
        }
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
