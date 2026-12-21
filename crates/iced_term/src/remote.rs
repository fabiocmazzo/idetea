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
/// socket stands for the child: whenever it is readable, `next_child_event` looks whether the stream ended. The last
/// output may still be unread then: the loop must be created with `drain_on_exit`, which reads it.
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

    /// The stream ended (orderly or not), without taking any bytes from it. A hangup is the end even with bytes left:
    /// nothing else comes, and the loop does not read after it (waiting for them to be read would spin forever).
    fn ended(&self) -> bool {
        use std::os::fd::AsRawFd;
        let mut poll = libc::pollfd { fd: self.child.as_raw_fd(), events: 0, revents: 0 };
        if unsafe { libc::poll(&raw mut poll, 1, 0) } > 0 && poll.revents & libc::POLLHUP != 0 {
            return true;
        }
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
    use std::io::Read;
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
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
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

    /// A program that writes and ends at once: the connection is already closed when the loop first looks, with the
    /// last output still unread. It must be shown, and the tab must end.
    #[test]
    fn the_last_output_is_shown_when_the_connection_is_already_closed() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        (&theirs).write_all(b"ultima linha\r\n").unwrap();
        theirs.shutdown(std::net::Shutdown::Both).unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let settings = BackendSettings {
            remote: Some(RemoteSlot::new(Remote { data: ours, pid: None, size: None, control: Box::new(Fake) })),
            ..BackendSettings::default()
        };
        let backend = Backend::new(1, tx, settings).unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        let mut seen = Vec::new();
        while !seen.contains(&"Exit".to_string()) && Instant::now() < end {
            match rx.try_recv() {
                Ok(e) => seen.push(format!("{e:?}")),
                Err(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        }
        assert!(seen.contains(&"ChildExit(7)".to_string()) && seen.contains(&"Exit".to_string()), "{seen:?}");
        assert!(backend.text(100).contains("ultima linha"), "{}", backend.text(100));
    }

    /// A long preamble (a full-screen program replayed from the host) makes many events before anyone reads them:
    /// creating the terminal must not wait for a reader, and the program does not get the answers to the queries it
    /// made long ago.
    #[test]
    fn a_long_preamble_does_not_block_and_is_not_answered() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut preamble = Vec::new();
        for i in 0..1000 {
            preamble.extend(format!("\x1b]0;titulo {i}\x07\x1b[c\x1b[6nlinha {i}\r\n").into_bytes());
        }
        let settings = BackendSettings {
            preamble,
            remote: Some(RemoteSlot::new(Remote { data: ours, pid: None, size: None, control: Box::new(Fake) })),
            ..BackendSettings::default()
        };
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let backend = Backend::new(1, tx, settings);
            let _ = done_tx.send(backend.map(|b| b.text(5)));
        });
        let text = done_rx.recv_timeout(Duration::from_secs(10)).expect("Backend::new waited for a reader");
        assert!(text.unwrap().contains("linha 999"));
        let mut events = Vec::new();
        while let Ok(e) = rx.try_recv() {
            events.push(e);
        }
        assert!(!events.iter().any(|e| matches!(e, TermEvent::PtyWrite(_))), "nothing answered");
        theirs.set_nonblocking(true).unwrap();
        let mut buf = [0u8; 64];
        // The tab is already gone (the backend dropped in the thread): the stream may have ended (`Ok(0)`) or not
        // (`WouldBlock`), but no byte reached the program.
        let got = (&theirs).read(&mut buf);
        assert!(matches!(got, Ok(0)) || matches!(&got, Err(e) if e.kind() == ErrorKind::WouldBlock), "the program got {got:?}");
    }

    /// Live output that makes many events before anyone reads them (a full-screen program redrawing as the tab
    /// reconnects, while the IDE is still opening): the loop must not stop holding the terminal, or whoever locks it
    /// next (a resize, another tab) waits forever.
    #[test]
    fn many_events_before_anyone_reads_do_not_hold_the_terminal() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let settings = BackendSettings {
            remote: Some(RemoteSlot::new(Remote { data: ours, pid: None, size: None, control: Box::new(Fake) })),
            ..BackendSettings::default()
        };
        let backend = Backend::new(1, tx, settings).unwrap();
        let mut output = Vec::new();
        for i in 0..2000 {
            output.extend(format!("\x1b]0;titulo {i}\x07\x07linha {i}\r\n").into_bytes());
        }
        (&theirs).write_all(&output).unwrap();
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let end = Instant::now() + Duration::from_secs(10);
            while !backend.text(5).contains("linha 1999") && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = done_tx.send(backend.text(5));
        });
        let text = done_rx.recv_timeout(Duration::from_secs(15)).expect("the terminal stayed locked");
        assert!(text.contains("linha 1999"), "{text}");
        drop((rx, theirs));
    }

    struct Recorder(Arc<Mutex<Vec<(u16, u16)>>>);

    impl RemoteControl for Recorder {
        fn resize(&mut self, cols: u16, rows: u16) {
            self.0.lock().unwrap().push((cols, rows));
        }
        fn exit_code(&mut self) -> Option<i32> {
            None
        }
    }

    /// A terminal reattached at 100×30 keeps that size until the widget measures the area: a command before that
    /// (the font sync) does not shrink it to the provisional layout, and the program gets no resize to anything else.
    #[test]
    fn a_remote_terminal_keeps_its_size_until_measured() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let sizes = Arc::new(Mutex::new(Vec::new()));
        let control = Box::new(Recorder(sizes.clone()));
        let settings = BackendSettings {
            remote: Some(RemoteSlot::new(Remote { data: ours, pid: None, size: Some((100, 30)), control })),
            ..BackendSettings::default()
        };
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut backend = Backend::new(1, tx, settings).unwrap();
        let cell = iced::Size::new(8.4, 17.0);
        backend.fit_layout(cell);
        backend.handle(crate::backend::Command::Resize(None, Some(cell)));
        std::thread::sleep(Duration::from_millis(200));
        assert!(sizes.lock().unwrap().iter().all(|s| *s == (100, 30)), "{:?}", sizes.lock().unwrap());
        backend.handle(crate::backend::Command::Resize(Some(iced::Size::new(8.0 * 50.0 + 8.0, 17.0 * 20.0)), None));
        let end = Instant::now() + Duration::from_secs(5);
        while sizes.lock().unwrap().last() != Some(&(50, 20)) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(sizes.lock().unwrap().last(), Some(&(50, 20)), "the widget's size goes to the program");
        drop(theirs);
    }
}
