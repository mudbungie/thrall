//! **One channel's conversation**, and how it ended (yog's `docs/REMOTE.md`
//! §5.1, §5.3, §5.8).
//!
//! ```text
//! advertise → invocations{holding} → { a frame → start the job } until something fails
//! ```
//!
//! **One read, held open** (REMOTE §5.8). It states `holding` and stays open,
//! a frame per job, and each job is started on its own thread ([`Pushed`]) and
//! posts on its own connection; an empty frame is a heartbeat and is read
//! past. A read the server terminates without superseding it is opened again
//! on the same channel, stating what this host holds at that moment.
//!
//! **Nothing in it is thrall speaking unprompted.** Every leg is a reply to
//! something this end asked for: the advertisement is an act it sends, the work
//! arrives as the answer to a read it issued, and the capture goes back as
//! another act. The server never speaks first (REMOTE §3), and the shape of
//! this file is that invariant rather than a consequence of it.
//!
//! **The advertisement is presented once per channel, before the read, and
//! never again on it** (bl-2d78, yog bl-1462). A foot dials per ask
//! (`channel`), so "on every connect" in the protocol's own words means each
//! time it takes up a channel — and the far end writes the set only when it
//! differs from what is stored, so a presentation of an unchanged set costs a
//! comparison and no write. It is not repeated while the read is open, and
//! must not be: an accepted advertisement ends that read as superseded (REMOTE
//! §5.8), which this foot would obey. Nor is there a window to close by
//! repeating it — the stored set may be replaced only while this machine holds
//! no read (REMOTE §5.1), and this foot's read is open for as long as it is
//! up, working or not.
//!
//! **A redial makes a fresh channel** (`redial`), which presents again; DESIGN
//! §3.8 says why nothing is remembered over the gap.
//!
//! **The execution itself is a hand-off, and it is not here** (bl-4cda). What
//! this file owns is the conversation; what runs a command owns the bound,
//! the containment and the transcode, `pushed` owns the jobs and `held` owns
//! the posts of one run.
//!
//! **What this file does NOT own is the channel's lifetime.** It answers one
//! [`Ending`] and stops; whether that ending is dialled again is `redial`'s,
//! and the two are separate files because they are separate questions — what
//! happened, and what to do about it.

/// How a channel ended, and who ended it: the classification the loop below
/// hands back, kept apart from the conversation that produces it.
pub(crate) mod ending;
/// The read: one connection held open, a frame at a time.
mod read;

use serde_json::Value;

pub(crate) use ending::{Ending, Failed};
use ending::{Leg, SUPERSEDED};

use super::Handoff;
use super::pushed::Pushed;
use crate::channel::{Channel, Failure, Line};
use crate::config::{self, Local};
use crate::gestures::{self, Reply};

/// **One channel, served** — until something ends it, and then what ended it.
///
/// There is no success return and none is spelled: the only way out is a
/// gesture that did not land, so an `Ok` arm would be one no state of the world
/// can reach.
///
/// **`holding` is read off the jobs when the read is opened** — after the
/// last read's connection was dropped, which is the order REMOTE §5.8.2 needs
/// for a frame racing a reconnect.
pub(crate) fn hold(
    channel: &mut Channel,
    set: &[Local],
    handoff: Handoff,
    pushed: &mut Pushed,
) -> Ending {
    let mut served = false;
    if let Err(failed) = present(channel, &gestures::advertise(&config::advertisement(set))) {
        return failed.at(Leg::Advertisement, served);
    }
    loop {
        for frame in read::frames(channel, &pushed.holding()) {
            let work = match frame {
                Ok(Some(work)) => work,
                Ok(None) => return Ending::Over(SUPERSEDED.to_owned()),
                Err(failed) => return failed.at(Leg::Read, served),
            };
            served = true;
            for invocation in work {
                pushed.start(channel, set, handoff, invocation);
            }
        }
    }
}

/// **Say what this box offers**, once, when the channel is taken up.
///
/// **It is strict about the kind.** A server that answered the advertisement
/// with something other than the advertisement's receipt has not said the set
/// landed, and a foot that read on regardless would be waiting for work under
/// a set nobody confirmed. Whether that presentation WROTE the stored set
/// (REMOTE §5.1's `wrote`) is not a reading this foot acts on: every fresh
/// channel presents into whatever the server holds, and the ordinary first
/// presentation writes.
fn present(channel: &mut Channel, presenting: &Value) -> Result<(), Failed> {
    match tell(channel, presenting)? {
        Reply::Advertised { .. } => Ok(()),
        other => Err(Failed::Unusable(format!(
            "the server answered {other:?}, not that the advertisement landed"
        ))),
    }
}

/// One gesture over the channel, read back with the one decoder — so this foot
/// speaks exactly what the boundary speaks and can add nothing to it.
///
/// **The last frame is the answer.** An advertisement and a post are each
/// answered in one frame; the read is the one answer that is several, and it
/// is not read here (`read`).
///
/// **The ways it can fail are different parties**, and keeping them apart here
/// is what lets [`Failed::at`] decide a lifetime without reading a sentence:
/// the socket, the server's refusal, an answer no foot gesture can earn, and —
/// arriving through the channel's own [`Failure`](crate::channel::Failure) —
/// the two binaries disagreeing about the protocol. A stream that terminated
/// with no frame in it belongs to the third: the terminator is a zero-length
/// frame the server deliberately wrote, where a peer that went away is a read
/// error instead.
pub(super) fn tell(channel: &mut Channel, request: &Value) -> Result<Reply, Failed> {
    said(channel.ask(request))
}

/// [`tell`], for a request of a run: over the connection that run holds
/// (`Channel::post`), and read back by the same decoder.
pub(super) fn tell_on(
    channel: &mut Channel,
    line: &mut Option<Line>,
    request: &Value,
) -> Result<Reply, Failed> {
    said(channel.post(line, request))
}

/// One answered stream, as the reply it stands for.
fn said(answer: Result<Vec<Value>, Failure>) -> Result<Reply, Failed> {
    let stream = answer.map_err(Failed::from)?;
    let last = stream.last().ok_or_else(|| {
        Failed::Unusable("the server ended the stream without answering".to_owned())
    })?;
    decoded(last)
}

/// One frame, as the reply it stands for — the server's refusal and an answer
/// no gesture can earn kept apart as the two parties they are.
fn decoded(frame: &Value) -> Result<Reply, Failed> {
    match gestures::decode(frame) {
        Ok(Ok(reply)) => Ok(reply),
        Ok(Err(refusal)) => Err(Failed::Refused(refusal)),
        Err(unusable) => Err(Failed::Unusable(unusable)),
    }
}
