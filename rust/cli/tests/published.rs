// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! An agent without a clone asks about a repository of a team server.
use freecg_contracts::RECOVERY_SCOPE;
use freecg_sync::hash;
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread::{self, JoinHandle},
};

const SECRET: &str = "team-secret";

fn git(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(repo)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// The index that `freecg index` makes of a commit.
fn index(repo: &Path, cache: &Path) -> Vec<u8> {
    fs::create_dir(cache).unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_freecg"))
        .arg("index")
        .arg("--repo")
        .arg(repo)
        .arg("--cache")
        .arg(cache)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
    let local = fs::read_dir(cache.join("freecg-local-v1")).unwrap();
    let found: Vec<PathBuf> = local
        .map(|e| e.unwrap().path().join("baseline.sqlite"))
        .filter(|p| p.is_file())
        .collect();
    fs::read(&found[0]).unwrap()
}

/// Zstandard without compression.
fn zstd(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x28, 0xb5, 0x2f, 0xfd, 0, 0x58];
    let parts: Vec<_> = data.chunks(100_000).collect();
    for (i, part) in parts.iter().enumerate() {
        let head = (part.len() as u32) << 3 | u32::from(i + 1 == parts.len());
        out.extend(&head.to_le_bytes()[..3]);
        out.extend(*part);
    }
    out
}

/// Speaks the protocol of freecg-server until it is dropped.
struct Server {
    port: u16,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    fn start(port: u16, repo: &Path, generation: u64, index: Vec<u8>) -> Self {
        let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let (ended, repo) = (stop.clone(), repo.to_owned());
        let commit = git(&repo, &["rev-parse", "HEAD"]);
        let thread = thread::spawn(move || {
            for stream in listener.incoming() {
                if ended.load(Ordering::SeqCst) {
                    return;
                }
                let mut stream = BufReader::new(stream.unwrap());
                let mut line = String::new();
                let Ok(1..) = stream.read_line(&mut line) else {
                    continue;
                };
                let frame: Value = serde_json::from_str(&line).unwrap();
                let request = &frame["request"];
                let mut bytes = Vec::new();
                let reply = match request["op"].as_str().unwrap() {
                    _ if frame["token"] != SECRET => json!({"error": "request rejected"}),
                    "list" => json!([{"repository": "shop", "generation": generation}]),
                    "index" => {
                        if request["send"] == true {
                            bytes = zstd(&index);
                        }
                        json!({"commit": commit, "scope": RECOVERY_SCOPE, "size": index.len(),
                            "sha256": hash(&index)})
                    }
                    "source" if request["path"] != "large.ts" => {
                        let path = request["path"].as_str().unwrap();
                        let text = fs::read_to_string(repo.join(path)).unwrap();
                        json!({"path": path, "content": text, "sha256": hash(text.as_bytes())})
                    }
                    _ => json!({"error": "request rejected"}),
                };
                let _ = writeln!(stream.get_mut(), "{reply}");
                let _ = stream.get_mut().write_all(&bytes);
            }
        });
        Self {
            port,
            stop,
            thread: Some(thread),
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = std::net::TcpStream::connect(("127.0.0.1", self.port));
        let _ = self.thread.take().unwrap().join();
    }
}

/// Answers of one new agent session in a folder that is no checkout.
fn ask(root: &Path, port: u16, token: &str, calls: &[(&str, Value)]) -> Vec<String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_freecg"))
        .current_dir(root.join("empty"))
        .args(["mcp", "--repository", "shop", "--port", &port.to_string()])
        .arg("--cache")
        .arg(root.join("cache"))
        .env("FREECG_TOKEN", token)
        .env("GIT_CEILING_DIRECTORIES", root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let answers = calls
        .iter()
        .map(|(tool, arguments)| {
            let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": {"name": format!("freecg_{tool}"), "arguments": arguments}});
            writeln!(input, "{call}").unwrap();
            let mut line = String::new();
            output.read_line(&mut line).unwrap();
            let reply: Value = serde_json::from_str(&line).unwrap();
            let text = &reply["result"]["content"][0]["text"];
            text.as_str().unwrap().to_owned()
        })
        .collect();
    drop(input);
    child.wait().unwrap();
    answers
}

#[test]
fn answers_without_a_clone() {
    let root = std::env::temp_dir().join(format!("freecg-published-{}", std::process::id()));
    let repo = root.join("shop");
    for folder in ["shop", "empty", "cache"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    git(&repo, &["init", "-q", "-b", "main"]);
    let price = |name: &str| {
        format!("export function {name}() {{\n  return 1;\n}}\nexport function run() {{\n  return {name}();\n}}\n")
    };
    fs::write(repo.join("a.ts"), price("oldPrice")).unwrap();
    let large = "// Text.\n".repeat(200) + "export function lateRow() {\n  return 2;\n}\n";
    fs::write(repo.join("large.ts"), large).unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "one"]);

    let server = Server::start(0, &repo, 1, index(&repo, &root.join("one")));
    let port = server.port;
    let explore = |query: &str| ("explore", json!({ "query": query }));
    let search = |query: &str| ("search", json!({ "query": query }));
    let elsewhere = ("search", json!({"query": "run", "projectPath": root}));
    let found = ask(
        &root,
        port,
        SECRET,
        &[
            explore("oldPrice"),
            ("callers", json!({"symbol": "oldPrice"})),
            explore("lateRow"),
            ("status", json!({})),
            elsewhere,
        ],
    );
    assert!(found[0].starts_with("Published version of `shop`, generation 1"));
    assert!(found[0].contains("return oldPrice();"), "{}", found[0]);
    assert!(!found[0].contains("working tree"), "{}", found[0]);
    assert!(found[1].contains("run"), "{}", found[1]);
    // The server does not give the text of this file. The rest is still an answer.
    assert!(found[2].contains("large.ts"), "{}", found[2]);
    assert!(!found[3].contains("**Checkout:**"), "{}", found[3]);
    // A path that the agent names is never answered from another place.
    assert!(found[4].contains("no Git checkout"), "{}", found[4]);

    let refused = ask(&root, port, "wrong", &[search("oldPrice")]);
    assert!(refused[0].contains("rejected"), "{}", refused[0]);
    drop(server);

    // The next publication takes the place of the kept one.
    fs::write(repo.join("a.ts"), price("newPrice")).unwrap();
    git(&repo, &["commit", "-qam", "two"]);
    let server = Server::start(port, &repo, 2, index(&repo, &root.join("two")));
    let found = ask(&root, port, SECRET, &[explore("newPrice")]);
    assert!(found[0].contains("generation 2"), "{}", found[0]);
    assert!(found[0].contains("return newPrice();"), "{}", found[0]);
    drop(server);

    // Nobody answers there now.
    let found = ask(
        &root,
        port,
        SECRET,
        &[search("newPrice"), explore("newPrice")],
    );
    assert!(found[0].contains("does not answer now"), "{}", found[0]);
    assert!(found[0].contains("a.ts:1"), "{}", found[0]);
    assert!(found[1].contains("does not answer, and"), "{}", found[1]);
    fs::remove_dir_all(root).unwrap();
}
