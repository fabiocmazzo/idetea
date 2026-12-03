//! A terminal whose process lives somewhere else (IDE TEA RFC 0024, M3): the bytes come and go through a Unix socket
//! instead of a local PTY. The embedder connects it (and knows the protocol of whoever holds the PTY); this module
//! only makes the socket look like a PTY to alacritty's event loop (`EventedPty + OnResize`).

use alacritty_terminal::event::{OnResize, WindowSize};
use alacritty_terminal::tty::{ChildEvent, EventedPty, EventedReadWrite};
use polling::{Event, PollMode, Poller};
use std::fmt;
use std::io::{self, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

/// What the remote end does besides the bytes: resize, and say how the program ended.
pub trait RemoteControl: Send {
    /// The window changed to `cols` × `rows`.
    fn resize(&mut self, cols: u16, rows: u16);
    /// The data connection closed: the program's exit code, when there is one.
    fn exit_code(&mut self) -> Option<i32>;
}

/// A connected remote terminal: the data socket (already past any handshake: everything read from it is output) and
/// the control side.
pub struct Remote {
    pub data: UnixStream,
    /// The program's process id, when it is on this machine (for its current folder).
    pub pid: Option<u32>,
    /// The size (columns, rows) the program draws for now: the terminal starts with it, so the output shown before
    /// the first resize (the preamble) lands where it was drawn.
    pub size: Option<(u16, u16)>,
    pub control: Box<dyn RemoteControl>,
}

/// A [`Remote`] inside [`crate::settings::BackendSettings`] (which is `Clone`): the first backend built takes it.
#[derive(Clone, Default)]
pub struct RemoteSlot(Arc<Mutex<Option<Remote>>>);

impl RemoteSlot {
    pub fn new(remote: Remote) -> Self {
        Self(Arc::new(Mutex::new(Some(remote))))
    }

    pub(crate) fn take(&self) -> Option<Remote> {
        self.0.lock().ok()?.take()
    }
}

impl fmt::Debug for RemoteSlot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemoteSlot")
    }
}

// alacritty's `PTY_READ_WRITE_TOKEN` and `PTY_CHILD_EVENT_TOKEN` (crate-private, same values in 0.25.1).
const READ_WRITE_TOKEN: usize = 0;
const CHILD_EVENT_TOKEN: usize = 1;

pub(crate) struct Writer(UnixStream);

impl Write for Writer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self.0.write(buf) {
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => Err(e),
            // Nobody on the other side: drop the input. alacritty would stop on the error without an exit event;
            // the end comes through `next_child_event`.
            Err(_) => Ok(buf.len()),
            ok => ok,
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The socket as alacritty's PTY. When the other side closes, epoll reports a hangup, and alacritty's loop never
/// reads on a hangup (it waits for the child event a real PTY gets from SIGCHLD). So a second descriptor of the same
/// socket stands for the child: whenever it is readable, `next_child_event` peeks to see whether the stream ended.
pub(crate) struct RemotePty {
    reader: UnixStream,
    writer: Writer,
    child: UnixStream,
    control: Box<dyn RemoteControl>,
}

impl RemotePty {
    pub(crate) fn new(remote: Remote) -> io::Result<Self> {
        remote.data.set_nonblocking(true)?;
        Ok(Self {
            writer: Writer(remote.data.try_clone()?),
            child: remote.data.try_clone()?,
            reader: remote.data,
            control: remote.control,
        })
    }

    /// The stream ended (orderly or not), without taking any bytes from it.
    fn ended(&self) -> bool {
        use std::os::fd::AsRawFd;
        let mut byte = 0u8;
        let got = unsafe {
            libc::recv(self.child.as_raw_fd(), (&raw mut byte).cast(), 1, libc::MSG_PEEK | libc::MSG_DONTWAIT)
        };
        match got {
            0 => true,
            n if n > 0 => false,
            _ => !matches!(io::Error::last_os_error().kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted),
        }
    }
}

impl EventedReadWrite for RemotePty {
    type Reader = UnixStream;
    type Writer = Writer;

    unsafe fn register(&mut self, poll: &Arc<Poller>, mut interest: Event, mode: PollMode) -> io::Result<()> {
        interest.key = READ_WRITE_TOKEN;
        unsafe {
            poll.add_with_mode(&self.reader, interest, mode)?;
            poll.add_with_mode(&self.child, Event::readable(CHILD_EVENT_TOKEN), PollMode::Level)
        }
    }

    fn reregister(&mut self, poll: &Arc<Poller>, mut interest: Event, mode: PollMode) -> io::Result<()> {
        interest.key = READ_WRITE_TOKEN;
        poll.modify_with_mode(&self.reader, interest, mode)?;
        poll.modify_with_mode(&self.child, Event::readable(CHILD_EVENT_TOKEN), PollMode::Level)
    }

    fn deregister(&mut self, poll: &Arc<Poller>) -> io::Result<()> {
        poll.delete(&self.reader)?;
        poll.delete(&self.child)
    }

    fn reader(&mut self) -> &mut UnixStream {
        &mut self.reader
    }

    fn writer(&mut self) -> &mut Writer {
        &mut self.writer
    }
}

impl EventedPty for RemotePty {
    fn next_child_event(&mut self) -> Option<ChildEvent> {
        self.ended().then(|| ChildEvent::Exited(self.control.exit_code()))
    }
}

impl OnResize for RemotePty {
    fn on_resize(&mut self, size: WindowSize) {
        self.control.resize(size.num_cols, size.num_lines);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::Backend;
    use crate::settings::BackendSettings;
    use alacritty_terminal::event::Event as TermEvent;
    use std::time::{Duration, Instant};

    struct Fake;

    impl RemoteControl for Fake {
        fn resize(&mut self, _: u16, _: u16) {}
        fn exit_code(&mut self) -> Option<i32> {
            Some(7)
        }
    }

    /// The other side closing is the end of the program: the backend reports `ChildExit` and `Exit`, as with a PTY.
    #[test]
    fn the_end_of_the_connection_is_the_end_of_the_program() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::channel(100);
        let settings = BackendSettings {
            remote: Some(RemoteSlot::new(Remote { data: ours, pid: None, size: None, control: Box::new(Fake) })),
            ..BackendSettings::default()
        };
        let backend = Backend::new(1, tx, settings).unwrap();
        (&theirs).write_all(b"oi\r\n").unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        while !backend.text(100).contains("oi") && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(backend.text(100).contains("oi"));
        drop(theirs);
        let mut seen = Vec::new();
        while Instant::now() < end {
            match rx.try_recv() {
                Ok(TermEvent::Exit) => {
                    assert!(seen.contains(&"ChildExit(7)".to_string()), "{seen:?}");
                    return;
                },
                Ok(e) => seen.push(format!("{e:?}")),
                Err(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        }
        panic!("no Exit: {seen:?}");
    }
}
