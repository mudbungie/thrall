//! One channel: present, hold a read open, start what it hands over — and
//! every sentence that ends it.

use super::super::hold::ending::SUPERSEDED;
use super::super::hold::hold;
use super::push::{heard, push, pushing, read, serve, supersede, until};
use super::{
    advertised, aside, echo, gesture, idle, ops, receipt, refusal, row, said, set, wired, work,
};
use crate::test_support::server::Dial;
use crate::test_support::unwaited;
use serde_json::json;

/// **The whole loop, once around**: present, open the read stating what this
/// host holds, be handed a job, post its capture. Nothing in it is thrall
/// speaking unprompted, and the order is the evidence.
#[test]
fn the_loop_presents_holds_a_read_and_answers() {
    let (frames, held) = read();
    let script = vec![
        Dial::one(advertised()),
        held,
        Dial::run(vec![receipt("i-1")]),
    ];
    let (_scratch, server, channel) = pushing(script);
    let serving = serve(channel, echo, aside(), unwaited());
    push(&frames, work(vec![row("i-1", "Bash")]));
    until("the post", || heard(&server, "complete") == 1);
    supersede(&frames);
    assert_eq!(
        serving.join().expect("served"),
        SUPERSEDED,
        "the channel ends with the sentence that ended it"
    );
    assert_eq!(ops(&server), ["advertise", "invocations", "complete"]);
    // The presentation is the config's projection: three keys, no argv.
    assert_eq!(
        gesture(&server, 0)["tools"],
        json!([{"name": "Bash", "description": "run a command in a shell",
                "input_schema": {"type": "object"}}])
    );
    // The read states what this host holds, which is nothing yet.
    assert_eq!(
        gesture(&server, 1),
        json!({"op": "invocations", "holding": []})
    );
    // The completion quotes the handle, and carries what the hand-off was
    // given: the invocation's tool, and this box's whole set.
    assert_eq!(
        gesture(&server, 2),
        json!({"op": "complete", "invocation": "i-1",
               "capture": {"stdout": "Bash", "stderr": "1 tools", "exit_code": 0}})
    );
}

/// **The advertisement goes first, and a refusal of it ends the channel there.**
/// A foot that could not say what it offers has nothing to wait for.
#[test]
fn a_refused_advertisement_ends_the_channel_before_any_read() {
    let (_scratch, server, mut channel) = wired(vec![refusal("this leaf is not registered here")]);
    assert_eq!(
        said(hold(&mut channel, &set(), echo, &mut idle())),
        "this leaf is not registered here"
    );
    assert_eq!(ops(&server), ["advertise"]);
}

/// **An empty frame is ordinary, and so is a read the server ends.** A frame
/// with no work is a heartbeat; a terminator that supersedes nothing is a read
/// to open again, on the same channel — and the set is not presented again for
/// it, because an advertisement would end the read that replaced this one
/// (REMOTE §5.8).
#[test]
fn an_empty_answer_is_waited_through_and_not_an_ending() {
    let (_scratch, server, mut channel) = wired(vec![
        advertised(),
        work(vec![]),
        work(vec![]),
        refusal("the server is going down"),
    ]);
    assert_eq!(
        said(hold(&mut channel, &set(), echo, &mut idle())),
        "the server is going down"
    );
    assert_eq!(
        ops(&server),
        ["advertise", "invocations", "invocations", "invocations"]
    );
}

/// A server that answers the read with something other than this machine's
/// work is a disagreement worth stopping on, and the sentence names what came
/// back.
#[test]
fn an_answer_that_is_not_this_machine_s_work_ends_the_channel() {
    let (_scratch, _server, mut channel) = wired(vec![advertised(), advertised()]);
    let said = said(hold(&mut channel, &set(), echo, &mut idle()));
    assert!(said.contains("not this machine's work"), "{said}");
    assert!(said.contains("Advertised"), "{said}");
}

/// A kind no foot gesture can earn stops the channel rather than being ignored:
/// continuing on an answer to a question nobody asked would be guessing.
#[test]
fn an_answer_no_foot_gesture_can_earn_ends_the_channel() {
    let (_scratch, _server, mut channel) =
        wired(vec![json!({"ok": true, "kind": "board", "rows": []})]);
    assert_eq!(
        said(hold(&mut channel, &set(), echo, &mut idle())),
        "reply: unusable kind \"board\""
    );
}

/// **A server that answers the advertisement with something else has not said
/// the set landed**, and the channel stops there. Reading on would be waiting
/// for work under a set nobody confirmed.
#[test]
fn an_answer_that_is_not_the_receipt_ends_the_channel() {
    let (_scratch, _server, mut channel) = wired(vec![work(vec![])]);
    let said = said(hold(&mut channel, &set(), echo, &mut idle()));
    assert!(said.contains("not that the advertisement landed"), "{said}");
    assert!(said.contains("Invocations"), "{said}");
}
