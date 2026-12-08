//! What `thrall run` reads, in what order it refuses — and the whole foot,
//! once around, against a server that really speaks the protocol.

use super::serve;
use crate::channel::entries;
use crate::config;
use crate::test_support::server::{Dial, Server};
use crate::test_support::{Scratch, aside, mint, unwaited};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Write this box's tool document, offering one tool that echoes its input.
fn offering(root: &Path) {
    running(root, "cat");
}

/// The same, with the shell line the one offered tool runs.
fn running(root: &Path, script: &str) {
    std::fs::create_dir_all(root).expect("the root");
    let document = json!([{"name": "Echo",
                           "description": "echo the invocation's input",
                           "input_schema": {"type": "object"},
                           "command": ["/bin/sh", "-c", script]}]);
    std::fs::write(config::path(root), document.to_string()).expect("write");
}

/// File one channel under `root`, with a server standing at it that answers
/// the n-th dial with the n-th entry of `script`.
fn channel(root: &Path, leaf: &str, script: Vec<Value>) -> Server {
    let dir = entries::dir(root).join(leaf);
    mint::material(&dir);
    Server::start(
        &dir,
        crate::corpus::PROTOCOL,
        script.into_iter().map(|v| vec![v]).collect(),
    )
}

fn advertised() -> Value {
    json!({"ok": true, "kind": "advertised", "wrote": false})
}

fn refusal(said: &str) -> Value {
    json!({"ok": false, "error": said})
}

/// **The config is read first**, because a box with nothing to offer has
/// nothing to do and no reason to dial anything.
#[test]
fn a_box_with_no_tool_document_refuses_before_it_dials() {
    let scratch = Scratch::new();
    let said = serve(scratch.path(), &aside(), &unwaited());
    assert_eq!(said.code, 1);
    assert!(said.text.contains("tools.json"), "{}", said.text);
    assert!(said.text.contains("no tool config"), "{}", said.text);
    assert!(!said.text.contains("usage:"), "a failure carries no usage");
}

/// **Then the channels.** A box that can offer something and has nowhere to
/// offer it is told the shape of what is missing, and the verb that files
/// one.
#[test]
fn a_box_with_no_channel_is_told_the_shape_of_one() {
    let scratch = Scratch::new();
    offering(scratch.path());
    let said = serve(scratch.path(), &aside(), &unwaited());
    assert_eq!(said.code, 1);
    assert!(said.text.contains("holds no channel"), "{}", said.text);
    assert!(said.text.contains("ca.pem"), "{}", said.text);
    assert!(said.text.contains("client.key"), "{}", said.text);
    assert!(said.text.contains("thrall register <url>"), "{}", said.text);
    assert!(
        said.text
            .contains(&entries::dir(scratch.path()).display().to_string()),
        "{}",
        said.text
    );
}

/// Every channel's sentence comes back under its own name, and serving is never
/// a success: a foot is either serving or stopped.
#[test]
fn every_channel_that_stopped_answers_under_its_own_name() {
    let scratch = Scratch::new();
    offering(scratch.path());
    let _north = channel(scratch.path(), "north", vec![refusal("north stopped")]);
    let _south = channel(scratch.path(), "south", vec![refusal("south stopped")]);
    let said = serve(scratch.path(), &aside(), &unwaited());
    assert_eq!(said.code, 1);
    assert_eq!(
        said.text,
        "thrall: north: north stopped\nsouth: south stopped"
    );
}

/// **The whole foot, once around.** A server hands this box an invocation for
/// a tool the operator's document enables; the tool runs here; and what comes
/// back over the wire is what the command actually printed. Every leg is real:
/// a real mTLS channel, a real version preface, a real child process.
///
/// The read is one the test holds open, as a server does: the job is written
/// on it, and once its capture has been posted the read is ended the way a
/// newer activation ends one — which is the sentence this foot stops on.
#[test]
fn a_foot_advertises_is_invoked_and_answers_with_what_ran() {
    let scratch = Scratch::new();
    offering(scratch.path());
    let dir = entries::dir(scratch.path()).join("server");
    mint::material(&dir);
    let (frames, read) = std::sync::mpsc::channel();
    let receipt = json!({"ok": true, "kind": "routed", "invocation": "i-1",
                         "capture": {"stdout": "", "stderr": "", "exit_code": 0}});
    let script = vec![
        Dial::one(advertised()),
        Dial::Held(Arc::new(Mutex::new(read))),
        // A run is one post or several, by how the child's exit and its
        // output raced; every one of them is answered.
        Dial::run(vec![receipt; 4]),
    ];
    let server = Server::scripted(&dir, script);
    let gestures = || -> Vec<Value> {
        let heard = server.heard().into_iter();
        heard.filter(|v| v.get("op").is_some()).collect()
    };
    let root = scratch.path().to_path_buf();
    let serving = std::thread::spawn(move || serve(&root, &aside(), &unwaited()));
    let work = json!({"ok": true, "kind": "invocations",
                      "rows": [{"invocation": "i-1", "tool": "Echo",
                                "input": {"command": "echo hi"}}]});
    frames.send(Some(work)).expect("the read is held");
    let patience = Instant::now() + Duration::from_secs(10);
    while !gestures().iter().any(|post| post.get("capture").is_some()) {
        assert!(Instant::now() < patience, "timed out waiting for the post");
        std::thread::sleep(Duration::from_millis(5));
    }
    let over = json!({"ok": true, "kind": "invocations", "rows": [], "superseded": true});
    frames.send(Some(over)).expect("the read is held");
    let said = serving.join().expect("served");
    assert_eq!(said.code, 1);
    assert!(said.text.starts_with("thrall: server: "), "{}", said.text);
    assert!(said.text.contains("newer activation"), "{}", said.text);

    let gestures = gestures();
    let ops: Vec<&str> = gestures
        .iter()
        .filter_map(|v| v.get("op")?.as_str())
        .collect();
    assert_eq!(ops[..2], ["advertise", "invocations"]);
    assert!(ops[2..].iter().all(|op| *op == "complete"), "{ops:?}");

    // What it presented is the document's projection: three keys, no argv.
    assert_eq!(
        gestures[0]["tools"],
        json!([{"name": "Echo",
                "description": "echo the invocation's input",
                "input_schema": {"type": "object"}}])
    );
    // And what it answered is what the command printed: the input, echoed —
    // in the final post, or in a piece posted ahead of it.
    let printed: String = gestures[2..]
        .iter()
        .filter_map(|post| {
            post["partial"]["stdout"]
                .as_str()
                .or(post["capture"]["stdout"].as_str())
        })
        .collect();
    assert_eq!(printed, "{\"command\":\"echo hi\"}");
}
