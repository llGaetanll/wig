use std::collections::HashMap;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Write;
use std::os::unix::net::UnixListener;
use std::os::unix::net::UnixStream;
use std::sync::mpsc;

use tracing::error;
use tracing::info;
use tracing::warn;
use wig_backend::Backend;
use wig_eval::Program;
use wig_gtk::GtkBackend;
use wig_ir::Store;
use wig_layout::layout;

use crate::error::Error;
use crate::request::Request;
use crate::response::Response;
use crate::socket;

type Message = (Request, mpsc::Sender<Response>);

pub struct Daemon {
    store: Store,
    loaded: HashMap<String, GtkBackend>,
}

impl Daemon {
    pub fn new(store: Store) -> Self {
        Self {
            store,
            loaded: HashMap::new(),
        }
    }

    pub fn run(self) -> Result<(), Error> {
        gtk::init().map_err(Error::Gtk)?;

        let listener = listen()?;
        let (sender, receiver) = async_channel::unbounded::<Message>();

        std::thread::spawn(move || accept(&listener, &sender));

        let mut daemon = self;
        gtk::glib::MainContext::default().spawn_local(async move {
            while let Ok((request, reply)) = receiver.recv().await {
                let response = daemon.handle(request);
                let _ = reply.send(response);
            }
        });

        info!(socket = %socket::path().display(), "daemon listening");
        gtk::main();

        Ok(())
    }

    pub fn handle(&mut self, request: Request) -> Response {
        match request {
            Request::Load { name } => match self.load(&name) {
                Ok(()) => Response::Done,
                Err(reason) => Response::Failed(reason),
            },
            Request::Unload { name } => match self.loaded.remove(&name) {
                Some(backend) => {
                    backend.close();
                    info!(name, "unloaded");

                    Response::Done
                }
                None => Response::Failed(format!("{name} is not loaded")),
            },
            Request::Loaded => {
                let mut names: Vec<String> = self.loaded.keys().cloned().collect();
                names.sort();

                Response::Loaded(names)
            }
        }
    }

    fn load(&mut self, name: &str) -> Result<(), String> {
        let ir = self.store.get(name).map_err(|err| err.to_string())?;
        let program = Program::new(ir.definitions).map_err(|err| err.to_string())?;
        let tree = program.node(&ir.entry).map_err(|err| err.to_string())?;
        let placed = layout(&tree).map_err(|err| err.to_string())?;

        let backend = match self.loaded.get_mut(name) {
            Some(backend) => backend,
            None => {
                let backend = GtkBackend::new().map_err(|err| err.to_string())?;
                self.loaded.entry(name.to_owned()).or_insert(backend)
            }
        };

        backend.render(&placed);
        info!(name, "loaded");

        Ok(())
    }
}

fn listen() -> Result<UnixListener, Error> {
    let path = socket::path();

    if path.exists() {
        if UnixStream::connect(&path).is_ok() {
            return Err(Error::Running { socket: path });
        }

        warn!(socket = %path.display(), "removing a stale socket");
        let _ = std::fs::remove_file(&path);
    }

    UnixListener::bind(&path).map_err(|err| Error::Socket { socket: path, err })
}

fn accept(listener: &UnixListener, sender: &async_channel::Sender<Message>) {
    for stream in listener.incoming() {
        let stream = match stream {
            Ok(stream) => stream,
            Err(err) => {
                error!(%err, "connection refused");
                continue;
            }
        };

        if let Err(err) = answer(stream, sender) {
            warn!(%err, "a client went unanswered");
        }
    }
}

fn answer(stream: UnixStream, sender: &async_channel::Sender<Message>) -> std::io::Result<()> {
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line)?;

    if line.is_empty() {
        return Ok(());
    }

    let response = match serde_json::from_str::<Request>(&line) {
        Ok(request) => {
            let (reply, replied) = mpsc::channel();

            match sender.send_blocking((request, reply)) {
                Ok(()) => replied
                    .recv()
                    .unwrap_or_else(|_| Response::Failed("the daemon stopped".into())),
                Err(_) => Response::Failed("the daemon stopped".into()),
            }
        }
        Err(err) => Response::Failed(format!("a request did not parse: {err}")),
    };

    let mut text = serde_json::to_string(&response).map_err(std::io::Error::other)?;
    text.push('\n');
    (&stream).write_all(text.as_bytes())
}
