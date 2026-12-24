//! The seam, exercised against a stand-in for GitHub on this machine: a real socket, real HTTP,
//! real JSON, and a record of exactly what was sent. Nothing here touches an account.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use il_transport::github::GitHub;
use il_transport::{Repo, Transport, TransportError, MAX_FILE_BYTES};

#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    body: String,
}

struct Mock {
    base: String,
    seen: Arc<Mutex<Vec<Seen>>>,
}

type Counts = Arc<Mutex<HashMap<String, usize>>>;

fn mock() -> Mock {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind a local port");
    let base = format!("http://{}", listener.local_addr().expect("address"));
    let seen: Arc<Mutex<Vec<Seen>>> = Arc::new(Mutex::new(Vec::new()));
    let counts: Counts = Arc::new(Mutex::new(HashMap::new()));

    let log = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let log = log.clone();
            let counts = counts.clone();
            std::thread::spawn(move || {
                let _ = serve(stream, log, counts);
            });
        }
    });

    Mock { base, seen }
}

fn serve(mut stream: TcpStream, log: Arc<Mutex<Vec<Seen>>>, counts: Counts) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();

    let mut length = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim_end().to_string();
        if line.is_empty() {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; length];
    if length > 0 {
        reader.read_exact(&mut body)?;
    }
    let body = String::from_utf8_lossy(&body).to_string();

    log.lock().expect("log").push(Seen {
        method: method.clone(),
        path: path.clone(),
        body: body.clone(),
    });

    let (status, payload) = route(&method, &path, &body, &counts);
    let response = format!(
        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

fn route(method: &str, path: &str, body: &str, counts: &Counts) -> (u16, String) {
    let comments = "/repos/magdy-test/instinct-link-data/issues/7/comments";
    match (method, path) {
        ("GET", p) if p.starts_with(comments) => (
            200,
            r#"[
                {"id":100,"body":"أول رد\n\n<!--instinct-link-->\n","user":{"login":"magdy-test"},"created_at":"2026-12-24T10:00:00Z"},
                {"id":101,"body":"رسالة مني","user":{"login":"magdy-test"},"created_at":"2026-12-24T10:01:00Z"},
                {"id":102,"body":"رد تاني\n\n<!--instinct-link-->\n","user":{"login":"magdy-test"},"created_at":"2026-12-24T10:02:00Z"}
            ]"#
            .to_string(),
        ),
        ("POST", p) if p == comments => {
            let said = serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|value| value["body"].as_str().map(str::to_string))
                .unwrap_or_default();
            (
                201,
                format!(
                    r#"{{"id":103,"body":{},"user":{{"login":"magdy-test"}},"created_at":"2026-12-24T10:03:00Z"}}"#,
                    serde_json::to_string(&said).unwrap_or_default()
                ),
            )
        }
        ("PUT", p) if p.contains("/contents/files/7/existing.txt") => {
            let mut counts = counts.lock().expect("counts");
            let tries = counts.entry(p.to_string()).or_insert(0);
            *tries += 1;
            if *tries == 1 {
                (
                    422,
                    r#"{"message":"Invalid request. \"sha\" wasn't supplied."}"#.to_string(),
                )
            } else if body.contains("\"sha\":\"abc123\"") {
                (
                    201,
                    r#"{"content":{"download_url":"https://raw.example/existing.txt"}}"#.to_string(),
                )
            } else {
                (422, r#"{"message":"still no sha"}"#.to_string())
            }
        }
        ("GET", p) if p.contains("/contents/files/7/existing.txt") => {
            (200, r#"{"sha":"abc123"}"#.to_string())
        }
        ("PUT", p) if p.contains("/contents/files/7/") => (
            201,
            r#"{"content":{"download_url":"https://raw.example/notes.txt","html_url":"https://github.example/notes.txt"}}"#
                .to_string(),
        ),
        _ => (404, r#"{"message":"not found"}"#.to_string()),
    }
}

fn client(mock: &Mock) -> Box<dyn Transport> {
    Box::new(
        GitHub::new(Repo::new("magdy-test", "instinct-link-data"), "test-token")
            .with_api_base(&mock.base),
    )
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("il-transport-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir.join(name)
}

#[test]
fn polling_hands_back_the_whole_thread_and_only_what_is_new() {
    let mock = mock();
    let transport = client(&mock);

    let all = transport.fetch_new(7, None).expect("poll");
    let ids: Vec<u64> = all.iter().map(|message| message.id).collect();
    assert_eq!(ids, vec![100, 101, 102], "oldest first");
    assert_eq!(all[1].body, "رسالة مني");
    assert!(!all[0].from_me, "the marked comment is the Instinct's");
    assert_eq!(all[0].body, "أول رد", "the mark is stripped before the window sees it");
    assert!(all[1].from_me, "an unmarked comment is the person's own");

    let new = transport.fetch_new(7, Some(101)).expect("poll again");
    assert_eq!(new.len(), 1);
    assert_eq!(new[0].id, 102);
    assert_eq!(new[0].body, "رد تاني");
}

#[test]
fn sending_posts_one_comment_and_comes_back_as_mine() {
    let mock = mock();
    let transport = client(&mock);

    let sent = transport.send(7, "جاهز يا سوزي").expect("send");
    assert_eq!(sent.id, 103);
    assert_eq!(sent.body, "جاهز يا سوزي");
    assert!(sent.from_me);

    let seen = mock.seen.lock().expect("seen");
    let posts: Vec<&Seen> = seen.iter().filter(|entry| entry.method == "POST").collect();
    assert_eq!(posts.len(), 1, "one message, one comment");
    assert!(posts[0].path.ends_with("/issues/7/comments"));
    assert!(posts[0].body.contains("جاهز يا سوزي"));
}

#[test]
fn a_file_over_the_limit_is_refused_before_anything_is_uploaded() {
    let mock = mock();
    let transport = client(&mock);

    let path = scratch("big.bin");
    let file = std::fs::File::create(&path).expect("create");
    file.set_len(MAX_FILE_BYTES + 1).expect("sparse file");
    drop(file);

    let error = transport.upload_file(7, &path).expect_err("must refuse");
    match &error {
        TransportError::FileTooLarge { name, bytes } => {
            assert_eq!(name, "big.bin");
            assert_eq!(*bytes, MAX_FILE_BYTES + 1);
        }
        other => panic!("wrong error: {other:?}"),
    }
    assert!(error.user_message().contains("٢٥"));

    let seen = mock.seen.lock().expect("seen");
    assert!(
        !seen.iter().any(|entry| entry.method == "PUT"),
        "nothing was uploaded"
    );
}

#[test]
fn a_file_uploads_and_hands_back_a_link() {
    let mock = mock();
    let transport = client(&mock);

    let path = scratch("notes.txt");
    std::fs::write(&path, b"hello").expect("write");

    let attachment = transport.upload_file(7, &path).expect("upload");
    assert_eq!(attachment.name, "notes.txt");
    assert_eq!(attachment.url, "https://raw.example/notes.txt");
    assert_eq!(attachment.bytes, 5);

    let seen = mock.seen.lock().expect("seen");
    let put = seen.iter().find(|entry| entry.method == "PUT").expect("a PUT");
    assert!(put.path.contains("/contents/files/7/notes.txt"));
    assert!(put.body.contains("\"content\":"));
}

#[test]
fn a_name_that_already_exists_is_retried_with_its_sha() {
    let mock = mock();
    let transport = client(&mock);

    let path = scratch("existing.txt");
    std::fs::write(&path, b"second take").expect("write");

    let attachment = transport.upload_file(7, &path).expect("upload over the old one");
    assert_eq!(attachment.url, "https://raw.example/existing.txt");

    let seen = mock.seen.lock().expect("seen");
    let puts: Vec<&Seen> = seen
        .iter()
        .filter(|entry| entry.method == "PUT" && entry.path.contains("existing.txt"))
        .collect();
    assert_eq!(puts.len(), 2, "one refused, one with the sha");
    assert!(puts[1].body.contains("abc123"));
}

#[test]
fn a_missing_file_is_named_in_the_error() {
    let mock = mock();
    let transport = client(&mock);

    let error = transport
        .upload_file(7, std::path::Path::new("/tmp/il-transport-does-not-exist.bin"))
        .expect_err("must fail");
    assert!(matches!(error, TransportError::FileMissing { .. }), "{error:?}");
}
