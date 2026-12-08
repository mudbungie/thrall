//! **The read** (yog's `docs/REMOTE.md` §5.3, §5.8): what a channel is
//! handed, as the frames it arrives in.
//!
//! The connection stays open and each frame is handed up as it arrives — a
//! frame's work, `None` for the supersession that ends the channel, or the
//! failure that ends this read. The read ends only when the socket does — the
//! server going away, or four heartbeat intervals with no frame (the channel's
//! read bound) — at the supersession, or at a terminator the server wrote,
//! after which the loop above opens it again.

use super::{Failed, decoded};
use crate::channel::Channel;
use crate::gestures::{self, Reply};
use crate::invocation::Invocation;

/// One frame of a read: its work, possibly none — a heartbeat — or `None`,
/// the read a newer activation ended (REMOTE §5.1).
type Frame = Result<Option<Vec<Invocation>>, Failed>;

/// **Open the read, stating what this host holds, and hand back its frames.**
pub(super) fn frames(channel: &mut Channel, holding: &[String]) -> Box<dyn Iterator<Item = Frame>> {
    match channel.listen(&gestures::invocations(Some(holding))) {
        Ok(mut line) => Box::new(
            std::iter::from_fn(move || line.frame().transpose())
                .map(|frame| decoded(&frame?).and_then(work)),
        ),
        Err(failure) => Box::new(std::iter::once(Err(failure.into()))),
    }
}

/// **What one frame of the read says.** Work — none, on a heartbeat — the
/// supersession, or an answer this read cannot earn.
fn work(reply: Reply) -> Frame {
    match reply {
        Reply::Invocations(rows) => Ok(Some(rows)),
        Reply::Superseded => Ok(None),
        other => Err(Failed::Unusable(format!(
            "the server answered {other:?}, not this machine's work"
        ))),
    }
}
