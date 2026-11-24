use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub const PORT: u16 = 47820;
const MAX_HEAD: usize = 8192;
const MAX_CONNECTIONS: usize = 16;
const DEADLINE: Duration = Duration::from_secs(5);
const IDLE: Duration = Duration::from_millis(50);

pub struct Reply {
    pub status: &'static str,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn ok(kind: impl Into<String>, body: Vec<u8>) -> Self {
        Self { status: "200 OK", headers: vec![("Content-Type", kind.into())], body }
    }

    pub fn status(status: &'static str) -> Self {
        Self { status, headers: Vec::new(), body: Vec::new() }
    }
}

pub fn request(head: &str, port: u16) -> Result<&str, &'static str> {
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (Some(method), Some(target), Some(version), None) = (first.next(), first.next(), first.next(), first.next())
    else {
        return Err("400 Bad Request");
    };
    if !version.starts_with("HTTP/1.") || !target.starts_with('/') {
        return Err("400 Bad Request");
    }
    let hosts: Vec<&str> = lines
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.split_once(':'))
        .filter(|(name, _)| name.trim().eq_ignore_ascii_case("host"))
        .map(|(_, value)| value.trim())
        .collect();
    let allowed = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    if hosts.len() != 1 || !allowed.iter().any(|a| a.eq_ignore_ascii_case(hosts[0])) {
        return Err("403 Forbidden");
    }
    if method != "GET" {
        return Err("405 Method Not Allowed");
    }
    Ok(target.split(['?', '#']).next().unwrap_or("/"))
}

pub fn safe_path(path: &str) -> bool {
    path.starts_with('/')
        && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
        && !path.split('/').any(|part| part == "..")
}

fn serve(mut stream: TcpStream, port: u16, handler: &(dyn Fn(&str) -> Reply + Send + Sync)) -> io::Result<()> {
    let deadline = Instant::now() + DEADLINE;
    let left = || {
        deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| io::Error::from(io::ErrorKind::TimedOut))
    };
    stream.set_nonblocking(false)?;
    let mut head = Vec::new();
    let mut buf = [0; 1024];
    let end = loop {
        if let Some(at) = head.windows(4).position(|w| w == b"\r\n\r\n") {
            break Some(at);
        }
        if head.len() > MAX_HEAD {
            break None;
        }
        stream.set_read_timeout(Some(left()?))?;
        match stream.read(&mut buf)? {
            0 => return Ok(()),
            n => head.extend_from_slice(&buf[..n]),
        }
    };
    let reply = match end {
        None => Reply::status("431 Request Header Fields Too Large"),
        Some(end) => match request(&String::from_utf8_lossy(&head[..end]), port) {
            Ok(path) => handler(path),
            Err(status) => Reply::status(status),
        },
    };
    let mut out = format!(
        "HTTP/1.1 {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\
         Referrer-Policy: no-referrer\r\nConnection: close\r\n",
        reply.status,
        reply.body.len()
    );
    for (name, value) in &reply.headers {
        out.push_str(&format!("{name}: {value}\r\n"));
    }
    out.push_str("\r\n");
    stream.set_write_timeout(Some(left()?))?;
    stream.write_all(out.as_bytes())?;
    stream.write_all(&reply.body)?;
    stream.flush()
}

struct Slot(Arc<AtomicUsize>);

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

pub struct Server {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    pub fn start(port: u16, handler: impl Fn(&str) -> Reply + Send + Sync + 'static) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
        listener.set_nonblocking(true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let handler = Arc::new(handler);
        let open = Arc::new(AtomicUsize::new(0));
        let flag = stop.clone();
        let thread = thread::spawn(move || {
            while !flag.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) if open.load(Ordering::SeqCst) < MAX_CONNECTIONS => {
                        open.fetch_add(1, Ordering::SeqCst);
                        let slot = Slot(open.clone());
                        let handler = handler.clone();
                        thread::spawn(move || {
                            let _slot = slot;
                            serve(stream, port, &*handler)
                        });
                    }
                    Ok(_) => {}
                    Err(_) => thread::sleep(IDLE),
                }
            }
        });
        Ok(Self { stop, thread: Some(thread) })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::Shutdown;

    use super::*;

    fn start() -> (Server, u16) {
        let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap().local_addr().unwrap().port();
        let server = Server::start(port, |path| match path {
            "/state" => Reply::ok("application/json", b"{\"phase\":\"hidden\"}".to_vec()),
            "/" => Reply { headers: vec![("Location", "/overlay".into())], ..Reply::status("302 Found") },
            _ => Reply::status("404 Not Found"),
        })
        .unwrap();
        (server, port)
    }

    fn send(port: u16, text: &str) -> String {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        stream.write_all(text.as_bytes()).unwrap();
        stream.shutdown(Shutdown::Write).unwrap();
        let mut out = String::new();
        stream.read_to_string(&mut out).unwrap();
        out
    }

    fn closed(stream: &mut TcpStream, wait: Duration) -> bool {
        stream.set_read_timeout(Some(wait)).unwrap();
        let mut buf = [0; 64];
        match stream.read(&mut buf) {
            Ok(n) => n == 0,
            Err(e) => !matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut),
        }
    }

    #[test]
    fn checks_the_request() {
        let ok = |host: &str| format!("GET /state?x=1 HTTP/1.1\r\nHost: {host}\r\nAccept: */*");
        assert_eq!(request(&ok("127.0.0.1:47820"), PORT), Ok("/state"));
        assert_eq!(request(&ok("LOCALHOST:47820"), PORT), Ok("/state"));
        assert_eq!(request("GET / HTTP/1.0\r\nhost:localhost:47820", PORT), Ok("/"));
        for host in ["evil.test:47820", "127.0.0.1", "localhost", "127.0.0.1:47821", "0.0.0.0:47820", "[::1]:47820", ""]
        {
            assert_eq!(request(&ok(host), PORT), Err("403 Forbidden"), "{host}");
        }
        assert_eq!(request("GET / HTTP/1.1\r\nAccept: */*", PORT), Err("403 Forbidden"));
        assert_eq!(request("GET / HTTP/1.1\r\nHost: localhost:47820\r\nHost: evil.test", PORT), Err("403 Forbidden"));
        for method in ["POST", "HEAD", "OPTIONS"] {
            let head = format!("{method} /state HTTP/1.1\r\nHost: localhost:47820");
            assert_eq!(request(&head, PORT), Err("405 Method Not Allowed"), "{method}");
        }
        for bad in ["GET /", "GET http://evil.test/ HTTP/1.1", "GET / SPDY/3", "GET  / HTTP/1.1", ""] {
            assert_eq!(request(bad, PORT), Err("400 Bad Request"), "{bad}");
        }
    }

    #[test]
    fn checks_the_path() {
        for ok in ["/_app/immutable/entry/start.Ab-1_c.js", "/overlay", "/favicon.svg"] {
            assert!(safe_path(ok), "{ok}");
        }
        for bad in ["/_app/../../etc/passwd", "/_app/..", "/_app/%2e%2e/x", "/_app\\x", "_app/x", "/a b"] {
            assert!(!safe_path(bad), "{bad}");
        }
    }

    #[test]
    fn serves_only_on_localhost() {
        let (server, port) = start();
        let host = format!("127.0.0.1:{port}");
        let state = send(port, &format!("GET /state HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        assert!(state.starts_with("HTTP/1.1 200 OK\r\n"), "{state}");
        assert!(state.ends_with("\r\n\r\n{\"phase\":\"hidden\"}"), "{state}");
        assert!(state.contains("Content-Length: 18\r\n") && state.contains("Content-Type: application/json\r\n"));
        assert!(!state.to_lowercase().contains("access-control"));
        let moved = send(port, &format!("GET / HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n"));
        assert!(moved.starts_with("HTTP/1.1 302 Found\r\n") && moved.contains("Location: /overlay\r\n"), "{moved}");
        let refused = send(port, "GET /state HTTP/1.1\r\nHost: evil.test\r\n\r\n");
        assert!(refused.starts_with("HTTP/1.1 403 Forbidden\r\n") && !refused.contains("phase"), "{refused}");
        let head = send(port, &format!("HEAD /state HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        assert!(head.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"), "{head}");
        assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_err());
        drop(server);
        assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    }

    #[test]
    fn drops_connections_above_the_cap() {
        let (_server, port) = start();
        let mut idle: Vec<TcpStream> =
            (0..MAX_CONNECTIONS).map(|_| TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap()).collect();
        let mut extra = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        assert!(closed(&mut extra, Duration::from_secs(2)));
        assert!(!closed(&mut idle[0], Duration::from_millis(100)));
        drop(idle);
        thread::sleep(IDLE * 4);
        let state = send(port, &format!("GET /state HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n"));
        assert!(state.starts_with("HTTP/1.1 200 OK\r\n"), "{state}");
    }

    #[test]
    fn closes_a_slow_request_at_the_deadline() {
        let (_server, port) = start();
        let start = Instant::now();
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        stream.write_all(b"GET /state HTTP/1.1\r\n").unwrap();
        while !closed(&mut stream, Duration::from_millis(400)) {
            assert!(start.elapsed() < DEADLINE * 2, "the server kept the request open");
            let _ = stream.write_all(b"X");
        }
        assert!(start.elapsed() >= DEADLINE - Duration::from_millis(100), "{:?}", start.elapsed());
    }
}
