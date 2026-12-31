// SPDX-License-Identifier: MIT OR Apache-2.0
//! The window's side of pictures that stay on the graphics card.

use std::io::{Error, Result};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Duration;

use super::super::card::{CARD, Card};
use super::super::desk::MOST;
use super::super::passing;
use super::super::words::{Buffer, Order, Wrong};
use super::{Common, Event, Window};

/// A buffer of the card, open in this process.
#[derive(Debug)]
struct Opened {
    file: OwnedFd,
    card: Card,
}

/// The buffers that came, each at its number.
#[derive(Debug)]
pub(super) struct Buffers {
    socket: UnixStream,
    opened: [Option<Arc<Opened>>; MOST as usize],
}

impl Buffers {
    fn take_in(&mut self, place: u8, buffer: Buffer) -> std::result::Result<(), Wrong> {
        if buffer == Buffer::First {
            // Those that are still shown stay open until they are dropped.
            self.opened = Default::default();
        }
        let (record, file) = passing::received::<CARD>(&self.socket).map_err(|_| Wrong::Word)?;
        let size = passing::size(&file).map_err(|_| Wrong::Shape)?;
        let card = Card::read(&record, place, size)?;
        self.opened[usize::from(place)] = Some(Arc::new(Opened { file, card }));
        Ok(())
    }
}

impl Window {
    /// Let pictures stay in the memory of the graphics card as well. Hand the file to the
    /// locked process, which takes it with [`super::super::Reader::cards`]. Call this before
    /// that process starts.
    ///
    /// # Errors
    ///
    /// When Linux has no open file left.
    pub fn open_cards(&mut self) -> Result<OwnedFd> {
        let (socket, theirs) = UnixStream::pair()?;
        self.shared.desk().open_cards();
        self.buffers = Some(Buffers {
            socket,
            opened: Default::default(),
        });
        Ok(theirs.into())
    }

    /// Take in the buffer that comes with a record, if one does.
    fn take_in(&mut self, place: u8, buffer: Buffer) -> Result<()> {
        let Some(buffers) = self.buffers.as_mut().filter(|_| buffer != Buffer::Known) else {
            return Ok(());
        };
        buffers.take_in(place, buffer).map_err(|wrong| {
            self.shared.desk().refuse(wrong);
            Error::other(wrong)
        })
    }

    /// A picture to show.
    pub(super) fn new_card(&mut self, place: u8, buffer: Buffer, time: u64) -> Result<Option<Event>> {
        self.take_in(place, buffer)
            .and_then(|()| self.held_card(place))
            .map(|held| Some(Event::Card(held, time)))
    }

    /// A picture from before a jump. Its buffer is taken in, as later pictures lie in it, and goes straight back.
    pub(super) fn old_card(&mut self, place: u8, buffer: Buffer) -> Result<Option<Event>> {
        self.take_in(place, buffer)
            .and_then(|()| self.shared.give_back_card(place))
            .map(|()| None)
    }

    /// The buffer with this number, which the desk has just given to the window.
    fn held_card(&self, place: u8) -> Result<HeldCard> {
        let opened = self
            .buffers
            .as_ref()
            .and_then(|buffers| buffers.opened[usize::from(place)].clone());
        let shared = Arc::clone(&self.shared);
        opened
            .map(|opened| HeldCard { shared, place, opened })
            .ok_or(Wrong::Place)
            .map_err(Error::other)
    }
}

/// A picture on the graphics card. The decoder gets the buffer back when this is dropped, so
/// keep it until the picture was drawn.
#[derive(Debug)]
pub struct HeldCard {
    shared: Arc<Common>,
    place: u8,
    opened: Arc<Opened>,
}

impl HeldCard {
    /// How the picture lies in the buffer.
    #[must_use]
    pub fn card(&self) -> Card {
        self.opened.card
    }

    /// The buffer, for the graphics library. Every plane is in this one file.
    #[must_use]
    pub fn file(&self) -> BorrowedFd<'_> {
        self.opened.file.as_fd()
    }

    /// Wait until the picture is finished, but not longer than `within`. False when it is
    /// not: leave this picture out, or the graphics library waits for it without an end.
    pub fn is_ready(&self, within: Duration) -> bool {
        passing::ready(self.file(), within)
    }
}

impl Drop for HeldCard {
    fn drop(&mut self) {
        // When it cannot be sent, `Window::hear` says so.
        let _ = self.shared.give_back_card(self.place);
    }
}

impl Common {
    pub(super) fn give_back_card(&self, place: u8) -> Result<()> {
        let mut desk = self.desk();
        let ours = desk.give_back_card(place);
        debug_assert!(ours, "buffer {place} was not with the window");
        self.say(Order::FreeCard(place))
    }
}
