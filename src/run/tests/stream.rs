//! **A capture is N ≥ 1 posts** (yog's `docs/REMOTE.md` §5.7): a job's half of
//! the streamed form, and what each answer to a post does to its run.
//!
//! The executor here is a script that posts twice and returns the rest, so
//! every frame below is literal; what a real child does under the same post is
//! `exec::tests::stream`'s, and `reach` joins the two.

use super::push::{heard, push, pushing, read, serve, supersede, until};
use super::{advertised, gesture, ops, receipt, refusal, row, work};
use crate::config::Local;
use crate::exec::STOPPED;
use crate::invocation::{Capture, Invocation, Piece};
use crate::run::hold::ending::SUPERSEDED;
use crate::test_support::server::{Dial, Server};
use crate::test_support::{Notices, Scratch, unwaited};
use serde_json::{Value, json};

/// What a run is worth when nobody reads it.
fn ended(stdout: &str, exit_code: i32) -> Capture {
    Capture {
        stdout: stdout.to_owned(),
        stderr: String::new(),
        exit_code,
    }
}

/// An executor that says `one`, then `two`, and answers `rest`.
pub(super) fn chatty(
    _: &[Local],
    _: &Invocation,
    post: Option<&mut dyn FnMut(Piece) -> bool>,
) -> Capture {
    let piece = |stdout: &str| Piece {
        stdout: stdout.to_owned(),
        stderr: String::new(),
    };
    let post = post.expect("the loop always hands down somewhere to post");
    if post(piece("one")) && post(piece("two")) {
        ended("rest", 0)
    } else {
        ended("", STOPPED)
    }
}

/// The receipt of a `partial` post: the lease fact, and no capture.
pub(super) fn posted(id: &str) -> Value {
    json!({"ok": true, "kind": "routed", "invocation": id,
           "partial": {"stdout": "", "stderr": ""}})
}

/// A `partial` post, as this foot writes it.
pub(super) fn partial(id: &str, stdout: &str) -> Value {
    json!({"op": "complete", "invocation": id,
           "partial": {"stdout": stdout, "stderr": ""}})
}

/// **One channel handed `i-1`, whose posts meet `posts`** — the dials that
/// follow the advertisement and the read — served until the server has heard
/// `completes` posts, and then superseded. What comes back is what the server
/// heard and what this host said while serving.
pub(super) fn run_of(posts: Vec<Dial>, completes: usize) -> (Scratch, Server, Vec<String>) {
    let (frames, held) = read();
    let script = [vec![Dial::one(advertised()), held], posts].concat();
    let (scratch, server, channel) = pushing(script);
    let (notices, notice) = Notices::new();
    let serving = serve(channel, chatty, notice, unwaited());
    push(&frames, work(vec![row("i-1", "Bash")]));
    until("the run's posts", || {
        heard(&server, "complete") >= completes
    });
    supersede(&frames);
    assert_eq!(serving.join().expect("served"), SUPERSEDED);
    (scratch, server, notices.heard())
}

#[test]
fn a_run_is_posted_in_pieces_over_one_connection() {
    let run = Dial::run(vec![posted("i-1"), posted("i-1"), receipt("i-1")]);
    let (_scratch, server, said) = run_of(vec![run], 3);
    assert_eq!(
        ops(&server),
        [
            "advertise",
            "invocations",
            "complete",
            "complete",
            "complete"
        ]
    );
    assert_eq!(gesture(&server, 2), partial("i-1", "one"));
    assert_eq!(gesture(&server, 3), partial("i-1", "two"));
    assert_eq!(
        gesture(&server, 4),
        json!({"op": "complete", "invocation": "i-1",
               "capture": {"stdout": "rest", "stderr": "", "exit_code": 0}}),
        "the last post carries the verdict and only the text not yet posted"
    );
    let dials = server
        .heard()
        .iter()
        .filter(|said| said.get("protocol").is_some())
        .count();
    assert_eq!(
        dials, 3,
        "three posts, one connection: three dials and not five"
    );
    assert_eq!(said, Vec::<String>::new());
}

/// **A refused post is the asker's ordinary stop**: the run is dropped, no
/// capture is posted for it, nothing is said — and the next job this host is
/// handed runs whole.
#[test]
fn a_refused_post_drops_the_run_and_the_host_takes_its_next_job() {
    let (frames, held) = read();
    let script = vec![
        Dial::one(advertised()),
        held,
        Dial::one(refusal("nobody is listening for \"i-1\"")),
        Dial::run(vec![posted("i-2"), posted("i-2"), receipt("i-2")]),
    ];
    let (_scratch, server, channel) = pushing(script);
    let (notices, notice) = Notices::new();
    let serving = serve(channel, chatty, notice, unwaited());
    push(&frames, work(vec![row("i-1", "Bash")]));
    until("the refused post", || heard(&server, "complete") == 1);
    push(&frames, work(vec![row("i-2", "Bash")]));
    until("the second run", || heard(&server, "complete") == 4);
    supersede(&frames);
    assert_eq!(serving.join().expect("served"), SUPERSEDED);
    let completes: Vec<Value> = server
        .heard()
        .into_iter()
        .filter(|said| said["op"] == "complete")
        .collect();
    assert_eq!(completes[0], partial("i-1", "one"));
    assert!(
        completes
            .iter()
            .all(|said| said["invocation"] != "i-1" || said.get("capture").is_none()),
        "a dropped run posts no capture"
    );
    assert_eq!(
        notices.heard(),
        Vec::<String>::new(),
        "the refusal ended nothing and is nothing to report"
    );
}

#[test]
fn a_refused_capture_post_is_dropped_and_nothing_is_said() {
    let run = Dial::run(vec![
        posted("i-1"),
        posted("i-1"),
        refusal("no invocation \"i-1\""),
    ]);
    let (_scratch, server, said) = run_of(vec![run], 3);
    assert_eq!(heard(&server, "complete"), 3, "it was posted once");
    assert_eq!(said, Vec::<String>::new());
}

/// **The capture's own post, swallowed, is held with only what was not
/// posted**: the server already holds the pieces, so the post made again on a
/// connection of its own carries the remainder and nothing else.
#[test]
fn the_capture_s_own_post_swallowed_is_posted_again_with_only_what_was_not_posted() {
    let swallowed = Dial::run(vec![posted("i-1"), posted("i-1")]);
    let again = Dial::run(vec![receipt("i-1")]);
    let (_scratch, server, said) = run_of(vec![swallowed, again], 3);
    let last = server
        .heard()
        .into_iter()
        .rfind(|said| said["op"] == "complete")
        .expect("a post");
    assert_eq!(
        last,
        json!({"op": "complete", "invocation": "i-1",
               "capture": {"stdout": "rest", "stderr": "", "exit_code": 0}})
    );
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("held and posted again"), "{said:?}");
}

/// **An answer no gesture can earn stops the run**, and this host says so: the
/// channel is not ended by it, because a post is a job's and meets no leg.
#[test]
fn an_answer_no_gesture_can_earn_stops_the_run_and_is_said() {
    let board = Dial::one(json!({"ok": true, "kind": "board"}));
    let (_scratch, server, said) = run_of(vec![board], 1);
    assert_eq!(heard(&server, "complete"), 1, "nothing more was posted");
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("unusable kind \"board\""), "{said:?}");
    assert!(said[0].contains("stopped and nothing more"), "{said:?}");
}
