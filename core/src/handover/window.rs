// SPDX-License-Identifier: MIT OR Apache-2.0
//! The side of the window.

use std::io::{Error, ErrorKind, Read, Result, Write};
use std::net::Shutdown;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::desk::{Desk, MOST, News};
use super::memory::{Shared, sealed};
use super::words::{Order, Piece, WORD};

mod cards;

pub use cards::HeldCard;

/// Both ends of a hand-over, before the other process starts.
#[derive(Debug)]
pub struct Handover {
    /// What the window keeps.
    pub window: Window,
    /// What the other process gets: the memory, the socket for pieces and the one for orders.
    pub files: [OwnedFd; 3],
}

impl Handover {
    /// Make a memory with `count` places of `size` bytes.
    ///
    /// Linux gives memory to a place only when something is written into it, so `size` can
    /// be that of the largest picture, rounded up with `next_multiple_of(64)`.
    ///
    /// # Errors
    ///
    /// When `count` is not from 1 to 32, when `size` is 0, far too large or not a multiple
    /// of 64, or when Linux has no memory or open file left.
    pub fn new(count: u8, size: usize) -> Result<Self> {
        let bytes = whole(count, size)?;
        let file = sealed(bytes)?;
        let (pieces, their_pieces) = UnixStream::pair()?;
        // An order must never make the window wait.
        let (orders, their_orders) =
            UnixStream::pair().and_then(|(ours, theirs)| ours.set_nonblocking(true).map(|()| (ours, theirs)))?;
        let shared = Arc::new(Common {
            memory: Shared::new(&file, bytes, false)?,
            size,
            desk: Mutex::new(Desk::new(count, size)),
            orders,
            pieces,
        });
        Ok(Self {
            window: Window {
                shared,
                buffers: None,
                turn: 0,
            },
            files: [file, their_pieces.into(), their_orders.into()],
        })
    }
}

/// Each place starts at a multiple of this, so any kind of number may be read there.
const STEP: usize = 64;

/// The size of the whole memory.
pub(super) fn whole(count: u8, size: usize) -> Result<usize> {
    let bytes = usize::from(count).checked_mul(size);
    let fits =
        |bytes: &usize| (1..=MOST).contains(&count) && size > 0 && size % STEP == 0 && isize::try_from(*bytes).is_ok();
    bytes.filter(fits).ok_or_else(|| Error::from(ErrorKind::InvalidInput))
}

#[derive(Debug)]
struct Common {
    memory: Shared,
    size: usize,
    desk: Mutex<Desk>,
    orders: UnixStream,
    pieces: UnixStream,
}

impl Common {
    fn desk(&self) -> MutexGuard<'_, Desk> {
        // The desk is whole after each step, also when another thread has panicked.
        self.desk.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// When an order cannot be sent, the film is over: `Window::hear` then ends as well,
    /// instead of waiting for a process that does not listen.
    fn say(&self, order: Order) -> Result<()> {
        (&self.orders).write_all(&order.write()).inspect_err(|_| {
            // It fails only when the socket is closed already.
            let _ = self.pieces.shutdown(Shutdown::Both);
        })
    }

    fn give_back(&self, place: u8) -> Result<()> {
        let mut desk = self.desk();
        // Only a piece that was heard has a place, and it comes here once.
        let ours = desk.give_back(place);
        debug_assert!(ours, "place {place} was not with the window");
        self.say(Order::Free(place))
    }
}

/// What the window hears.
#[derive(Debug)]
pub enum Event {
    /// A piece to show or to play, due at a time in thousand millionths of a second.
    Piece(Held, u64),
    /// A picture on the graphics card, due at a time. It comes only after [`Window::open_cards`].
    Card(HeldCard, u64),
    /// The film or the song is over.
    End,
    /// A number whose meaning the app knows. Check it: it may be anything.
    Note {
        /// What the number is about.
        about: u8,
        /// The number.
        value: u64,
    },
}

/// The end of the window. It hears what the locked process says.
#[derive(Debug)]
pub struct Window {
    shared: Arc<Common>,
    buffers: Option<cards::Buffers>,
    turn: u32,
}

impl Window {
    /// Wait for the next event.
    ///
    /// # Errors
    ///
    /// When the locked process has stopped, does not listen, or broke a rule. The error is
    /// then a [`super::words::Wrong`]. The film is over, and the window tells the person.
    pub fn hear(&mut self) -> Result<Event> {
        loop {
            let mut bytes = [0; WORD];
            (&self.shared.pieces).read_exact(&mut bytes)?;
            let news = {
                let mut desk = self.shared.desk();
                self.turn = desk.turn();
                desk.hear(&bytes).map_err(Error::other)?
            };
            if let Some(event) = self.event(news)? {
                return Ok(event);
            }
        }
    }

    /// The turn of the event that was heard last. [`Remote::new_turn`] names them.
    ///
    /// Another thread may begin a new turn while this one still carries an event to where it
    /// is shown. There the numbers say that the event is old.
    #[must_use]
    pub fn turn(&self) -> u32 {
        self.turn
    }

    /// What the app hears of it. What is old goes straight back.
    fn event(&mut self, news: News) -> Result<Option<Event>> {
        match news {
            News::Piece { place, time, piece } => {
                let shared = Arc::clone(&self.shared);
                Ok(Some(Event::Piece(Held { shared, place, piece }, time)))
            }
            News::Card { place, time, buffer } => {
                self.take_in(place, buffer)?;
                self.held_card(place).map(|held| Some(Event::Card(held, time)))
            }
            News::Old(place) => self.shared.give_back(place).map(|()| None),
            News::OldCard(place, buffer) => {
                self.take_in(place, buffer)?;
                self.shared.give_back_card(place).map(|()| None)
            }
            News::End => Ok(Some(Event::End)),
            News::Note { about, value } => Ok(Some(Event::Note { about, value })),
            News::Nothing => Ok(None),
        }
    }

    /// Something that gives orders from any thread.
    #[must_use]
    pub fn remote(&self) -> Remote {
        Remote(Arc::clone(&self.shared))
    }
}

/// Gives orders to the locked process.
#[derive(Clone, Debug)]
pub struct Remote(Arc<Common>);

impl Remote {
    /// Begin a new turn, as for a jump in the film, and send a note with it. Pieces from
    /// before are not heard any more. Drop those that still wait to be shown, and any with
    /// another [`Window::turn`] than the number that this gives.
    ///
    /// # Errors
    ///
    /// When the locked process has stopped or does not listen.
    pub fn new_turn(&self, about: u8, value: u64) -> Result<u32> {
        // The lock is held, so that no other thread sends its turn in between.
        let mut desk = self.0.desk();
        let turn = desk.new_turn();
        self.0
            .say(Order::Turn(turn))
            .and_then(|()| self.0.say(Order::Note { about, value }))
            .map(|()| turn)
    }

    /// Send a number whose meaning the app knows.
    ///
    /// # Errors
    ///
    /// When the locked process has stopped or does not listen.
    pub fn note(&self, about: u8, value: u64) -> Result<()> {
        let _desk = self.0.desk();
        self.0.say(Order::Note { about, value })
    }
}

/// A piece in the memory. Its place goes back when this is dropped, so keep it until the
/// piece was drawn or played.
#[derive(Debug)]
pub struct Held {
    shared: Arc<Common>,
    place: u8,
    piece: Piece,
}

impl Held {
    /// What it is.
    #[must_use]
    pub fn piece(&self) -> Piece {
        self.piece
    }

    /// How many bytes it has.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.piece.bytes().unwrap_or_default().min(self.shared.size)
    }

    /// Copy it out. What does not fit into `into` is left out.
    pub fn copy(&self, into: &mut [u8]) {
        let bytes = self.bytes().min(into.len());
        self.shared.memory.read(self.start(), &mut into[..bytes]);
    }

    /// Where it is, for a library that copies [`Held::bytes`] bytes from there itself.
    ///
    /// Never make a reference from it: the locked process may change the bytes at any time.
    /// It is valid as long as this piece is held, and it is a multiple of 64.
    #[must_use]
    pub fn pointer(&self) -> *const u8 {
        self.shared.memory.at(self.start())
    }

    fn start(&self) -> usize {
        usize::from(self.place) * self.shared.size
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // When it cannot be sent, `Window::hear` says so.
        let _ = self.shared.give_back(self.place);
    }
}
