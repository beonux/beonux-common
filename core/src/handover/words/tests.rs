// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each wrong word is tried and refused.

use super::*;

const FILM: Picture = Picture {
    points: Points::Nv12,
    width: 1919,
    height: 1079,
    row: 1920,
    colours: [1, 1, 1, 0],
};
const PAGE: Picture = Picture {
    points: Points::Bgra,
    width: 3,
    height: 5,
    row: 12,
    colours: [1, 13, 2, 1],
};
const TITLE: Bytes = Bytes { about: 7, length: 11 };
const SONG: Sound = Sound {
    samples: Samples::F32,
    channels: 2,
    rate: 48_000,
    frames: 1024,
};

fn piece(piece: Piece) -> Word {
    Word::Piece {
        place: 3,
        time: u64::MAX - 1,
        piece,
    }
}

fn card(buffer: Buffer) -> Word {
    Word::Card {
        place: 31,
        time: 5,
        buffer,
    }
}

#[test]
fn a_word_that_is_written_is_read_again() {
    let mut other = FILM;
    (other.points, other.row, other.colours) = (Points::P010, 4096, [9, 16, 9, 1]);
    let small = Sound {
        samples: Samples::S16,
        channels: 1,
        rate: 8000,
        frames: 1,
    };
    let words = [
        piece(Piece::Picture(FILM)),
        piece(Piece::Picture(other)),
        piece(Piece::Picture(Picture {
            points: Points::I420,
            ..FILM
        })),
        piece(Piece::Picture(PAGE)),
        piece(Piece::Sound(SONG)),
        piece(Piece::Sound(small)),
        piece(Piece::Bytes(TITLE)),
        card(Buffer::Known),
        card(Buffer::New),
        card(Buffer::First),
        Word::End,
        Word::Note {
            about: 255,
            value: u64::MAX,
        },
    ];
    for word in words {
        assert_eq!(Word::read(&word.write(7)), Ok((word, 7)));
    }
    for order in [
        Order::Free(9),
        Order::FreeCard(31),
        Order::Turn(u32::MAX),
        Order::Note { about: 1, value: 5 },
    ] {
        assert_eq!(Order::read(&order.write()), Ok(order));
    }
}

#[test]
fn a_byte_that_means_nothing_must_be_zero() {
    // For each word the bytes that it does not use.
    let picture = piece(Piece::Picture(FILM)).write(1);
    let sound = piece(Piece::Sound(SONG)).write(1);
    let bytes = piece(Piece::Bytes(TITLE)).write(1);
    let note = Word::Note { about: 1, value: 1 }.write(1);
    let end = Word::End.write(1);
    let mut tried = 0;
    for (word, free) in [
        (picture, vec![3]),
        (sound, (24..32).collect()),
        (bytes, [2].into_iter().chain(20..32).collect()),
        (note, [2, 3].into_iter().chain(16..32).collect()),
        (end, (1..4).chain(8..32).collect()),
        (card(Buffer::First).write(1), [3].into_iter().chain(16..32).collect()),
    ] {
        for at in free {
            let mut wrong = word;
            wrong[at] = 1;
            assert_eq!(Word::read(&wrong), Err(Wrong::Word), "{} {at}", word[0]);
            tried += 1;
        }
    }
    assert_eq!(tried, 1 + 8 + 13 + 18 + 27 + 17);
    for (order, free) in [
        (Order::Free(1), 2..16),
        (Order::FreeCard(1), 2..16),
        (Order::Turn(1), 12..16),
        (Order::Note { about: 1, value: 1 }, 2..8),
    ] {
        for at in free {
            let mut wrong = order.write();
            wrong[at] = 1;
            assert_eq!(Order::read(&wrong), Err(Wrong::Word), "{order:?} {at}");
        }
    }
}

#[test]
fn unknown_kinds_and_forms_are_refused() {
    for kind in [0].into_iter().chain(7..=255) {
        let mut word = Word::End.write(0);
        word[0] = kind;
        assert_eq!(Word::read(&word), Err(Wrong::Word));
    }
    for kind in [0].into_iter().chain(5..=255) {
        let mut order = Order::Free(0).write();
        order[0] = kind;
        assert_eq!(Order::read(&order), Err(Wrong::Word));
    }
    for (word, first) in [
        (piece(Piece::Picture(FILM)), 4),
        (piece(Piece::Sound(SONG)), 2),
        (card(Buffer::Known), 3),
    ] {
        for form in first..=255 {
            let mut bytes = word.write(0);
            bytes[2] = form;
            assert_eq!(Word::read(&bytes), Err(Wrong::Word));
        }
    }
}

#[track_caller]
fn wrong(change: fn(&mut Picture)) {
    let mut picture = FILM;
    change(&mut picture);
    assert_eq!(
        Word::read(&piece(Piece::Picture(picture)).write(0)),
        Err(Wrong::Shape),
        "{picture:?}"
    );
}

#[test]
fn a_picture_that_cannot_be_is_refused() {
    wrong(|picture| picture.width = 0);
    wrong(|picture| picture.height = 0);
    wrong(|picture| (picture.width, picture.row) = (LARGEST + 1, 4 * LARGEST));
    wrong(|picture| picture.height = LARGEST + 1);
    wrong(|picture| picture.width = u32::MAX);
    wrong(|picture| picture.height = u32::MAX);
}

#[test]
fn colours_that_nobody_knows_are_refused() {
    wrong(|picture| picture.colours = [1, 1, 1, 2]);
    wrong(|picture| picture.colours = [3, 1, 1, 0]);
    wrong(|picture| picture.colours = [1, 3, 1, 0]);
    wrong(|picture| picture.colours = [1, 1, 3, 0]);
}

#[test]
fn a_row_that_cannot_hold_its_points_is_refused() {
    wrong(|picture| picture.row = 1918);
    wrong(|picture| picture.row = 1921);
    wrong(|picture| picture.row = 4 * LARGEST + 2);
    wrong(|picture| picture.points = Points::P010); // two bytes for each point do not fit into the row
    wrong(|picture| (picture.points, picture.row) = (Points::Bgra, 4 * 1919 - 2)); // nor do four
    wrong(|picture| (picture.points, picture.width) = (Points::Bgra, u32::MAX));
}

#[test]
fn a_sound_that_cannot_be_is_refused() {
    let wrong = |change: fn(&mut Sound)| {
        let mut sound = SONG;
        change(&mut sound);
        assert_eq!(
            Word::read(&piece(Piece::Sound(sound)).write(0)),
            Err(Wrong::Shape),
            "{sound:?}"
        );
    };
    wrong(|sound| sound.channels = 0);
    wrong(|sound| sound.channels = 9);
    wrong(|sound| sound.rate = 7_999);
    wrong(|sound| sound.rate = 384_001);
    wrong(|sound| sound.frames = 0);
    wrong(|sound| sound.frames = u32::MAX);
}

#[test]
fn bytes_are_at_least_one_and_not_too_many() {
    let length = |length| Piece::Bytes(Bytes { about: 0, length });
    for wrong in [0, LONGEST + 1, u32::MAX] {
        assert_eq!(Word::read(&piece(length(wrong)).write(0)), Err(Wrong::Shape));
    }
    assert_eq!(length(1).bytes(), Some(1));
    assert_eq!(length(LONGEST).bytes(), Some(1 << 24));
}

#[test]
fn the_parts_of_a_picture_follow_each_other() {
    let starts = |points, width, height, row| {
        let picture = Picture {
            points,
            width,
            height,
            row,
            colours: [2, 2, 2, 0],
        };
        let parts = picture.parts().unwrap();
        (
            parts.map(|part| (part.start, part.row, part.rows)),
            Piece::Picture(picture).bytes().unwrap(),
        )
    };
    assert_eq!(starts(Points::Nv12, 4, 4, 6), ([(0, 6, 4), (24, 6, 2), (36, 6, 0)], 36));
    assert_eq!(starts(Points::P010, 3, 3, 8), ([(0, 8, 3), (24, 8, 2), (40, 8, 0)], 40));
    assert_eq!(starts(Points::I420, 3, 3, 4), ([(0, 4, 3), (12, 2, 2), (16, 2, 2)], 20));
    assert_eq!(
        starts(Points::Bgra, 3, 5, 12),
        ([(0, 12, 5), (60, 12, 0), (60, 12, 0)], 60)
    );
    let largest = starts(Points::I420, LARGEST, LARGEST, 4 * LARGEST).1;
    assert_eq!(largest, 4 * 16_384 * 16_384 * 3 / 2);
    assert_eq!(Piece::Sound(SONG).bytes(), Some(1024 * 2 * 4));
    assert_eq!(
        Piece::Sound(Sound {
            samples: Samples::S16,
            ..SONG
        })
        .bytes(),
        Some(1024 * 2 * 2)
    );
}

#[test]
fn every_fault_has_its_own_words() {
    let all = [
        Wrong::Word,
        Wrong::Shape,
        Wrong::Place,
        Wrong::Turn,
        Wrong::Time,
        Wrong::Flood,
    ];
    let mut said: Vec<String> = all.iter().map(ToString::to_string).collect();
    said.sort();
    said.dedup();
    assert_eq!(said.len(), all.len());
}
