//! Shared HTTP and archive fixtures for `pathfinder-updater` integration suites.

use flate2::Compression;
use flate2::write::GzEncoder;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Cursor;
use std::io::Write;
use std::net::TcpListener;
use std::thread::JoinHandle;
use zip::write::SimpleFileOptions;

pub type MockRoute = (String, String, Vec<u8>);

/// Serves exactly one response per route in order and then exits.
pub fn spawn_mock_http_server(routes: Vec<MockRoute>) -> (String, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("read mock server address");
    let base_url = format!("http://{address}");

    let handle = std::thread::spawn(move || {
        for _ in 0..routes.len() {
            let (mut stream, _) = listener.accept().expect("accept mock request");
            let mut reader = BufReader::new(stream.try_clone().expect("clone mock stream"));
            let mut request_line = String::new();
            reader
                .read_line(&mut request_line)
                .expect("read request line");

            loop {
                let mut header = String::new();
                if reader.read_line(&mut header).unwrap_or(0) == 0 || header.trim().is_empty() {
                    break;
                }
            }

            let path = request_line.split_whitespace().nth(1).unwrap_or("/");
            let (_, content_type, body) = routes
                .iter()
                .find(|(route_path, _, _)| route_path == path)
                .unwrap_or_else(|| panic!("unexpected mock request path: {path}"));
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );

            stream
                .write_all(response.as_bytes())
                .expect("write mock header");
            stream.write_all(body).expect("write mock body");
        }
    });

    (base_url, handle)
}

pub fn make_zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut archive = zip::ZipWriter::new(&mut cursor);
        for (name, content) in entries {
            archive
                .start_file(*name, SimpleFileOptions::default())
                .expect("start zip entry");
            archive.write_all(content).expect("write zip entry");
        }
        archive.finish().expect("finish zip archive");
    }
    cursor.into_inner()
}

pub fn make_tar_gz_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let encoder = GzEncoder::new(Vec::new(), Compression::default());
    let mut builder = tar::Builder::new(encoder);

    for (name, content) in entries {
        let mut header = tar::Header::new_gnu();
        header.set_size(content.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder
            .append_data(&mut header, *name, *content)
            .expect("append tar entry");
    }

    let encoder = builder.into_inner().expect("finish tar archive");
    encoder.finish().expect("finish gzip stream")
}
