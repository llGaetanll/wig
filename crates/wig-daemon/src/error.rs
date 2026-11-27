use std::path::PathBuf;

#[derive(Debug)]
pub enum Error {
    Gtk(gtk::glib::BoolError),
    Running {
        socket: PathBuf,
    },
    NotRunning {
        socket: PathBuf,
    },
    Socket {
        socket: PathBuf,
        err: std::io::Error,
    },
    Malformed(serde_json::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Gtk(err) => write!(f, "gtk failed to start: {err}"),
            Self::Running { socket } => {
                write!(f, "a daemon already answers on {}", socket.display())
            }
            Self::NotRunning { socket } => write!(
                f,
                "no daemon answers on {}; start one with wig daemon",
                socket.display()
            ),
            Self::Socket { socket, err } => write!(f, "{}: {err}", socket.display()),
            Self::Malformed(err) => write!(f, "a message did not parse: {err}"),
        }
    }
}

impl std::error::Error for Error {}
