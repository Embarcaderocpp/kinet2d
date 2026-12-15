use crate::map::Map;
use alloc::string::String;
use core::time::Duration;
use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
};

/// Локальный сервер редактора. Отдаёт только сгенерированный документ из памяти.
pub struct EditorServer {
    listener: TcpListener,
    page: String,
}

impl EditorServer {
    /// Слушает 127.0.0.1. При порте 0 свободный порт выбирает ОС.
    pub fn bind(port: u16, map: &Map) -> io::Result<Self> {
        Self::from_html(port, super::html(map))
    }

    /// Отдаёт автономную страницу из памяти через тот же локальный HTTP-сервер.
    pub fn from_html(port: u16, page: String) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
        Ok(Self { listener, page })
    }

    /// Адрес запущенного сервера.
    pub fn address(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Обслуживает запросы до завершения процесса или ошибки слушателя.
    pub fn run(&self) -> io::Result<()> {
        for connection in self.listener.incoming() {
            let stream = match connection {
                Ok(stream) => stream,
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::Interrupted | io::ErrorKind::ConnectionAborted
                    ) =>
                {
                    continue
                }
                Err(e) => return Err(e),
            };
            // Клиент может закрыть вкладку до получения ответа.
            if let Err(e) = self.respond(stream) {
                if !matches!(
                    e.kind(),
                    io::ErrorKind::BrokenPipe
                        | io::ErrorKind::ConnectionReset
                        | io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                ) {
                    std::eprintln!("HTTP: {e}");
                }
            }
        }
        Ok(())
    }

    fn respond(&self, mut stream: TcpStream) -> io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let mut buf = [0; 8192];
        let mut used = 0;
        let mut complete = false;
        while used < buf.len() {
            let count = stream.read(&mut buf[used..])?;
            if count == 0 {
                return Ok(());
            }
            let start = used.saturating_sub(3);
            used += count;
            if buf[start..used].windows(4).any(|s| s == b"\r\n\r\n") {
                complete = true;
                break;
            }
        }
        let request = &buf[..used];
        let line = request.split(|&b| b == b'\n').next().unwrap_or_default();
        let mut words = core::str::from_utf8(line)
            .unwrap_or_default()
            .split_ascii_whitespace();
        let method = words.next();
        let path = words.next().and_then(|path| path.split('?').next());
        let (status, body) = if !complete {
            ("431 Request Header Fields Too Large", "")
        } else if !matches!(method, Some("GET" | "HEAD")) {
            ("405 Method Not Allowed", "")
        } else if matches!(path, Some("/" | "/index.html")) {
            ("200 OK", self.page.as_str())
        } else {
            ("404 Not Found", "")
        };
        write!(
            stream,
            "HTTP/1.1 {status}\r\n\
             Content-Type: text/html; charset=utf-8\r\n\
             Content-Length: {}\r\n\
             Cache-Control: no-store\r\n\
             Allow: GET, HEAD\r\n\
             Connection: close\r\n\r\n",
            body.len()
        )?;
        if method != Some("HEAD") {
            stream.write_all(body.as_bytes())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn loopback_only_serves_the_in_memory_page() {
        let map = crate::gui::demo();
        let server = EditorServer::bind(0, &map).unwrap();
        let address = server.address().unwrap();
        assert!(address.ip().is_loopback());
        for (request, status, has_body) in [
            ("GET /", "200 OK", true),
            ("GET /index.html?demo", "200 OK", true),
            ("HEAD /", "200 OK", false),
            ("GET /Cargo.toml", "404 Not Found", false),
            ("POST /", "405 Method Not Allowed", false),
        ] {
            thread::scope(|scope| {
                let mut client = TcpStream::connect(address).unwrap();
                scope.spawn(|| {
                    let (stream, _) = server.listener.accept().unwrap();
                    server.respond(stream).unwrap();
                });
                write!(client, "{request} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
                let mut response = String::new();
                client.read_to_string(&mut response).unwrap();
                let (header, body) = response.split_once("\r\n\r\n").unwrap();
                assert_eq!(
                    header.lines().next().unwrap().strip_prefix("HTTP/1.1 "),
                    Some(status)
                );
                assert_eq!(body, if has_body { &server.page } else { "" });
            });
        }
    }
}
