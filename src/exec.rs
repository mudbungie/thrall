//! **Running one invocation** (yog's `docs/REMOTE.md` §5.2, §5.3; DESIGN §3.4,
//! §3.5): the far end of the routing leg, where a tool actually happens.
//!
//! **It is a local tool contract, unchanged**: the `tool_use.input` JSON on
//! stdin, bytes on stdout, the exit code the verdict. So a foot's tool
//! executable is the same kind of program the server's own pool tools are, and
//! the capture that comes back is the same three facts. `command` is an argv,
//! spawned directly — no shell, and no interpolation of the invocation's input
//! into it, because a shell would make the declared `input_schema` advisory and
//! turn an operator's config file into a command-injection surface for anything
//! a model can type.
//!
//! **Every outcome is a capture.** A tool that ran, a tool that overran, a name
//! this box does not carry and a command that could not be spawned at all are
//! four exit codes and four sentences, never four kinds of failure — because an
//! invocation that earned no answer would be the hang the whole leg exists to
//! exclude, and the model at the far end reads a refusal exactly as it reads a
//! tool that failed, which is what it is.
//!
//! **Bytes become text here, once.** A capture ends as a model's tool result
//! and a model's message is text, so the transcode happens at the one place
//! bytes stop being bytes and nothing downstream carries an encoding case. A
//! tool whose output is not UTF-8 loses exactly the bytes no `String` can name.
//!
//! **One bound, and which one is whether there is somewhere to post** (REMOTE
//! §5.3, §5.7; `stream`). Handed a post — and the loop always hands one down
//! (`run::held`) — the run is posted while it is produced and lives while its
//! asker listens: a refused post stops the child, and there is no clock of
//! this box's own. Handed none, this box's [`DEADLINE`] terminates the child
//! and answers with a sentence. Neither is a knob.
//!
//! **Containment honesty** (DESIGN §3.5): what thrall enforces locally is the
//! operator's config — which names may run at all, with which argv and in which
//! directory — plus this deadline. It is not a sandbox and does not pretend to
//! be one. The child runs as this process's user, with this process's
//! environment less the scrub the spawn boundary performs. **The deadline
//! reaches what the child started** (bl-a78e): the child leads a process group
//! of its own and the cascade signals that group, so a tool that backgrounds a
//! helper and then hangs does not leave the helper behind. What it does not
//! reach is a descendant that left the group under its own hand — `setsid` and
//! `setpgid` are the child's to call, and a process outside the group is
//! outside the signal. Whoever administers the box is still the party that can
//! contain a foot, and the design must not imply otherwise.
//!
//! **The deadline bounds the capture and not merely the child** (bl-6c14).
//! That distinction is the whole of `child` and `pipes` below: a pipe outlives
//! the process it was given to, so a helper the tool backgrounded used to hold
//! this end reading after the tool had exited — an invocation that earned no
//! answer, which is the one thing this file's second paragraph says cannot
//! happen.
//!
//! **A post is bounded in size** (bl-6028). The wire carries one frame and
//! will not carry an unbounded one, so [`CAPTURE_LIMIT`] bounds what one post
//! holds. A run posted in pieces is read no faster than it is posted and loses
//! nothing; a run that is one capture is truncated here, where the bytes are,
//! and the capture says what was dropped — the same in-band shape a deadline
//! earns. A foot that
//! let the framing refuse the completion instead lost the invocation and the
//! channel, for a fact it was holding in its own hand.
//!
//! **This file is the dispatch.** Which entry, whose directory, and the three
//! facts that come back; running the child is `child`, reading it without
//! blocking is `pipes`, and what bounds it is `stream`.

use std::time::Duration;

use crate::config::{self, Local};
use crate::invocation::{Capture, Invocation, Piece};

/// One child, from the fork to the capture.
mod child;
/// The child's three pipes, pumped without blocking.
mod pipes;
/// What bounds a run, and where its text may be cut.
mod stream;

pub use stream::CADENCE;

/// **This box's own bound on one tool, for a run with nowhere to post.**
/// It is not a knob: a tool that has not answered is working, and the asking
/// side's longer patience is what covers the case where this whole process
/// went away. A run posted in pieces is not under it (`stream`).
pub const DEADLINE: Duration = Duration::from_mins(2);

/// **What one stream of one post may grow to** (bl-6028), and the only thing
/// about a tool's output this box enforces. A run that is one capture is one
/// post, so for it this is the run's bound too.
///
/// A capture ends as one JSON frame, and the wire will not carry a frame past
/// [`MAX_FRAME`](crate::channel::frame::MAX_FRAME) — so a foot that read a
/// tool's output without a bound had two failures waiting: an allocation as
/// large as whatever the tool cared to print, and then a completion the framing
/// refuses, which every layer above it reads as a dead channel. Neither is a
/// thing to answer at the wire. **The size is a local fact and it is knowable
/// here**, at the one place holding the bytes, so it is decided here and the
/// capture says what it dropped.
///
/// **It is derived from the frame and never typed beside it.** Two streams, and
/// JSON can spend up to six bytes on one input byte (a control character
/// becomes `\u00XX`), so a capture at this bound encodes to at most twelve
/// sixteenths of a frame whatever a tool prints — the rest is the gesture's
/// envelope and the margin. A megabyte of tool output is already far past what
/// any model reads; the bound is generous in the only units that matter.
pub const CAPTURE_LIMIT: usize = crate::channel::frame::MAX_FRAME / 16;

/// The verdict a child that outran its deadline earns — the shell's own
/// convention for `timeout`, so an operator reading a transcript recognizes it.
pub const TIMED_OUT: i32 = 124;

/// The verdict a name this box cannot run earns — the shell's own convention
/// for "command not found", and REMOTE §5's *"a client refuses a tool it no
/// longer carries"* answered at the end that actually knows.
pub const NO_SUCH_TOOL: i32 = 127;

/// The verdict of a run stopped because nobody was listening to it — the
/// shell's `128 + SIGTERM`. Nobody reads it either: the capture is dropped
/// with the run, and this is what it says to whoever holds it meanwhile.
pub const STOPPED: i32 = 143;

/// What a child that a signal ended, and that this foot did not signal, earns.
///
/// The shell's convention is `128 + N`, and `N` is not readable without a
/// platform extension this crate does not take — so this says *a signal ended
/// it* and does not pretend to say which. It is the honest half of a
/// convention rather than a guess at the other half.
pub const SIGNALLED: i32 = 128;

/// **The hand-off the loop takes** (`run::Handoff`): run one invocation against
/// this box's set — posted as it goes when the loop hands down somewhere to
/// post, under this box's own deadline when it does not.
pub fn handoff(
    set: &[Local],
    invocation: &Invocation,
    post: Option<&mut dyn FnMut(Piece) -> bool>,
) -> Capture {
    let within = if post.is_some() { CADENCE } else { DEADLINE };
    execute(set, invocation, post, within)
}

/// [`handoff`] with the clock named, so the suite can watch the cascade and the
/// cadence without waiting for either. `within` is the longest this box lets a
/// child go on unremarked: with nowhere to post it is the deadline that stops
/// the child, and with somewhere it is the cadence a silent child is posted
/// for anyway.
pub fn execute(
    set: &[Local],
    invocation: &Invocation,
    post: Option<&mut dyn FnMut(Piece) -> bool>,
    within: Duration,
) -> Capture {
    let Some(local) = config::position(set, &invocation.tool).and_then(|at| set.get(at)) else {
        return refused(
            NO_SUCH_TOOL,
            &format!(
                "this machine does not carry a tool called {:?}",
                invocation.tool
            ),
        );
    };
    let cwd = match subject_cwd(local, invocation) {
        Ok(cwd) => cwd,
        Err(capture) => return capture,
    };
    match child::run(local, cwd.as_deref(), &invocation.input, post, within) {
        Ok(capture) => capture,
        Err(reason) => refused(NO_SUCH_TOOL, &reason),
    }
}

/// **The worktree lane's gate on this box** (REMOTE §5.4, bl-36f7): an
/// invocation carrying a working directory runs there only when the
/// operator's own document says this entry may (`"subject_cwd": true`) —
/// a box must opt in to executing at a path a caller names, because the
/// directory is one of the three things thrall enforces (DESIGN §3.5) and
/// it stays the operator's unless the operator says otherwise. Every
/// refusal names the remedy in the operator's terms, and all are the
/// same in-band three facts every other refusal here is.
///
/// **A relative directory is refused before it is looked for** (bl-3c93). It
/// would resolve against whatever directory this process was started in, which
/// is the hazard the operator's own `cwd` is refused for at the read
/// (`config::one`) and the one `paths::root` refuses for the data root — and a
/// relative path that happened to exist there would run the tool somewhere
/// nobody named, silently, which is worse than a refusal.
fn subject_cwd(
    local: &Local,
    invocation: &Invocation,
) -> Result<Option<std::path::PathBuf>, Capture> {
    let Some(cwd) = invocation.cwd.as_deref() else {
        return Ok(None);
    };
    if !local.tool.subject_cwd {
        return Err(refused(
            NO_SUCH_TOOL,
            &format!(
                "the invocation names a working directory, and this box's config \
                 does not consent: add \"subject_cwd\": true to the {:?} entry in \
                 tools.json on this machine, or call a loaded instance of the tool \
                 instead",
                invocation.tool
            ),
        ));
    }
    let path = std::path::PathBuf::from(cwd);
    if !path.is_absolute() {
        return Err(refused(
            NO_SUCH_TOOL,
            &format!(
                "the invocation's working directory {cwd:?} is not an absolute \
                 path; a relative one would run the tool wherever this process \
                 was started, which is a directory nobody named"
            ),
        ));
    }
    if !path.is_dir() {
        return Err(refused(
            NO_SUCH_TOOL,
            &format!(
                "the invocation's working directory {cwd:?} is not a directory on \
                 this box; the consenting machine must actually hold the \
                 conversation's worktree"
            ),
        ));
    }
    Ok(Some(path))
}

/// The three facts, transcoded once.
fn captured(out: &[u8], err: &[u8], exit_code: i32) -> Capture {
    Capture {
        stdout: String::from_utf8_lossy(out).into_owned(),
        stderr: String::from_utf8_lossy(err).into_owned(),
        exit_code,
    }
}

/// A refusal this box makes about itself, in the same three facts — so the far
/// end reads it exactly as it reads a tool that failed, which is what it is.
///
/// `pub(crate)` because the bridge ([`mcp`](crate::mcp)) makes the same kind of
/// refusal about the same kind of event, one register down: it runs AS a tool
/// and its failures are the tool's. Two spellings of "this box says no, in the
/// three facts" would drift, and the sentence's `thrall:` prefix is the thing
/// that must not.
pub(crate) fn refused(exit_code: i32, reason: &str) -> Capture {
    Capture {
        stdout: String::new(),
        stderr: format!("thrall: {reason}\n"),
        exit_code,
    }
}

#[cfg(test)]
mod tests;
