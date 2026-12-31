// SPDX-License-Identifier: MIT OR Apache-2.0
//! Shows the first line of a file, read by a process that is locked in:
//! `cargo run --example first_line -- README.md`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(target_os = "linux")]
fn main() -> std::io::Result<()> {
    // The program starts itself a second time as the process that reads.
    match std::env::args().nth(1).as_deref() {
        None => Err(std::io::Error::other("name a file")),
        Some("--locked") => linux::read(),
        Some(name) => linux::show(name),
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("This example is for Linux. On a Mac the reader needs a signature: see docs/USER-MANUAL.md.");
}

#[cfg(target_os = "linux")]
mod linux {
    use std::fs::File;
    use std::io::{BufRead, BufReader, Error, Read, Result};
    use std::os::fd::{AsRawFd, OwnedFd};
    use std::process::Command;
    use std::thread;

    use beonux_common::fields::{self, Writer};
    use beonux_common::handover::words::{Bytes, Piece};
    use beonux_common::handover::{Event, Handover, Reader, hand, received};
    use beonux_common::lock::{Rules, lock};

    const PLACES: u8 = 2;
    const SIZE: usize = 4096;
    /// What the bytes are about. The app gives its own numbers.
    const LINE: u8 = 1;

    /// The window: it opens the file and never reads it.
    pub fn show(name: &str) -> Result<()> {
        let file = File::open(name)?;
        let Handover { mut window, files } = Handover::new(PLACES, SIZE)?;
        let mut all = Vec::from(files);
        all.push(file.into());
        let mut command = Command::new(std::env::current_exe()?);
        hand(command.arg("--locked"), all);
        let mut child = command.spawn()?;
        drop(command); // it still holds the ends of the other side
        while let Event::Piece(held, _) = window.hear()? {
            let mut bytes = vec![0; held.bytes()];
            held.copy(&mut bytes);
            // These bytes may be anything, so the reader checks them.
            let line = fields::Reader::new(&bytes).text(1000).unwrap_or("(no text)").to_owned();
            println!("{line}");
        }
        drop(window);
        child.wait()?;
        Ok(())
    }

    /// The other process: it takes the open files, locks itself in, and only then reads.
    pub fn read() -> Result<()> {
        let mut files = received()?;
        let keep: Vec<_> = files.iter().map(AsRawFd::as_raw_fd).collect();
        lock(&Rules {
            keep: &keep,
            ..Rules::default()
        })?; // there is no way back
        let file = files.pop().ok_or_else(|| Error::other("no file came"))?;
        let reader = reader(files)?;
        send(&reader, &first_line(file.into())?)?;
        reader.end(0)
    }

    /// This side of the hand-over.
    fn reader(files: Vec<OwnedFd>) -> Result<Reader> {
        let files = files.try_into();
        let files = files.map_err(|_| Error::other("three files belong to the hand-over"))?;
        let (reader, mut orders) = Reader::new(files, PLACES, SIZE)?;
        // Places come back only while somebody listens.
        thread::spawn(move || while orders.hear().is_ok() {});
        Ok(reader)
    }

    /// The first line of the file, as fields.
    fn first_line(file: File) -> Result<Vec<u8>> {
        let mut line = Vec::new();
        BufReader::new(file.take(1000)).read_until(b'\n', &mut line)?;
        let mut writer = Writer::default();
        writer.add_text(String::from_utf8_lossy(&line).trim_end(), 1000);
        Ok(writer.bytes())
    }

    /// Into a free place of the shared memory, and on to the window.
    fn send(reader: &Reader, bytes: &[u8]) -> Result<()> {
        let length = u32::try_from(bytes.len()).map_err(Error::other)?;
        let Some(mut room) = reader.room(0, 0)? else {
            return Ok(()); // the window does not want it any more
        };
        room.write(0, bytes)?;
        room.send(Piece::Bytes(Bytes { about: LINE, length }), 0)
    }
}
