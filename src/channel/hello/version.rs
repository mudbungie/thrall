//! **The two vendored numbers**, and the whole of what this build states
//! about its own version (yog's `docs/REMOTE.md` §3.2).
//!
//! They are separated from the exchange in [`hello`](super) because they are a
//! different kind of thing: the exchange is this crate's behaviour, and these
//! are the SERVER's facts, copied. A re-vendor rewrites this file and nothing
//! beside it.

/// The protocol this build speaks, and it is a **major** (REMOTE §3.2).
///
/// **A new verb is not a bump, and neither is a new field or a new word.**
/// Since bl-e598 the integer moves only on a BREAK — a field removed or
/// re-typed, a meaning changed under a spelling still in use, a field the
/// server newly *requires* on a request. Every addition ships unbumped and is
/// stamped an **edition** in the corpus ledger instead ([`EDITION`]), which is
/// the fact this preface now carries beside the number.
///
/// **The equality is unchanged**: strict, fail-closed, both numbers named, no
/// negotiation. What changed is how rarely it can be reached, and therefore how
/// much a mismatch means when it is. 18 → 19 was the last bump of the old kind
/// and the first of the new; 19 → 20 (yog bl-42c7) is the first break taken
/// under it — four `held` keys removed from replies a seat reads, none of them
/// on a shape a foot speaks.
///
/// **The number is the server's and there is nothing here to version.** It must
/// read whatever yog's own repo-root `PROTOCOL` file reads, so it is stated a
/// second time — as a literal copied from that file — in `crate::corpus`, which
/// is what the suite's stand-in server dials at. The two agreeing is a test
/// (`corpus::tests`) rather than a tautology, and that is the whole of the
/// defence: while the stand-in wrote its preface from *this* constant, both
/// ends of every test agreed by construction and the pin sat five versions
/// behind a live server with the suite green (bl-e0f0).
///
/// **This line drifted seven times under the old discipline** (bl-e0f0,
/// bl-f88f, bl-dc5f, bl-605f, bl-44b4, bl-272d, bl-dc8a), four of them for an
/// optional field on a shape a foot never decodes. None of the four would move
/// it now: they are editions, and a server an edition on is one this foot
/// still dials.
///
/// **It is not declared here.** The repo-root `PROTOCOL` file states it, one
/// line, and `build.rs` compiles that into the constant re-exported below
/// (bl-c618). Bump it by editing that line; nothing under `src` says the
/// number. It is a file because the release gates that read it are other
/// repositories FETCHING one path out of a tree they do not build, and a Rust
/// path is not a stable address for that: yog's own split of
/// `src/wire/hello.rs` left the old path re-exporting, which a build cannot
/// notice and a regex reads as no declaration.
pub use protocol::PROTOCOL;

/// **The edition this build vendored** (REMOTE §3.2): the newest stamp in its
/// copy of the server's shape ledger and never less than the floor the major
/// was cut at, written beside [`PROTOCOL`] in the preface so the peer can tell
/// what this end can spell without a bump.
///
/// **It is 33, the floor major 20 was cut at.** The newest stamp on a shape a
/// foot speaks is 32 — `holding` on `request/invocations` (REMOTE §5.8) —
/// which is under that floor, and no end speaking a major is below the edition
/// it was cut at. **So this foot states its edition and gates nothing on the
/// server's** (bl-25a0): every key it writes is one every server of this major
/// reads, and the preface's `edition` is not read on the way back. A key
/// stamped above the floor would bring a gate back with it, and
/// `corpus::ledger`'s test is what fails the re-vendor that adds one. Its one
/// home is the vendored ledger
/// (`corpus::ledger::edition`); this constant is the second statement of it,
/// held equal there by a test for the reason [`PROTOCOL`] is. It is a plain
/// declaration rather than a second `PROTOCOL`-shaped file because no gate
/// fetches it: an edition holds no release (§3.2 — the holds fire only on a
/// major).
pub const EDITION: u32 = 33;

/// The generated constant, and nothing else: `build.rs` writes it from the
/// repo-root `PROTOCOL` file on every build the file has moved.
mod protocol {
    include!(concat!(env!("OUT_DIR"), "/protocol.rs"));
}
