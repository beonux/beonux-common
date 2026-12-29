// SPDX-License-Identifier: MIT OR Apache-2.0
//! The side of the locked process.

use std::io::{Error, ErrorKind, Read, Result, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use super::desk::Places;
use super::memory::Shared;
use super::window::whole;
use super::words::{ORDER, Order, Piece, Word, Wrong};

mod cards;

pub use cards::{Cards, Shown};

#[derive(Debug)]
struct State {
    free: Places,
    lent: cards::Lent,
    turn: u32,
    gone: bool,
}

#[derive(Debug)]
struct Common {
    memory: Shared,
    count: u8,
    size: usize,
    pieces: UnixStream,
    state: Mutex<State>,
    changed: Condvar,
}

impl Common {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state());
        self.changed.notify_all();
    }

    fn give_back(&self, place: u8) {
        self.change(|state| {
            state.free.put(place);
        });
    }

    fn say(&self, word: Word, turn: u32) -> Result<()> {
        (&self.pieces).write_all(&word.write(turn))
    }
}

/// Sends pieces to the window. It can be used from several threads.
#[derive(Clone, Debug)]
pub struct Reader(Arc<Common>);

impl Reader {
    /// Take the ends that [`super::Handover::files`] gave to this process. `count` and `size`
    /// are those of the window.
    ///
    /// # Errors
    ///
    /// When the memory does not have this size.
    pub fn new(files: [OwnedFd; 3], count: u8, size: usize) -> Result<(Self, Orders)> {
        let [memory, pieces, orders] = files;
        let common = Arc::new(Common {
            memory: Shared::new(&memory, whole(count, size)?, true)?,
            count,
            size,
            pieces: pieces.into(),
            state: Mutex::new(State {
                free: Places::first(count),
                lent: cards::Lent::default(),
                turn: 0,
                gone: false,
            }),
            changed: Condvar::new(),
        });
        let orders = Orders {
            common: Arc::clone(&common),
            socket: orders.into(),
        };
        Ok((Self(common), orders))
    }

    /// Wait until more than `spare` places are free, and take one. Nothing when the window
    /// has begun a turn after `turn`: what was read for `turn` is not wanted any more.
    ///
    /// Pictures and sound share the places, and a picture is held until the sound has come
    /// to it. So pictures must leave spare places, or the sound finds none and both wait
    /// for ever. Sound itself needs no spare place.
    ///
    /// The orders must be read by another thread meanwhile, as they bring the places back.
    ///
    /// # Errors
    ///
    /// When the window is gone, or when there are not so many places at all.
    pub fn room(&self, turn: u32, spare: u8) -> Result<Option<Room>> {
        if spare >= self.0.count {
            return Err(Error::from(ErrorKind::InvalidInput));
        }
        let mut state = self.0.state();
        loop {
            if state.gone {
                return Err(Error::other("the window is gone"));
            }
            if state.turn > turn {
                return Ok(None);
            }
            let enough = state.free.count() > spare;
            if let Some(place) = enough.then(|| state.free.take_any()).flatten() {
                return Ok(Some(Room {
                    common: Arc::clone(&self.0),
                    place,
                    turn,
                    sent: false,
                }));
            }
            state = self.0.changed.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Say that the film or the song is over.
    ///
    /// # Errors
    ///
    /// When the window is gone.
    pub fn end(&self, turn: u32) -> Result<()> {
        self.0.say(Word::End, turn)
    }

    /// Send a number whose meaning the app knows.
    ///
    /// # Errors
    ///
    /// When the window is gone.
    pub fn note(&self, turn: u32, about: u8, value: u64) -> Result<()> {
        self.0.say(Word::Note { about, value }, turn)
    }
}

/// A free place. It stays free when it is dropped without being sent.
#[derive(Debug)]
pub struct Room {
    common: Arc<Common>,
    place: u8,
    turn: u32,
    sent: bool,
}

impl Room {
    /// Write bytes, beginning at `from` in the place.
    ///
    /// # Errors
    ///
    /// When they do not fit.
    pub fn write(&mut self, from: usize, bytes: &[u8]) -> Result<()> {
        if from.checked_add(bytes.len()).is_none_or(|end| end > self.common.size) {
            return Err(Error::other(Wrong::Shape));
        }
        let start = usize::from(self.place) * self.common.size;
        self.common.memory.write(start + from, bytes);
        Ok(())
    }

    /// Send it to the window, due at `time` in thousand millionths of a second.
    ///
    /// # Errors
    ///
    /// When the piece cannot be, or when the window is gone.
    pub fn send(mut self, piece: Piece, time: u64) -> Result<()> {
        if piece.bytes().is_none_or(|bytes| bytes > self.common.size) {
            return Err(Error::other(Wrong::Shape));
        }
        self.common.say(
            Word::Piece {
                place: self.place,
                time,
                piece,
            },
            self.turn,
        )?;
        self.sent = true;
        Ok(())
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        if !self.sent {
            self.common.give_back(self.place);
        }
    }
}

/// Hears the orders of the window.
#[derive(Debug)]
pub struct Orders {
    common: Arc<Common>,
    socket: UnixStream,
}

impl Orders {
    /// Wait for the next order. Places that come back are taken in without a word.
    ///
    /// # Errors
    ///
    /// When the window is gone. The process must then end.
    pub fn hear(&mut self) -> Result<Order> {
        loop {
            let mut bytes = [0; ORDER];
            let order = self
                .socket
                .read_exact(&mut bytes)
                .and_then(|()| Order::read(&bytes).map_err(Error::other));
            match order {
                Ok(Order::Free(place)) => self.common.give_back(place),
                Ok(Order::FreeCard(place)) => {
                    let kept = self.common.state().lent.end(place);
                    self.common.changed.notify_all();
                    // The decoder may do much when it gets its buffer back, so no lock is held.
                    drop(kept);
                }
                Ok(Order::Turn(turn)) => {
                    self.common.change(|state| state.turn = turn);
                    return Ok(Order::Turn(turn));
                }
                Ok(note) => return Ok(note),
                Err(error) => {
                    self.common.change(|state| state.gone = true);
                    return Err(error);
                }
            }
        }
    }
}
