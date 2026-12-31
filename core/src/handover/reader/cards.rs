// SPDX-License-Identifier: MIT OR Apache-2.0
//! The locked process's side of pictures that stay on the graphics card.

use std::any::Any;
use std::fmt;
use std::fs::File;
use std::io::{Error, ErrorKind, Result, Seek, SeekFrom};
use std::os::fd::{BorrowedFd, OwnedFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, PoisonError};

use super::super::card::Card;
use super::super::desk::{MOST, Places};
use super::super::passing;
use super::super::words::{Buffer, Word};
use super::{Common, Reader};

/// What the decoder needs back when the window has drawn a picture.
type Kept = Box<dyn Any + Send>;

/// The buffers that are with the window, and what is kept for each.
#[derive(Default)]
pub(super) struct Lent {
    places: Places,
    kept: [Option<Kept>; MOST as usize],
}

impl fmt::Debug for Lent {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.places.fmt(out)
    }
}

impl Lent {
    /// Take back what was kept for this buffer.
    pub(super) fn end(&mut self, place: u8) -> Option<Kept> {
        self.places
            .take(place)
            .then(|| self.kept[usize::from(place)].take())
            .flatten()
    }
}

/// What became of a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// It is with the window.
    Sent,
    /// The window has begun a later turn, so the picture is not wanted any more.
    Old,
    /// It cannot go like this: the window still has the same buffer, or does not know this
    /// kind of picture. Copy it into a [`super::Room`].
    Copy,
}

/// Sends pictures that stay in the memory of the graphics card.
#[derive(Debug)]
pub struct Cards {
    common: Arc<Common>,
    socket: UnixStream,
    /// How many buffers the window may have at the same time.
    most: u8,
    /// Which buffer each number stands for: the number that Linux gave it, and its picture.
    /// The window keeps it open, so Linux does not use that number again meanwhile.
    named: [Option<(u64, Card)>; MOST as usize],
}

impl Reader {
    /// Take the file that [`super::super::Window::open_cards`] gave to this process. The
    /// window may have up to `most` buffers at the same time. The decoder needs the others,
    /// so `most` must be smaller than the number of its buffers.
    ///
    /// # Errors
    ///
    /// When `most` is not from 1 to 31.
    pub fn cards(&self, file: OwnedFd, most: u8) -> Result<Cards> {
        if !(1..MOST).contains(&most) {
            return Err(Error::from(ErrorKind::InvalidInput));
        }
        Ok(Cards {
            common: Arc::clone(&self.0),
            socket: file.into(),
            most,
            named: [None; MOST as usize],
        })
    }
}

impl Cards {
    /// Show the picture in `file`, due at `time` in thousand millionths of a second. `keep`
    /// holds the decoder back from writing into the buffer: it is dropped when the window has
    /// drawn the picture. This waits while the window has `most` buffers.
    ///
    /// The orders must be read by another thread meanwhile, as they bring the buffers back.
    ///
    /// # Errors
    ///
    /// When the window is gone, or when `file` is no open buffer.
    pub fn show(
        &mut self,
        turn: u32,
        card: &Card,
        file: BorrowedFd<'_>,
        keep: impl Any + Send,
        time: u64,
    ) -> Result<Shown> {
        let (bytes, number) = size_and_number(file)?;
        if !card.fits(bytes) {
            return Ok(Shown::Copy);
        }
        let name = (number, *card);
        let at = self.named.iter().position(|named| *named == Some(name));
        let known = at.map(|at| at as u8);
        let place = match self.place(turn, known)? {
            Ok(place) => place,
            Err(why) => return Ok(why),
        };
        self.lend(place, Box::new(keep));
        let sent = self.send(place, name, known.is_some(), file, turn, time);
        if sent.is_err() {
            drop(self.common.state().lent.end(place));
        }
        sent.map(|()| Shown::Sent)
    }

    /// Wait until the window may have one more, and choose a number that is not with it.
    fn place(&self, turn: u32, known: Option<u8>) -> Result<std::result::Result<u8, Shown>> {
        let mut state = self.common.state();
        loop {
            if state.gone {
                return Err(Error::other("the window is gone"));
            }
            if state.turn > turn {
                return Ok(Err(Shown::Old));
            }
            let lent = state.lent.places;
            if known.is_some_and(|place| lent.has(place)) {
                return Ok(Err(Shown::Copy));
            }
            if lent.count() < self.most {
                return Ok(known.or_else(|| self.free(lent)).ok_or(Shown::Copy));
            }
            state = self.common.changed.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// A number that is not with the window. One that stands for nothing yet is better than one that does.
    fn free(&self, lent: Places) -> Option<u8> {
        let here = |place: &u8| !lent.has(*place);
        let unused = |place: &u8| self.named[usize::from(*place)].is_none();
        (0..MOST).filter(here).find(unused).or_else(|| (0..MOST).find(here))
    }

    fn lend(&self, place: u8, keep: Kept) {
        let mut state = self.common.state();
        state.lent.places.put(place);
        state.lent.kept[usize::from(place)] = Some(keep);
    }

    fn send(
        &mut self,
        place: u8,
        name: (u64, Card),
        known: bool,
        file: BorrowedFd<'_>,
        turn: u32,
        time: u64,
    ) -> Result<()> {
        let buffer = if known {
            Buffer::Known
        } else if self.is_like_the_others(&name.1) {
            Buffer::New
        } else {
            // The decoder has made new buffers. The window can close the old ones.
            self.named = [None; MOST as usize];
            Buffer::First
        };
        if !known {
            passing::send(&self.socket, &name.1.write(place), file)?;
            self.named[usize::from(place)] = Some(name);
        }
        self.common.say(Word::Card { place, time, buffer }, turn)
    }

    /// Whether this picture has the form of those before it.
    fn is_like_the_others(&self, card: &Card) -> bool {
        let form = |card: &Card| (card.points, card.width, card.height, card.order);
        self.named.iter().flatten().any(|(_, other)| form(other) == form(card))
    }
}

/// How many bytes a buffer has, and the number that Linux gave it.
fn size_and_number(file: BorrowedFd<'_>) -> Result<(u64, u64)> {
    let opened = file.try_clone_to_owned().map(File::from);
    opened.and_then(|mut file| {
        let bytes = file.seek(SeekFrom::End(0));
        bytes.and_then(|bytes| file.metadata().map(|about| (bytes, about.ino())))
    })
}
