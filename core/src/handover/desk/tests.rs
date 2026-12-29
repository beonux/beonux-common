// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each rule is broken once, and strange records come by the million.

use super::super::words::{Bytes, Picture, Points, Samples, Sound};
use super::*;

const TITLE: Piece = Piece::Bytes(Bytes { about: 1, length: 9 });
/// 400 bytes of sound.
const PIECE: Piece = Piece::Sound(Sound {
    samples: Samples::S16,
    channels: 2,
    rate: 48_000,
    frames: 100,
});

fn piece(place: u8, time: u64, turn: u32) -> [u8; WORD] {
    Word::Piece {
        place,
        time,
        piece: PIECE,
    }
    .write(turn)
}

#[test]
fn a_place_is_used_again_only_after_it_came_back() {
    let mut desk = Desk::new(2, 400);
    assert_eq!(
        desk.hear(&piece(1, 5, 0)),
        Ok(News::Piece {
            place: 1,
            time: 5,
            piece: PIECE
        })
    );
    assert!(!desk.give_back(0), "the window never had it");
    assert!(desk.give_back(1) && !desk.give_back(1) && !desk.give_back(2) && !desk.give_back(255));
    assert!(desk.hear(&piece(1, 5, 0)).is_ok());
    assert_eq!(desk.hear(&piece(1, 6, 0)), Err(Wrong::Place));
    assert_eq!(desk.hear(&piece(0, 7, 0)), Err(Wrong::Place), "it stays broken");
}

#[test]
fn each_rule_ends_the_film() {
    let wrong = |bytes, why| assert_eq!(Desk::new(2, 400).hear(&bytes), Err(why));
    wrong(piece(2, 0, 0), Wrong::Place);
    wrong(piece(255, 0, 0), Wrong::Place);
    wrong(piece(0, 0, 1), Wrong::Turn);
    wrong(Word::End.write(1), Wrong::Turn);
    wrong([9; WORD], Wrong::Word);
    assert_eq!(Desk::new(2, 399).hear(&piece(0, 0, 0)), Err(Wrong::Shape));
    let mut desk = Desk::new(2, 400);
    assert!(desk.hear(&piece(0, 9, 0)).is_ok());
    assert_eq!(desk.hear(&piece(1, 8, 0)), Err(Wrong::Time));
    let mut desk = Desk::new(2, 400);
    assert_eq!(desk.hear(&Word::End.write(0)), Ok(News::End));
    assert_eq!(
        desk.hear(&piece(1, 8, 0)),
        Err(Wrong::Time),
        "nothing comes after the end"
    );
}

#[test]
fn after_a_jump_time_may_go_back_and_old_pieces_do_not_count() {
    let mut desk = Desk::new(3, 400);
    assert!(desk.hear(&piece(0, 100, 0)).is_ok());
    assert!(desk.hear(&Word::End.write(0)).is_ok());
    assert_eq!(desk.new_turn(), 1);
    assert_eq!(desk.hear(&piece(1, 200, 0)), Ok(News::Old(1)));
    assert_eq!(desk.hear(&Word::End.write(0)), Ok(News::Nothing));
    assert_eq!(
        desk.hear(&Word::Note { about: 1, value: 2 }.write(0)),
        Ok(News::Nothing)
    );
    assert_eq!(
        desk.hear(&piece(2, 50, 1)),
        Ok(News::Piece {
            place: 2,
            time: 50,
            piece: PIECE
        })
    );
    assert_eq!(
        desk.hear(&piece(1, 300, 0)),
        Err(Wrong::Place),
        "also an old piece needs a place"
    );
    let mut desk = Desk::new(1, 400);
    desk.new_turn();
    assert_eq!(desk.hear(&Word::End.write(1)), Ok(News::End));
    assert_eq!(
        desk.hear(&piece(0, 0, 0)),
        Ok(News::Old(0)),
        "it was sent before the end"
    );
}

#[test]
fn words_without_a_piece_may_not_go_on_for_ever() {
    for turn in [0, 1] {
        let mut desk = Desk::new(1, 400);
        if turn > 0 {
            desk.new_turn();
        }
        let note = Word::Note { about: 1, value: 2 }.write(0);
        assert!((0..PATIENCE).all(|_| desk.hear(&note).is_ok()));
        assert_eq!(desk.hear(&note), Err(Wrong::Flood));
    }
    let mut desk = Desk::new(1, 400);
    for time in 0..2 * u64::from(PATIENCE) {
        assert!(desk.hear(&Word::Note { about: 1, value: 2 }.write(0)).is_ok());
        assert!(desk.hear(&piece(0, time, 0)).is_ok() && desk.give_back(0));
    }
}

#[test]
fn places_are_a_set() {
    assert_eq!(
        (Places::first(0), Places::first(32).0, Places::first(200).0),
        (Places(0), u32::MAX, u32::MAX)
    );
    let mut places = Places::first(2);
    assert!(places.has(1) && !places.has(2) && !places.has(32) && !places.has(255));
    assert!(!places.put(1) && !places.put(32) && places.put(31));
    assert_eq!([(); 4].map(|()| places.take_any()), [Some(0), Some(1), Some(31), None]);
    assert!(!places.take(0) && !places.take(77));
}

/// 384 bytes of picture.
const PICTURE: Piece = Piece::Picture(Picture {
    points: Points::Nv12,
    width: 16,
    height: 16,
    row: 16,
    colours: [1, 1, 1, 0],
});

#[test]
fn old_pieces_may_not_go_on_for_ever() {
    let mut desk = Desk::new(1, 400);
    for _ in 0..3 {
        desk.new_turn(); // the window asked for it, so the patience begins again
        for _ in 0..PATIENCE {
            assert_eq!(desk.hear(&piece(0, 0, 0)), Ok(News::Old(0)));
            assert!(desk.give_back(0));
        }
    }
    assert_eq!(desk.hear(&piece(0, 0, 0)), Err(Wrong::Flood));
}

#[test]
fn pictures_sound_and_bytes_each_have_their_own_time() {
    let other = |piece, time| Word::Piece { place: 0, time, piece }.write(0);
    let (picture, title) = (|time| other(PICTURE, time), |time| other(TITLE, time));
    for (record, right) in [
        (picture(10), true),
        (picture(9), false),
        (piece(0, 20, 0), true),
        (piece(0, 19, 0), false),
        (title(5), true),
        (title(4), false),
    ] {
        let mut desk = Desk::new(1, 400);
        for before in [piece(0, 20, 0), picture(10), title(5)] {
            assert!(desk.hear(&before).is_ok() && desk.give_back(0));
        }
        assert_eq!(desk.hear(&record).err(), (!right).then_some(Wrong::Time));
    }
}

/// Bytes by chance, most of them close to real words. Whatever comes, the places add up,
/// a piece is never larger than its place, and time never goes back.
#[test]
fn a_million_strange_records_never_confuse_the_window() {
    let mut state = 5_u64;
    let mut chance = move |end: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % end
    };
    let (mut heard, mut refused) = (0, 0);
    for _ in 0..50_000 {
        let (mut desk, mut held, mut last) = (Desk::new(4, 400), Vec::new(), [0; 3]);
        let mut turn = 0;
        for _ in 0..20 {
            let place = (0..4).find(|place| !held.contains(place)).unwrap_or(0);
            let strange = chance(12);
            let place = if strange == 0 { chance(6) as u8 } else { place };
            let named = if strange == 1 { chance(4) as u32 } else { turn };
            let kind = chance(3) as usize;
            let time = last[kind] + chance(3);
            let piece = [PICTURE, PIECE, TITLE][kind];
            let mut bytes = Word::Piece { place, time, piece }.write(named);
            if strange == 2 {
                bytes[chance(32) as usize] = chance(256) as u8;
            }
            if strange == 3 {
                bytes = Word::Note {
                    about: 1,
                    value: chance(9),
                }
                .write(named);
            }
            match desk.hear(&bytes) {
                Ok(News::Piece { place, time, piece }) => {
                    let kind = piece.kind();
                    assert!(!held.contains(&place) && place < 4 && time >= last[kind]);
                    assert!(piece.bytes().unwrap() <= 400);
                    (last[kind], heard) = (time, heard + 1);
                    held.push(place);
                }
                Ok(News::Old(place)) => assert!(!held.contains(&place) && desk.give_back(place)),
                Ok(_) => {}
                Err(why) => {
                    refused += 1;
                    assert_eq!(desk.hear(&bytes), Err(why));
                    break;
                }
            }
            if chance(3) > 0 && !held.is_empty() {
                assert!(desk.give_back(held.swap_remove(chance(held.len() as u64) as usize)));
            }
            if chance(9) == 0 {
                (turn, last) = (desk.new_turn(), [0; 3]);
            }
        }
    }
    assert!(heard > 50_000 && refused > 10_000, "{heard} {refused}");
}

fn card(place: u8, time: u64, buffer: Buffer, turn: u32) -> [u8; WORD] {
    Word::Card { place, time, buffer }.write(turn)
}

fn desk_with_cards() -> Desk {
    let mut desk = Desk::new(1, 400);
    desk.open_cards();
    desk
}

#[test]
fn a_buffer_must_come_before_its_number_is_used() {
    use Buffer::{First, Known, New};
    let mut desk = desk_with_cards();
    for (time, buffer) in [(3, New), (3, Known), (4, First)] {
        let news = Ok(News::Card {
            place: 31,
            time,
            buffer,
        });
        assert_eq!(desk.hear(&card(31, time, buffer, 0)), news);
        assert!(desk.give_back_card(31) && !desk.give_back_card(31));
    }
    assert!(desk.hear(&card(5, 4, First, 0)).is_ok());
    assert_eq!(
        desk.clone().hear(&card(31, 4, Known, 0)),
        Err(Wrong::Place),
        "none from before is used again"
    );
    for buffer in [Known, New, First] {
        assert_eq!(
            desk.clone().hear(&card(5, 4, buffer, 0)),
            Err(Wrong::Place),
            "the window has it"
        );
    }
    assert!(!desk.give_back_card(32) && !desk.give_back_card(255));
}

#[test]
fn a_card_picture_follows_the_rules_of_other_pictures() {
    let wrong = |mut desk: Desk, bytes, why| assert_eq!(desk.hear(&bytes), Err(why));
    let new = |place, time, turn| card(place, time, Buffer::New, turn);
    wrong(desk_with_cards(), card(0, 0, Buffer::Known, 0), Wrong::Place);
    wrong(desk_with_cards(), new(32, 0, 0), Wrong::Place);
    wrong(desk_with_cards(), new(0, 0, 1), Wrong::Turn);
    let mut closed = Desk::new(1, 400);
    assert!(!closed.give_back_card(0), "no buffer was ever asked for");
    wrong(closed, new(0, 0, 0), Wrong::Place);
    let picture = Word::Piece {
        place: 0,
        time: 9,
        piece: PICTURE,
    };
    let mut desk = desk_with_cards();
    assert!(desk.hear(&picture.write(0)).is_ok());
    wrong(desk.clone(), new(0, 8, 0), Wrong::Time);
    assert!(desk.hear(&new(0, 9, 0)).is_ok());
    assert!(desk.hear(&Word::End.write(0)).is_ok());
    wrong(desk.clone(), new(1, 9, 0), Wrong::Time);
    desk.new_turn();
    assert_eq!(desk.hear(&new(1, 99, 0)), Ok(News::OldCard(1, Buffer::New)));
    assert!(desk.give_back_card(1));
    assert!(
        desk.hear(&card(1, 0, Buffer::Known, 1)).is_ok(),
        "an old one is known too"
    );
    desk.refuse(Wrong::Shape);
    desk.refuse(Wrong::Word);
    wrong(desk, new(2, 0, 1), Wrong::Shape);
}
