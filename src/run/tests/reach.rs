//! **Reaching the server for a run** (yog's `docs/REMOTE.md` §5.7): the one
//! dial a post may try twice, and the real executor under a real refusal.
//!
//! Split from [`stream`](super::stream) at the line cap, on the seam between
//! what a job does with an answer and whether there was a server to give one.

use super::super::redial::redial;
use super::push::{heard, push, pushing, read, supersede, until};
use super::stream::{chatty, partial, posted, run_of};
use super::{advertised, aside, gesture, ops, receipt, refusal, row, work};
use crate::config::Local;
use crate::run::hold::ending::SUPERSEDED;
use crate::test_support::server::Dial;
use crate::test_support::{Notices, unwaited};
use crate::tools::Tool;
use serde_json::json;
use std::time::{Duration, Instant};

#[test]
fn a_server_that_could_not_be_reached_for_a_run_s_first_post_is_dialled_once_more() {
    let run = Dial::run(vec![posted("i-1"), posted("i-1"), receipt("i-1")]);
    let (_scratch, server, said) = run_of(vec![Dial::Unreachable, run], 3);
    assert_eq!(
        ops(&server).len(),
        5,
        "the run was posted whole on the second dial"
    );
    assert_eq!(said, Vec::<String>::new());
}

#[test]
fn a_server_unreachable_twice_stops_the_run_and_the_read_is_not_touched() {
    let (frames, held) = read();
    let script = vec![
        Dial::one(advertised()),
        held,
        Dial::Unreachable,
        Dial::Unreachable,
    ];
    let (_scratch, server, channel) = pushing(script);
    let (notices, notice) = Notices::new();
    let serving = super::push::serve(channel, chatty, notice, unwaited());
    push(&frames, work(vec![row("i-1", "Bash")]));
    until("the run to be stopped", || !notices.heard().is_empty());
    supersede(&frames);
    assert_eq!(serving.join().expect("served"), SUPERSEDED);
    assert!(notices.heard()[0].contains("stopped and nothing more"));
    assert_eq!(
        ops(&server),
        ["advertise", "invocations"],
        "no post ever landed, and the read was opened once"
    );
}

/// **The two halves joined**: the real executor, a real child that would run
/// for half a minute, and a server that refuses its first post. The child is
/// stopped, and the job is over long before the child would have finished.
#[test]
fn a_refused_post_stops_a_real_child() {
    let slow = Local {
        tool: Tool {
            name: "Bash".to_owned(),
            description: "a tool that takes its time".to_owned(),
            input_schema: json!({"type": "object"}),
            subject_cwd: false,
        },
        command: ["/bin/sh", "-c", "echo started; sleep 30"]
            .map(str::to_owned)
            .to_vec(),
        cwd: None,
    };
    let (frames, held) = read();
    let refused = Dial::one(refusal("nobody is listening for \"i-1\""));
    let (_scratch, server, channel) = pushing(vec![Dial::one(advertised()), held, refused]);
    let serving = std::thread::spawn(move || {
        redial(
            Ok(channel),
            &[slow],
            crate::exec::handoff,
            &aside(),
            &unwaited(),
        )
    });
    let asked = Instant::now();
    push(&frames, work(vec![row("i-1", "Bash")]));
    until("the refused post", || heard(&server, "complete") == 1);
    supersede(&frames);
    assert_eq!(
        serving.join().expect("served"),
        SUPERSEDED,
        "the channel waited for its job, and the job for its child"
    );
    assert!(
        asked.elapsed() < Duration::from_secs(20),
        "the child was waited out"
    );
    assert_eq!(gesture(&server, 2), partial("i-1", "started\n"));
    assert_eq!(ops(&server), ["advertise", "invocations", "complete"]);
}
