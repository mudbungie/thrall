//! **One run's posts, and the one capture a job is left holding** (yog's
//! `docs/REMOTE.md` §5.6 ruling 1, §5.7).
//!
//! A final post that fails on the WIRE leaves this foot standing with a
//! capture nobody else has: the tool ran here, the server's slot still holds
//! the lease it handed out, and the driver is waiting. Dropping it would let
//! that lease re-run the tool, so the box pays for the work twice and the
//! asker waits for the second run of something already computed.
//!
//! **So the job that computed it keeps it and posts it again** (`pushed`),
//! on a connection of its own, after the redial's own waits, until the server
//! answers. Its thread is still running the whole time, so its id stays in
//! `holding` on every read this host opens and the server leaves the slot
//! alone (REMOTE §5.6 ruling 1's note for a pushing host).
//!
//! **This is not the id ledger bl-9261 refused, and that refusal still
//! stands.** Nothing here is a remembered SET, nothing is compared, nothing
//! outlives the process, and no redelivered invocation is suppressed: a foot
//! handed an invocation it is not running runs it, undeduped, exactly as
//! DESIGN §3.8 says. What this holds is one capture per job, on that job's own
//! stack, until the far end has spoken about it.
//!
//! **A refusal of the re-post is dropped.** A server that refuses it has swept
//! the slot, restarted, or already handed the driver an answer — all ordinary.
//! Only the wire swallowing it again keeps it held, because a wire failure is
//! not an answer: it says nothing about whether the slot is still there.

use crate::channel::Channel;
use crate::config::Local;
use crate::gestures;
use crate::invocation::{Capture, Invocation, Piece};

use super::Handoff;
use super::hold::{Failed, tell, tell_on};

/// **Run one invocation and post what it produced, as it goes** (REMOTE
/// §5.7).
///
/// `Ok` is the run being finished with: the capture landed, or the run was
/// dropped. `Err` is the gesture that failed, and beside it the capture this
/// box is left holding, when it finished one ([`Held`]).
///
/// The executor is handed a post, every post of the run rides one connection,
/// and the last carries the capture with only the text not yet posted. Three
/// things follow from the server's answer to a post:
///
/// - **refused** — nobody is listening, or the slot is gone. The executor
///   stops the child and the run is dropped. A refusal here is the asker's
///   ordinary stop and never a failure;
/// - **the wire** — the child is stopped, because a run nobody can be told
///   about has no asker. Unless it was the capture's own post: that one is
///   held and posted again;
/// - **an answer no gesture can earn** — the run is over, and this host says
///   so.
pub(super) fn run(
    channel: &mut Channel,
    set: &[Local],
    handoff: Handoff,
    invocation: &Invocation,
) -> Result<(), (Failed, Option<Held>)> {
    let mut line = None;
    let mut stopped = None;
    let mut post = |piece: Piece| {
        let partial = gestures::partial(&invocation.id, &piece);
        stopped = tell_on(channel, &mut line, &partial).err();
        stopped.is_none()
    };
    let capture = handoff(set, invocation, Some(&mut post));
    match stopped {
        Some(Failed::Refused(_)) => return Ok(()),
        Some(failed) => return Err((failed, None)),
        None => {}
    }
    match tell_on(
        channel,
        &mut line,
        &gestures::complete(&invocation.id, &capture),
    ) {
        Ok(_) | Err(Failed::Refused(_)) => Ok(()),
        Err(failed) => Err((failed, Some(Held::of(invocation, capture)))),
    }
}

/// **A capture the wire swallowed**, and the handle it answers.
///
/// The id is the server's own, quoted back exactly as an ordinary completion
/// quotes it — this is the same gesture on the same lane, sent late, and not
/// a second spelling of anything.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Held {
    /// The server's handle on the invocation this box ran.
    pub(crate) id: String,
    /// What running it produced: computed once, and posted once.
    pub(crate) capture: Capture,
}

impl Held {
    /// What a job is left holding when its final post fails on the wire.
    fn of(invocation: &Invocation, capture: Capture) -> Self {
        Self {
            id: invocation.id.clone(),
            capture,
        }
    }

    /// **Post it again**, on a connection of its own.
    ///
    /// `None` is this capture being done with, and it is the answer to three
    /// of the four outcomes: it landed, the server refused it, or the server
    /// answered something no foot gesture can earn. All three are the far end
    /// having spoken, and once it has spoken this capture has no further claim
    /// on anything.
    ///
    /// `Some` is the wire swallowing it again, which is not an answer at all:
    /// the same capture comes back, to be posted after the next wait.
    pub(super) fn post(self, channel: &mut Channel) -> Option<Self> {
        match tell(channel, &gestures::complete(&self.id, &self.capture)) {
            Err(Failed::Wire(_)) => Some(self),
            Ok(_) | Err(Failed::Refused(_) | Failed::Unusable(_)) => None,
        }
    }
}
