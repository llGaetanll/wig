use std::io::BufRead;
use std::io::BufReader;
use std::io::Write;
use std::os::unix::net::UnixStream;

use crate::error::Error;
use crate::request::Request;
use crate::response::Response;
use crate::socket;

pub fn send(request: &Request) -> Result<Response, Error> {
    let path = socket::path();
    let failed = |err| Error::Socket {
        socket: path.clone(),
        err,
    };

    let mut stream = UnixStream::connect(&path).map_err(|_| Error::NotRunning {
        socket: path.clone(),
    })?;

    let mut line = serde_json::to_string(request).map_err(Error::Malformed)?;
    line.push('\n');
    stream.write_all(line.as_bytes()).map_err(failed)?;

    let mut reply = String::new();
    BufReader::new(stream)
        .read_line(&mut reply)
        .map_err(failed)?;

    serde_json::from_str(&reply).map_err(Error::Malformed)
}
