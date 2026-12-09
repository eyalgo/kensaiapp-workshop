//! The test build's way in: the page and its command endpoint on the loopback address, so the
//! browser layers reach the real core without a window (ADR-0009, QC-28). It carries each command
//! to `Desk::handle` and never to the Tauri handlers (QC-6).

use std::io::{Cursor, Write};
use std::sync::Arc;
use std::thread;

use include_dir::{Dir, include_dir};
use ka_desk_core::{Command, Desk};
use tiny_http::{Header, Method, Request, Response, Server};

/// The test page, embedded when the crate compiles, so the bridge reads no file at run time.
static PAGE: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../web/dist-test-bridge");

/// The loopback address the bridge listens on; the port is the system's to choose.
const LISTEN_ON: &str = "127.0.0.1:0";
/// The one path that carries a command.
const COMMAND_PATH: &str = "/command";
/// The page every unknown path answers.
const INDEX: &str = "index.html";
/// What the program prints once it serves, followed by the page's address.
const ADDRESS_LINE: &str = "ka-desk test bridge: ";

type Failure = Box<dyn std::error::Error + Send + Sync>;

/// Serves the page and the command endpoint until the process ends.
pub fn serve(desk: Arc<Desk>) -> std::io::Result<()> {
    let server = Server::http(LISTEN_ON).map_err(std::io::Error::other)?;
    let port = server
        .server_addr()
        .to_ip()
        .map(|address| address.port())
        .ok_or_else(|| std::io::Error::other("the bridge did not bind an address"))?;
    // Printed and flushed only now that the listener is bound.
    let mut out = std::io::stdout().lock();
    writeln!(out, "{ADDRESS_LINE}http://127.0.0.1:{port}/")?;
    out.flush()?;
    drop(out);

    // One thread per request: a `read_view` that carries an `after` is held until the view moves.
    for request in server.incoming_requests() {
        let desk = Arc::clone(&desk);
        thread::spawn(move || {
            let _ = answer(&desk, request);
        });
    }
    Ok(())
}

/// Answers one request: a command, or a file of the page.
fn answer(desk: &Desk, mut request: Request) -> Result<(), Failure> {
    let response = if request.method() == &Method::Post && url_path(&request) == COMMAND_PATH {
        let mut body = String::new();
        request.as_reader().read_to_string(&mut body)?;
        command_response(desk, &body)
    } else {
        file_response(&url_path(&request))
    };
    request.respond(response)?;
    Ok(())
}

/// The request's path, without a query.
fn url_path(request: &Request) -> String {
    let url = request.url();
    url.split('?').next().unwrap_or(url).to_owned()
}

/// A command that parses runs on the desk; one that does not is refused at the boundary.
fn command_response(desk: &Desk, body: &str) -> Response<Cursor<Vec<u8>>> {
    match serde_json::from_str::<Command>(body) {
        Ok(command) => match serde_json::to_vec(&desk.handle(command)) {
            Ok(reply) => with_type(Response::from_data(reply), "application/json"),
            Err(_) => Response::from_data(Vec::new()).with_status_code(500),
        },
        Err(_) => Response::from_data(Vec::new()).with_status_code(400),
    }
}

/// A file of the embedded page; an unknown path answers the index.
fn file_response(path: &str) -> Response<Cursor<Vec<u8>>> {
    let wanted = path.trim_start_matches('/');
    let file = PAGE.get_file(wanted).or_else(|| PAGE.get_file(INDEX));
    match file {
        Some(file) => {
            let kind = content_type(file.path().extension().and_then(|ext| ext.to_str()));
            with_type(Response::from_data(file.contents().to_vec()), kind)
        }
        None => Response::from_data(Vec::new()).with_status_code(404),
    }
}

/// The media type of a file of the page, by its extension.
fn content_type(extension: Option<&str>) -> &'static str {
    match extension {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        Some("png") => "image/png",
        _ => "application/octet-stream",
    }
}

fn with_type(response: Response<Cursor<Vec<u8>>>, kind: &str) -> Response<Cursor<Vec<u8>>> {
    match Header::from_bytes("Content-Type", kind) {
        Ok(header) => response.with_header(header),
        Err(()) => response,
    }
}
