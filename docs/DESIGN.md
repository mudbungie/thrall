# thrall — DESIGN

**Status: thrall is a working foot.** `thrall run` reads this box's tool
document, opens every channel the operator provisioned, presents what the box
offers, waits on its mailbox, runs what comes back and posts each capture — over
a real mTLS channel with a real version preface and a real child process. The
four balls that built it: the transport and the foot-grade check (bl-a4a5), the
operator's document and the advertisement derived from it (bl-05fe), the three
gestures and the loop that spends them (bl-a2ea), the executor and the capture
(bl-4cda).

What remains is deliberately absent: §2's list of what thrall may never become
and §5.1's MCP bridge. The publication question is no longer among them —
bl-006e adjudicated both of its halves, the repository publishes and 0.0.1 is
on the registry. This document states what thrall is, what it
may never become, and which invariants it inherits rather than owns. It is a
living document: amend it when reality diverges, and never code around a stale
section.

---

## 0. The two authorities, and which owns what

- **yog's `docs/REMOTE.md` is the PROTOCOL authority.** It defines the wire —
  the nouns, the boundary verbs, the identity model, the routing path. It is
  versioned, and all four components of the split implement against it. thrall
  does not get a vote on the protocol and does not restate it: this document
  cites REMOTE by section and says what thrall does about it.
- **This document is thrall's ARCHITECTURE authority** — its module map, its
  local decisions, its own invariants. It governs this component and nothing
  else.

Where thrall's code and REMOTE disagree, one of them is a bug. Where thrall's
code and this document disagree, one of them is a bug. In neither case invent a
third answer; fix the one that is wrong, and if it is the document, fix the
document.

Code style is the house **contained Rust** standard, adopted from birth. The
machine-enforced half lives in `rules/`, `Cargo.toml [lints]`, `clippy.toml`
and `deny.toml`; `README.md` summarises it. The two hard numbers are 300 lines
per source file and a 100% coverage floor.

---

## 1. What thrall is

thrall is the **foot** of the four-component split (REMOTE §12, adopted
2026-08-28): REMOTE §2's *tool host*, severed into its own separately
installable component.

REMOTE §2's nouns, unchanged and not re-minted here:

| Noun | Definition |
|---|---|
| **client** | A machine holding an operator-issued certificate. One certificate = one client identity, its leaf name. A client is a fact about a machine, not a person. |
| **tool host** | A client advertising tools into the workspaces it is registered in. |
| **registration** | The durable fact that client C participates in workspace W, on the server that hosts W. The server's half. |
| **entry** | A workspace held from the box that participates in it: the channel facts that reach it — the host server's anchors, this box's leaf and key for it, the host's address, the name the workspace bears here. The client's half. Possession, where registration is permission. |

A thrall is a client that is a tool host and **only** a tool host. Its whole
life is one loop:

    advertise → { wait on the mailbox → execute → post the capture
                  → advertise } → forever

The trailing re-assertion is §3.7's, and it is why the loop is written with two
advertisements rather than one.

## 2. What thrall may never become

These are the boundaries of the component. Each is a thing that would be easy
to add and would dissolve the reason thrall exists.

- **It never listens.** No port, no socket, no callback address. thrall dials.

  The one qualification this bullet ever carried — the punch port of the
  retired rendezvous — left with it (§3.11, bl-bc2c): nothing in this crate
  binds a socket.
- **It never speaks first, and neither does the server to it.** Every leg of
  the path is a reply to something the foot asked for (REMOTE §3, §5).
- **It never asks and never acts.** No query about a conversation, no gesture
  that changes one. Its certificate is foot-grade and would be refused.
- **It holds no world.** No conversations, no tasks, no transcript. It has an
  entry per workspace and a config saying what this box offers, and that is the
  whole of its durable state.
- **It never restarts its own process.** A foot that cannot be a foot at all —
  no tool document, no channel, a leaf that is not foot-grade, a server
  refusing the set this box offers — is an exit naming the failure. Restart
  policy belongs to the supervision the operator's machine already has, and
  inventing one here would be thrall deciding how a box it does not administer
  runs a program.

  **A dropped CHANNEL is not that, and it is dialled again** (§3.8, bl-916d).
  This bullet once covered both, and the conclusion did not follow from the
  premise: supervision restarts a *process*, and a channel dropping does not
  kill one. What is left above is the half that was always right.

  **Which makes the sentence the product, and it is written for the operator**
  (bl-52ba). A supervisor's log, or a terminal, is the whole of what an operator
  gets on this path, so every refusal here names the address that failed — the
  same shape the connect refusals already had, held for the one a server going
  away actually produces. **What this box will do next is said too, and since
  bl-916d it is said by the redial rather than by the channel**: a file that
  dials per ask and holds nothing cannot know whether anything is going to
  happen next, so `channel::failed` names the leg and the address and
  `run::redial` adds the wait in the same breath. A library's own
  diagnosis answers neither question: it names no address, and "peer closed
  connection without sending TLS close_notify", with a crate documentation URL
  after it, is a fact about TLS rather than about what to do. **It follows
  thrall's sentence and never replaces it** — right text for the reader who
  wants it, wrong text for the reader who has to act. The same rule governs the
  refusals about this box's own material: `channel::leaf` refusing bytes that
  are not a certificate says what the file should have held and cites
  `material::REMEDY`, rather than passing on the PEM reader's *"no items
  found"*.
- **It runs every job it is pushed at once, and holds no backlog** (§3.13,
  yog REMOTE §5.8). To a server that pushes, there is no limit and no queue on
  this box: what it has not started is still the server's. To an older server
  it runs one invocation at a time, per channel, as it always did — which is
  what makes a busy foot *absent* there. **Channels never wait on each other**:
  a box holding two entries is two trust relationships with two servers, and
  queueing one behind the other would make this foot absent from one of them
  for reasons that server's operator cannot see. Each channel is a thread with
  its own connections and its own identity; they share no state (`run::fan`).

## 3. Inherited invariants

Each of these is REMOTE's, not thrall's. thrall's obligation is to be
implementable only in the way that honours them.

### 3.1 Dial-in only — the server never speaks first

REMOTE §5's invocation path, verbatim in its own words:

> the agent's tool call hits lernie's tool seam → server-side adjudication
> (`yog tool-control`, unchanged, fails closed) → the driver queues the
> invocation in that client's server-side mailbox → the tool host, waiting on
> its follow-class read, is handed it → the client executes locally → the
> client posts the capture back as an ordinary act → the driver's poll collects
> it. **Nothing in that path is the server speaking first.**

The consequence for thrall: the mailbox read is a *read the foot issues*. The
server parks it and answers when there is work. There is no inbound direction
to secure, because there is no inbound direction.

### 3.2 Foot-grade certificate

REMOTE §2 says "every certificate is operator-grade within its registrations".
The split narrows that **for this class**: a thrall's leaf may **advertise and
execute only** — no ask, no act.

This closes REMOTE §9.6's stated residual (a registered client reads the trail
of every workspace it is in) for feet, without reopening §11's rejection of
per-tool and per-verb access lists: **the grade is binary, not a policy layer.**
It is one bit on a certificate, not the first row of a table that grows.

Enforcement is the server's — it is the party that can be trusted to enforce
it. thrall's obligations are the two it can keep: carry a leaf of that grade,
and refuse to be configured with anything else.

**As built (bl-a4a5), thrall fails closed where the server fails open, and the
asymmetry is deliberate.** yog reads a subject with no `OU=foot` as operator
grade — *default-operator*, so a certificate minted before the grade existed
keeps working. `channel::leaf::foot` refuses that same certificate, and refuses
bytes that are not a certificate at all: an operator-grade leaf on a foot is a
machine holding the whole boundary in order to run commands, which is the thing
being a foot exists to give up. Neither end is defaulting; they are answering
different questions. The check runs when the channel **opens**, before anything
is dialled, so a mis-provisioned box learns it from its own configuration and
never from a connection failure.

### 3.3 A foot makes its key; the operator's CA makes it a foot (bl-bc2c)

REMOTE §15 reversed what this section used to say. It read *"the certificate
and key are carried to this box by hand; thrall mints nothing, enrols nothing
in band, and has no bootstrap flow"* (REMOTE §1.4 as it stood). The carried
pair put a private key on a clipboard, and a copy of it was the device. So a
foot now joins by claiming an **offer**, and `thrall register <url>` is that
claim (`src/register.rs`). In the order it happens:

1. **The URL is read** (`register::url`): `https://<host>[:port]/yog/register/<code>`.
   It carries no key and no certificate. The code must be letters and digits
   and the authority a name or address the TLS layer accepts, because both are
   written into a request.
2. **A P-256 key pair is made here** (`register::key`), with `ring`, as
   PKCS#8. The private half is written to the entry's `client.key` at mode
   0600 and never leaves this box.
3. **The public half is posted** (`register::post`), as PEM
   `SubjectPublicKeyInfo` in the one JSON object `{"public_key": …}`, over
   HTTPS with no client certificate. The door's certificate is verified
   against the public web's roots — `webpki-roots`, the one dependency this
   act added. The request is hand-written HTTP/1.1 (a line, four headers, a
   body) and the reply is read under a 64 KiB cap and a ten-second socket
   bound; no HTTP library is linked. **The root store is a parameter**, so the
   suite posts to a listener of its own under a root of its own.
4. **Anything but a `200` is one answer**: *this offer cannot be claimed*.
   The door says the same bare `404` for a code that is unknown, expired or
   already claimed, so there is nothing to tell apart.
5. **The reply is judged before anything is written** (`register::claim`).
   It states `workspace`, `name`, `grade`, `address` (a list), `ca` and
   `cert`. A `grade` that is not `foot` files nothing — a foot only opens on
   a foot-grade leaf (§3.2) — and so does a `workspace` that is not one
   directory name, since that field becomes a path here.
6. **The entry is filed**, at `wire/workspaces/<workspace>/`: the four files
   of §4's last paragraph. The directory is made by the call that fails when
   it exists, so **an existing entry is never overwritten**.
7. **The confirmation word is said**: SHA-256 over the public key (DER
   `SubjectPublicKeyInfo`) followed by the CA certificate (DER, the first
   block of `ca`), the first thirty bits read five at a time as six symbols
   of `ABCDEFGHJKLMNPQRSTUVWXYZ23456789`. `register::key::tests` pins yog's
   vector (`2LFTUR`). The operator approves the row showing that word.
8. **The wire is dialled once** with the new entry (`Channel::ask` of
   `invocations` — a foot says three things and that is the one which changes
   nothing). The server holds an unapproved client and refuses it everything;
   that refused request is what marks the offer *proved*. thrall says
   *waiting for approval* and exits 0. It does not wait for the approval.

**What did not change.** thrall makes a key and never a certificate: a leaf is
the operator CA's to sign, and nothing a foot holds lets it act until an
operator approves the row. The wire is mTLS on the operator's CA exactly as
before (§3.1, `channel::tls`), and the web's roots are the door's trust and
never the wire's. The hand-carried pair (`yog wire-certs WIRE_LEAF`) remains
for a box with no route to the door, and is the same four files.

**The holes this leaves, stated.** The grade and the workspace are the
*reply's*, so a claim refused for either — or for an entry that already exists
— has already spent the offer; the refusal says so and names the remedy
(decline, mint again). And an entry filed whose wire cannot be reached is
filed all the same: the exit is 1, the word is repeated, and `thrall run`'s
first dial that lands is the proof.

Key material lives **beside** any generated state, never inside it, for one
reason: a reseed must not be a revocation.

### 3.4 Local config gates what is enabled

REMOTE §5.2's tool-host config is thrall's one operator-authored document. It
is out of world, because it describes *this machine*.

**A worked one ships** (`docs/tools.example.json`, bl-102b; its fourth entry
is `bz`, brazen's envelope mode, which makes a box serve model calls — yog
REMOTE §5.7, bl-8ec8, and the README's recipe), rendered byte for
byte in `README.md`, read by `config::read` in the suite, and **printed by the
binary itself** — `thrall --example-tools` (bl-bb7d) — because until it did the
file `thrall run` demands could not be written from the shipped documentation at
all: its shape had to be assembled from this section's prose,
from REMOTE §5.1 for the only place the three advertised keys are ever *named*,
and from `src/exec.rs`'s module comment for the contract below — which no
document stated. **The contract belongs in the README and not only in a source
comment**: the invocation's `input` arrives on the command's **stdin**, its
**stdout** is the capture and its **exit code** the verdict. A reader who does
not open the Rust assumes argv interpolation, which the paragraph below
forbids, and writes an entry that receives nothing and answers emptiness.

The first three keys of each entry **are** the advertised element; `command`
and the optional `cwd` are the local half. The advertisement is the projection
that drops the local half — **one document, two readings** — so what a foot
offers and what it can actually run cannot drift. That is the entire reason the
config is not a second list beside the advertisement.

**The example reaches the install route the README teaches** (bl-bb7d). `cargo
install thrall` puts a binary on a box and leaves this repository in the
repository, so for as long as the example was only a tracked file it was the one
artifact of bl-102b's fix that bl-102b's own audience could not reach. It is
therefore compiled in (`config::EXAMPLE`) and printed by a flag, rather than
merely added to the `include` allowlist: a file inside a downloaded crate is not
a file an operator can find — the route to it runs through a registry cache, a
version directory and a checksum, none of which the person writing `tools.json`
knows — while `thrall --example-tools > <data root>/tools.json` is one gesture
that reads the same on a box holding this repository and on a box holding only
the binary. The embed is what puts the file in `include`, and
`src/packaged_tests/embeds.rs` is what holds those two facts together: a
compile-time input the allowlist does not name builds here and fails to build
for everyone who downloaded the crate.

A tool absent from that document is a tool this box does not have. Server-side
adjudication is unchanged, stacks on top, and fails closed.

**As built (bl-05fe), an absent document is a refusal and not the empty set.**
A foot with nothing to offer has nothing to do, and starting one is an explicit
act that deserves an explicit answer — the same posture absent channel material
takes. An *empty* document is different and is honoured: `[]` is a box stating
that it enables no tool, which is a statement rather than a mistake and is the
shape a box takes while an operator is switching everything off. The set must
also be **addressable**: a name that is not a single path component, or one name
on two entries, refuses the whole file at the read rather than at the first
invocation.

**A `cwd` must be absolute, and that is part of being addressable** (bl-3c93).
A relative one resolves against whatever directory the supervisor happened to
start this process in — a place nobody wrote down, which changes when the unit
file does, and which nothing in the running system reports. It is the refusal
`paths::root` already makes about the data root (*"a relative fallback would
put an operator's certificates wherever the supervisor happened to start the
process, which is a place nobody chose and nobody can find again"*), held for
the operator's other document. **Shape is refused at the read; existence is
not.** Whether a path is absolute is a property of the file, static and knowable
when it is read, so it joins the empty argv and the duplicate name there.
Whether the directory exists is a property of the box, it can change between
the read and the run, and it is answered by the spawn — in band, naming the
directory (§3.5).

`command` is an **argv, spawned directly**. No shell, and no interpolation of
the invocation's input into it: a shell would make the declared `input_schema`
advisory and turn an operator's config file into a command-injection surface
for anything the model can type.

**`subject_cwd` is the worktree lane's per-tool consent** (REMOTE §5.4 as
amended by yog bl-77be; thrall bl-36f7). An entry carrying
`"subject_cwd": true` states that this box will execute that tool at a working
directory the *invocation* names — the conversation's own resolved cwd, which
REMOTE §5 calls the subject's location. It is part of the ADVERTISED element
(the server routes the lane on it), so the projection carries it; absent reads
false, and a mistyped value refuses the file at the read, like every other
field here. The consent is meaningful only on a box that actually holds the
server's worktrees — REMOTE §5.4's co-located thrall, the normal install — and
severable in the way this whole document is: deleting the key deletes the
capability.

### 3.5 Containment honesty

REMOTE §5, and this one is a design constraint on the *prose* as much as the
code:

> execution happens on a machine the adjudicator cannot inspect. Adjudication
> judges the invocation exactly as today; any containment beyond that is
> whatever the client enforces locally, and the design must not claim
> otherwise.

So: whatever containment thrall does enforce, it states plainly and does not
overstate. A sandbox thrall provides is thrall's, described as thrall's. Where
it provides none, it says none. A foot that implied more isolation than it has
would be worse than one that offered none, because the far end would act on the
implication.

**As built (bl-4cda), here is the whole of it.** thrall enforces exactly four
things locally, and it is not a sandbox:

- **The name**, from the operator's document: a tool absent from it cannot be
  invoked, and what runs is that entry's argv, spawned directly — no shell, and
  no interpolation of the invocation's input into it.
- **The directory**: the operator's `cwd` when the entry names one — or the
  invocation's own, when and only when the operator marked the entry
  `subject_cwd` (§3.4, bl-36f7). An invocation carrying a directory against an
  unconsenting entry is refused in band naming the key; a consented directory
  this box does not hold is refused in band too, because the far end named
  this box as holding it and it does not. **Either one must be absolute**, and
  a relative one is refused rather than resolved (bl-3c93) — the entry's at the
  read (§3.4), the invocation's in band, because a relative path that happened
  to exist beside this process would run the tool somewhere nobody named.
  **And a directory that is not one is reported as itself**: a fork fails for
  the program, for the argv or for the directory and the operating system
  spells all three `ENOENT`, so the sentence built from the program alone named
  the wrong party two times in three — an operator read *"`<the command>`: No
  such file or directory"* about a command that was exactly right. The
  directory is looked at after the failure, where the look is free and cannot
  refuse a fork that would have worked.
- **The bound, over a process group**: the child is spawned as the leader of
  a group of its own, that group is asked to stop with `SIGTERM`, the grace is
  waited out on the child, and then the group is killed. **Which bound it is
  depends on the server's edition** (§3.12): to a server that reads a capture
  in pieces the bound is the asker's listening — a refused post is the stop,
  and no clock of this box's applies — and to an older one it is this box's
  fixed two minutes (`exec::DEADLINE`).
- **The size of a post** (bl-6028): each stream of one post is carried up to
  `exec::CAPTURE_LIMIT` and no further. For a run that is one capture that is
  a bound on what this box will *answer with*, never on what the tool may
  write — the tool runs to its own end and its exit code is its own. A run
  posted in pieces loses nothing to it (§3.12).

Everything else is the box's. The child runs as this process's user, with this
process's environment less the git scrub the spawn boundary performs — no
namespace, no rlimit, no filesystem restriction.

**The cascade signals the group, and that is now what it means** (bl-a78e). The
group is decided at the spawn boundary rather than at the deadline — a child is
BORN leading one (`CommandExt::process_group`, safe `std`), so `Child::id` is
the group id and nothing has to be carried to the cascade for it to aim. Three
things about it are the design and not the implementation:

- **The grace is the child's alone.** The wait polls the tool this box was
  asked to run; a helper that ignores `SIGTERM` cannot extend a deadline the
  invocation has already overrun.
- **The insist is the group's either way.** The `SIGKILL` goes to the group
  whether or not the child answered the ask, because a leader with good manners
  is not a reason to leave its stragglers running — which was the whole gap.
- **`kill(2)` keeps its guard.** A group signal is a negative argument, and the
  confined file (§4, `src/sys.rs`) still refuses a non-positive one from a
  caller; the negation is its own act, inside two functions whose names say
  `group`. A signal cannot be widened by passing a different number, only by
  calling a differently-named function.

**Two things the group does not reach, stated because they are the claim's
edge.** A descendant that leaves the group under its own hand — `setsid`, or its
own `setpgid` — is outside the signal, and nothing a foot can do short of a
namespace changes that. And a tool that finishes *within* its deadline is not
signalled at all: the cascade is the deadline's, so whatever such a tool
deliberately left running is left running, exactly as a shell would leave it.
The deadline means the invocation is over; it does not mean the box is swept.

**The deadline bounds the CAPTURE, and those were two different things**
(bl-6c14). A pipe outlives the process that was given it: a read ends when
*every* writer has closed, and a tool that backgrounds a helper hands that
helper the same stdout and stderr write ends. So a foot that bounded the child
and then drained the pipes bounded nothing — the drain waited on a stranger it
never started, the invocation earned no capture, and the serial loop behind it
waited too, which is the hang §1's whole leg exists to exclude. Nothing
recovered it, and §3.8's redial would not have: the wedge was inside the
hand-off, where the channel is neither failing nor waiting on a server — a
thread stuck in an executor never reaches an ending for anything to act on.

The half that had to give is the *waiting*, not the reading:

- **The drain asks what is there, rather than waiting for the end.** Every
  descriptor is non-blocking (`src/exec/pipes.rs`, and `fcntl(2)` beside
  `kill(2)` in §4's confined file), so a read answers with what the pipe holds
  now. Once the tool has exited, everything it wrote is already in the pipe —
  `write(2)` completed before `exit(2)` did — so one such pass is exactly what
  the capture is owed. **Bytes the tool produced are still delivered**, which
  is the property a merely-bounded drain would have thrown away.
- **A write end a stranger holds cannot extend the invocation.** The last pass
  keeps reading only while bytes keep arriving, under a wall of the cascade's
  own grace, so a helper writing as fast as the foot can read is bounded like
  everything else here.
- **One loop, and no threads.** The two drains and the input feed used to be
  threads *because* each of them could block. None of them can now, so the poll
  that already watched the child pumps all three, and the whole capture is
  inside the one clock. It also removes the pipe-buffer hazard as a separate
  concern rather than as a separate mechanism: the thing that watches the
  deadline is the thing that reads, so a tool writing more than a pipe holds is
  drained by the same tick that would have timed it out.

**And the capture is bounded in SIZE by the same reasoning** (bl-6028). The
wire carries one JSON frame per gesture and refuses one past
`channel::frame::MAX_FRAME`; a foot that read a tool's output without a bound
therefore had two failures queued behind a loud tool — an allocation as large
as whatever it cared to print, and then a completion the framing refuses, which
every layer above the frame reads as a dead channel. The foot exited, the
invocation was answered by nothing, and the asking side waited out its whole
slot on a tool that had finished. Three things settle it, and the first is the
only one that is a decision:

- **Truncate in band, do not refuse.** The size is a local fact and the foot is
  holding the bytes, so it answers the shape it already answers for a deadline:
  a bounded capture plus a `thrall:` sentence naming the stream, the limit and
  how many bytes were dropped. A refusal naming the size would be a *second*
  kind of non-answer for a question this box can answer, and REMOTE §5.3's
  capture contract already rules a capture a lossy projection — *"a tool whose
  output is not UTF-8 loses exactly the bytes no string can name"*. Size is
  that same trade in the other axis, and unlike the transcode it can say so.
- **The bound is derived from the frame, not typed beside it.**
  `exec::CAPTURE_LIMIT` is `MAX_FRAME / 16`: two streams, and JSON escaping can
  spend six bytes on one input byte, so a capture at the bound encodes to at
  most twelve sixteenths of a frame whatever a tool prints. One home for the
  fact, and the frame's own refusal becomes unreachable from a tool's output
  rather than being handled twice.
- **It bounds the ANSWER, never the tool.** The pipes keep being read past the
  limit and the bytes are counted and dropped, because a pipe nobody drains
  blocks the tool's next write and would turn a bounded question into a
  timeout. The tool runs to its own end and its exit code is its own.

**A container image does not change that sentence** (bl-3586, under yog
bl-223f). thrall ships an OCI image because an image is a convenient unit of
install, and for no other reason: nothing in thrall uses the container
filesystem as a feature, no state lives in a layer, and running the foot in a
container is not containment thrall enforces and must never be described as
such. Whatever a runtime happens to confine is the operator's arrangement of
their own machine — it is invisible to this code, unstated on the wire, and
outside every claim above. The one thing the image DOES decide is which
binaries a tool entry can name at all, and that is a floor, not a fence: the
runtime layer is a base with a shell precisely because a foot execs
operator-configured argv, so a layer that could confine anything interesting
would be a layer that could run nothing useful. `README.md` states the choice
and its reasoning.

**What the image DOES have to prove is that it carries nothing it should not.**
§3.2 and §3.3 put the leaf and its key outside every channel thrall has; the
image is a channel, and a certificate baked into a layer is a certificate
published to everyone who can pull it. Until bl-7075 that was a sentence in a
comment. `make image-scan` (yog DESIGN §10.1's condition on the registry
ruling, operator ruling 2026-08-30) reads the built image's authored layers and
its config through the same `scripts/leak-rules.sh` table the commit gate uses,
and runs as the last step of `make image` — the same placement, and the same
reasoning, as the pre-commit hook. It answers the question no source gate can:
`make leak-scan` reads the git index, and an image is built from inputs no
commit has. What it does not reach is stated where the rest of the disclosure
posture is (§5.2): it is prevention, local and bypassable, and thrall has no
published artifact for anything late to check.

### 3.6 Version skew is real, and the number is a major now (bl-6fcf)

Separately installed ends make version skew possible for the first time. The
handshake carries a protocol version, and a mismatch **refuses fail-closed,
naming both versions**. A foot and a server that disagree about the wire must
not discover it one field at a time. Every word of that is unchanged; what
changed is what a disagreement *is*.

**`PROTOCOL` is a major-compatibility number** (yog `docs/REMOTE.md` §3.2, the
authority — this section states only the foot's half). It moves on a break: a
field removed or re-typed, a meaning changed under a spelling still in use, a
field the server newly requires on a request. **The pin is 20**: 19 was the last bump
of the old kind, and 20 (yog bl-42c7) the first break taken under the new — four
`held` keys removed from replies a seat reads, none on a shape a foot speaks, so
this crate moved the number and the floor and no frame. Every *addition* — a field, a word, an
op, a reply kind — ships unbumped and is stamped an **edition** in the server's
shape ledger, which this crate vendors (`src/corpus/ledger/shapes.rs`) as it
vendors the frames.

**Why that is the fix and not a convenience.** The pin went stale SEVEN times
with the suite green (bl-e0f0 at 2, bl-f88f at 8, bl-dc5f at 13, bl-605f at 14,
bl-44b4 at 15, bl-272d at 16, bl-dc8a at 17), five of them inside three sessions
— and *sixteen of the eighteen bumps were invisible to this crate by
construction*. A foot's surface is small, so it was usually a version behind on
shapes it does not read, and always unable to dial while it was: bl-272d was
filed off a `thrall.service` sitting `failed` on two boxes, and 16 was never a
server anyone could have met (yog published 15, then 17). Four of the five bumps
in that week carried nothing but additions. Under the edition discipline none of
the four moves the number, so none of them takes a foot off the wire.

**The stamps, the floor, and what this foot states.** `shapes.json` stamps every
field PATH with the edition it appeared at and records a **floor** — the edition
the major was cut at, **33** for major 20. A path at or below the floor is
present on every server of this major and a reader may require it; a path above
it is optional to read, and its reader owes it a default that is *the fact
before the field existed*. **No path on a foot's shapes is above the floor
today**: the newest are `partial` at 28 (§3.12; REMOTE §5.7), `superseded` at 29
and `holding` at 32 (REMOTE §5.1, §5.8), all of which the floor passed, and
`corpus::ledger::tests` pins both facts rather than leaving them a coincidence.
The preface carries `edition` beside `protocol`: this build states **33** — the
newest stamp on a shape it speaks, and never less than the floor — and a peer
that states none is read as the floor. The server's edition is kept by the
channel at every dial, and two gates read it: a foot writes `partial` only to a
server that states 28 or more (`hello::STREAMS`) and `holding` only to one that
states 32 or more (`hello::PUSHES`). **Both are under the floor, so every
server of major 20 passes both**, and the one-post completion and the serial
read this document still describes for *an older server* are paths no
conforming server reaches; deleting them and the two gates is bl-25a0. The
receipt's `partial` is ignored, not decoded — a foot has no use for being told
it posted.

**The by-hand re-vendor comparison is a replay now.** Every re-vendor up to 18
was paid for by reading the server's frames against this crate's, shape by shape
— at 18 that was thirteen frames and seven stamps compared by eye.
`src/corpus/replay.rs` is that reading mechanised, and it asks two questions no
eye asked:

- **Projection.** For every reply shape and every edition a server of this
  major can be at, delete every key stamped above it and decode: nothing
  refuses. The stamps are the history, so one record replays to any point of it
  and no archive of old fixtures is kept or goes stale.
- **Word mutation.** For every string-typed path other than `kind`, put a token
  no build has heard of in it and decode: nothing refuses. Free text passes
  trivially; a vocabulary passes only through its catch-all — and `kind` is the
  exception, because a kind a reader has never heard of means an ask started
  being answered differently, which is a major by definition.

Both directions are held, as everywhere else in this repository: the projection
over the real ledger deletes nothing today, so the replay also projects a
FIXTURE signature in which `wrote` arrived after the floor and asserts the key
is gone and the strict reader refuses it. That refusal is the red the day yog
stamps a foot-facing path above the floor, and it names the remedy: give that
key a default.

**What no fixture on this side can catch, and it is unchanged.** A fixture
cannot see the far end, so the corpus defends a bad re-vendor and never a moved
server; only a real dial meets that. **And pinning FORWARD is still not the way
out** (bl-dc5f): the preface is compared for EQUALITY, so a foot ahead of the
server is refused in the same sentence as a foot behind it. What the edition
discipline buys is that the window in which both ends carry one number is now
wide by default instead of narrow by accident — a server an edition on is a
server this foot still dials. When the number does move, it moves in the order
REMOTE §3 writes down: *the consumers' mains carry it first, then yog publishes,
then the consumers publish.*

**And the number is the server's, so the suite states it as the server's.**
`src/corpus.rs` (§4) holds the protocol number, the ledger and the frames of
every shape a foot speaks as literal text copied from yog, and the stand-in
server dials at that. It has to: while the stand-in wrote its preface from
`channel::hello::PROTOCOL`, both ends of every test were one constant wearing
two names, agreeing at any value — so the pin sat five versions behind a live
server, unable to open one real channel, with the whole suite green (bl-e0f0). A
fixture built out of the thing it stands in for cannot fail the one way that
matters. Vendoring the corpus as `.rs` rather than as yog's `.json` files is
`Cargo.toml`'s doing: JSON would have to be ruled into the `include` allowlist to
survive a build from the registry, and would then ship a test fixture inside a
released crate.

### 3.7 The set is keyed on the identity, and a working foot is absent

REMOTE §5.1 stores one advertised set per client identity. It is a fact about a
*machine*, so it is not scoped to a connection — which means any connection
bearing this box's certificate may replace it, and the box that is running has
nothing in the protocol that would tell it (there is no version on the set, no
generation, and no receipt on the read that names which set is in force).

The server closed the half it can see (yog bl-1462, REMOTE §5.1): a second
concurrent follow-class read under one identity is refused, and an
advertisement that would **change** the set in force is refused while that
client holds a parked read. That covers the whole of an idle foot's life,
because an idle foot is parked.

It cannot cover the window this foot opens itself. §3.1's dial-in shape means
one connection per ask, held only while waiting — and the one a run's posts
share (§3.12) is not a read — so while a tool runs, this
box holds no parked read, the server cannot tell it apart from a machine that
has gone away, and a set replaced in that window would stand until the process
was restarted, with every later invocation refused for a tool that plainly
exists.

**So, to a server that does not push, the set is asserted again at the end of
every hand-off** (bl-2d78). A pushing channel never opens the window — its read
is open while it works — and must not advertise while that read is open, so it
advertises once per connection, before the read (§3.13). The
window is bounded by one tool's runtime instead of by the process lifetime, and
an idle foot pays nothing: no hand-off ends, so nothing is said. The server
writes only when the set differs, so the ordinary re-assertion is a comparison
and no write.

**And since PROTOCOL 8 it buys knowing too** (yog bl-66d4, consumed in
bl-e0f0). `advertised` carries `wrote`: false when the server compared, true
when it changed the document. So a re-assertion that WROTE is this box learning
it was disarmed while it was absent — the set it presented was not the set in
force — and the foot **says so** instead of healing in silence, which was the
whole of what bl-2d78 could not close from this end.

Three properties of that reading, and each is a decision:

- **A `true` on the FIRST presentation of a channel says nothing.** Every fresh
  channel presents into whatever the server happens to hold, and the ordinary
  first presentation writes. Only a presentation made after a hand-off this
  foot just performed can tell a rival from a beginning.
- **It does not end the channel.** The set is back and the tools work; a foot
  that exited here would hand the box to the rival by leaving. Compare the
  *refused* re-assertion, which does end it — there the server is telling this
  foot that another connection is serving under its name right now, and this
  one is not the machine in force. Two readings of one hazard, two answers.
- **It goes to a sink, not to the return.** This sentence has to be said with
  the channel still up, and nothing that returns can say it. So the sink is a
  parameter (`run::Notice`) for the same reason the executor is, and the one
  effect — writing to this process's stderr — lives in `src/main.rs`, where a
  test reads notices back as values instead. In `fan` each channel's notices
  carry that channel's name, the same prefix its ending sentence carries.
  **Since bl-e834 every sentence goes here**, endings included: a channel's
  return value is read at a join, and a join waits on the siblings (§3.9).

The foot cannot tell a rival from a server that lost what it was holding, so
the sentence names both readings rather than guessing one.

### 3.8 The redial, and what does not cross one (bl-916d)

REMOTE §5.3 ***reverses the no-reconnect ruling at the channel and keeps it at
the process***: *"a foot **redials its own channels**, with a backoff that
settles rather than spins ... and still **exits when it cannot be a foot at
all**, which is the part supervision was always the right owner of."*

The old ruling's premise was sound and its conclusion did not follow.
**Supervision restarts a process, and this failure does not kill one.** REMOTE
§1's canonical box sleeps, changes network and crosses a relay switch; TCP
drops; the channel's conversation ends with its sentence; and the foot process
stays healthy, serving whatever other servers it holds. A multi-entry box loses
one channel of several and there is no exit code for a supervisor to see. From
that moment the server believes this box is gone — presence is connection RAM,
correctly — and the box believes it is serving. The operator's symptom is tools
that silently stopped being offered by a live-looking process.

**The trigger is an ending, and there are two kinds** (`run::hold`). The
classification is structural — *who* failed, at *which* leg — and never
textual, because a foot that decided its own lifetime by reading the server's
prose would be a foot the far end could rewrite by rewording.

| What ended it | Leg | Answer |
|---|---|---|
| The wire | any | dial again |
| The server refused | the `invocations` read | dial again, past one hold's width |
| The server answered `superseded` | the `invocations` read | over |
| The server refused | `advertise`, `complete` | over |
| An answer no foot gesture can earn | any | over |
| The two ends speak different versions | any | over |
| This box's own material | before any dial | over |

**The two refusals are two animals and must never be collapsed.** A refused
READ is REMOTE §5.1's one-reader guard, and after a drop it names *this very
machine*: the predecessor's read does not leave until the server tries to
answer it, so a redial inside that window is refused by a connection that is
already dying. REMOTE §5.1 states the bound as a contract — *"Its life is the
hold and not the connection's ... `Mailbox::take` drops the claim on the way
out, before the caller writes the answer, so a peer that vanished without a FIN
frees the slot within one hold's width — thirty seconds"* — so the answer is to
wait past that width and ask again. A foot that took the sentence as final
would make the first network blip permanent, which is the failure the reversal
exists to end. A refused ADVERTISEMENT is the opposite reading and keeps
bl-2d78's answer: the server declines a set that would replace a *serving*
machine's own, so a refusal there is another connection holding this machine's
read with a different set in force. Dialling again would hand it the box by
pretending otherwise.

**Since yog bl-96e0 neither refusal is what a restart meets, and a third
answer is** (bl-1f02; REMOTE §5.1, edition 29). The server now reads an
accepted advertisement as a new activation of its certificate: it ends
whatever read that certificate holds and grants the next one. So a restarted
foot — tool document edited or not — is serving in the time it takes to dial
twice, and a redial after a drop takes its own queue back the same way,
because every channel opens with the advertisement. The advertisement is no
longer refused for a parked read, and the refused read is what a foot meets
only from a server older than edition 29, where everything above still holds.

**The read that was ended is answered `superseded`, and a foot that hears it
stops that channel for good.** It is the `invocations` reply with no rows and
`superseded: true`; when the process it was parked for is dead, nobody reads
it. A foot that does read it is a process that is *still alive* while another
process bearing its certificate has advertised — and the one thing it must not
do is what every other ending on the read does. Dialling again opens with an
advertisement, which ends the read that replaced this one, which answers
*that* process `superseded`: two processes taking one queue from each other in
turn, each run in flight ended in doubt on the way. So the channel is over,
with a sentence that names both readings (`run::hold::ending::SUPERSEDED`) —
a restart, where nothing is wrong, or a second holder of the certificate,
which is the operator's to stop. It is drawn from the answer's own key and
never from prose, and it is no leg's refusal: the read was answered.

**What that costs, named.** A process whose every channel has stopped exits,
and a supervisor that restarts it makes a new activation, which takes the
queue back. Two supervised processes bearing one certificate therefore still
alternate — at the supervisor's cadence, each exit naming why, until the
unit's own start limit stops one (`scripts/deploy/thrall.service`: five in
five minutes). Before, the newcomer was refused and the first kept serving.
The ruling that a restart must serve at once is what makes the last
activation win, and one certificate on two boxes was never a supported state;
it is now a loud one at both ends rather than at one.

**A version the two ends do not share is a fourth party, and it is over
wherever it is met** (bl-5d62). The three rows above are the wire, which has no
opinion of either binary, and two readings of what *this server* thinks of *this
box*. A protocol mismatch is neither: it is a fact about the two binaries, and
REMOTE §3 states it as one — *"There is no negotiation ... an operator who
installs both ends can upgrade the older one"* — so the sentence carries its own
remedy and nothing but a new binary can perform it. Dialling again spends a
handshake to be told the same thing, and under the backoff below it writes that
sentence into an operator's journal a minute at a time for the life of the
process. The README's own restraint applies exactly: *a foot that cannot be a
foot at all exits and says why*. It is met at the first leg, because the preface
is confirmed before a frame of any answer is decoded, but it is classified by
the failure and not by the leg.

**A preface that ARRIVED is told apart from one that never did, and that split
is this end's alone.** REMOTE §3 collapses them — *"A peer that states no
version is refused exactly as a peer of the wrong one"* — and is right to, on
the *server's* side: it cannot serve either, and three sentences for one outcome
is three sentences. A foot is deciding a different question. A frame it read and
could not agree with is the peer's deliberate act and will be the same act next
time. A preface that never came is a server restarting under this dial, a
socket dying, a box waking up — the wire, and the wire is dialled again. The
sentence stays one sentence either way; only what this foot does next differs,
and collapsing them here would exit the process on the very blip the reversal
above exists for.

**The wait is three numbers** (`run::redial`), and each answers one way the
loop could be wrong. It starts at **one second**, because the ordinary case is
a blip already over by the time it is noticed. It **doubles**, and stops at
**sixty-four seconds**, so a box in airplane mode reaches a dial a minute on
its seventh attempt and stays there rather than burning a core. A one-reader
refusal **floors** at thirty-two seconds — one hold's width and two seconds of
margin — while the series advances underneath it, so a refusal that is a
genuine rival rather than a predecessor backs off like anything else instead of
polling at one fixed cadence forever. And a channel that **served** — that had
a read answered, which is the server having parked this foot for its own hold —
returns the series to its floor: without that, a laptop sleeping nightly would
creep to the cap and stay there for the life of the process, which is the delay
this whole loop exists to shorten. A hammering loop cannot manufacture that
evidence without the server handing out work, and a foot already dials as fast
as a server answers reads.

**The loop imposes no deadline of its own, and must not.** The server side has
no socket timeouts (yog bl-1421, filed and unbuilt), so a dead peer can wedge a
server thread for a long time and the first dial after a flap may be answered
slowly — by a server still working out that the previous connection is gone.
The only deadline in the path is the transport one the channel already had
(`channel::READ_TIMEOUT`, two minutes), which sits comfortably above the
server's thirty-second hold and is a bound on the *socket* rather than on the
wait; and if it does fire it is the wire, which is retryable, so a slow server
costs this box one more dial rather than the channel. **Nothing here depends on
bl-1421 landing**, and the predecessor floor is the other half of that: a foot
that hammered a server which has not yet noticed the dead peer would pile dials
into exactly the party that is busy — where the refusal it earns is answered
immediately and parks nothing, but the handshake is spent for a sentence whose
expiry is already known.

**Nothing crosses a redial, and that is the decision rather than an omission.**
A redial makes a NEW channel. Presence re-forms as it does for any fresh
connection, the advertisement rides the connection already, registration is
durable server-side, and an invocation in flight when the wire died is the
server's mailbox lease (REMOTE §5.3's at-least-once leg) rather than this loop's
— so the same invocation is handed over again under the id it was first handed
under. Four consequences, and each is deliberate:

- **This box runs that invocation again, and thrall does not dedupe it**
  (bl-9261) — **except that a capture it is still holding is posted rather than
  recomputed** (REMOTE §5.6 ruling 1, bl-f9d2). REMOTE §5.3 offers the id as an
  idempotency key — *"a far end that must not run a thing twice has a stable
  name to dedupe on and needs no field of its own to get it"* — and it is an
  offer to hosts generally, not an instruction to this one. **A foot declines
  it**, for two reasons and the second is the stronger. A remembered set of ids
  is memory that has to survive the gap the whole of this section refuses; and
  suppressing the second run without answering it would leave the server
  holding a slot with no capture, which is precisely bl-9261's silence — an
  invocation nobody ran and nobody was told about — reintroduced by the client.
  So the honest answer to a redelivery is to run it: the duplicate is the price
  REMOTE §5.3 states it is paying, and a tool that must not run twice is the
  operator's to make idempotent, on the box where the containment already lives
  (§3.5).

  **What that refusal did not reach is the capture already on this process's
  stack.** bl-9261's second reason was that keeping it would mean holding it
  *"for an interval nothing can name"*, and that is answered rather than
  contradicted: it is not held and waited on, it is **posted as the first act
  of the next dial** — after the advertisement and before that channel's first
  follow-class read, because the read is what releases the lease (REMOTE §5.3),
  so a capture posted ahead of it lands on a slot the server still holds with no
  capture and the driver collects a result this box computed once. The interval
  is named by that act: until the next channel's first gesture is answered,
  landed or refused. A refusal of the re-post is dropped and the channel reads
  on — the server has swept, restarted, or already answered the driver, and none
  of those is terminal — and a completion the SERVER refused carries nothing at
  all, because a refusal says the two ends disagree about what is in flight.
  **This is one capture, on the loop's own stack, and it is not a ledger**
  (`run::held`): no id set, no comparison, no suppression, and nothing that
  outlives the process — an invocation redelivered with no held capture is run
  again, undeduped, exactly as the paragraph above says.

- **The disarming is not remembered.** §3.7's notice fires on a re-assertion
  that WROTE, and is silent on a channel's FIRST presentation because every
  fresh channel presents into whatever the server happens to hold. A redial's
  presentation is a first presentation, so it stays silent — and a foot that
  remembered having been disarmed and read the next one as a rival would cry
  rival on the most ordinary redial there is: the server restarted, or this
  box's own dying predecessor wrote last. That is the noise that gets the real
  notice ignored. **The healing crosses a redial and the knowing does not**, and
  the healing is the half that matters: the re-presentation restores the set on
  every new connection whether or not anything says so, which REMOTE §5.3 calls
  a coarser instance of the same self-heal.
- **It is not a session resume, and there is nothing to resume.** A foot that
  carried state across the gap would be a foot with a world, which §2 refuses.
- **The sentence has to be said as it happens.** Under a loop the sentence that
  ended a connection is no longer returned by anything, so every retryable
  ending goes to the §3.7 notice sink with the wait beside it, under the
  channel's own name. What `run::fan` returns is the *terminal* sentence — the
  ending another dial cannot improve — and a box whose every channel has ended
  that way is a foot that cannot be a foot, which is where supervision takes
  over. That sentence is now **said as well as returned** (§3.9): the return is
  the exit's, and the saying is the operator's.

**Every dial is the whole ladder** (§3.11). A redial does not know which
endpoint the last connection came from and does not need to: the one that
answered last is tried first, then every other the entry states. The wait
between climbs is unchanged: the ladder is inside one dial and
`run::redial::next` is between them.

**Where the loop sits is the whole of why it is safe** (`run::redial`, between
`Entry::open` and `run::hold`). `fan` already owns the per-channel lifetime, so
the loop is above one conversation and below the box: a redial re-opens no
material, re-reads no config, and shares nothing with the other channels. The
entry is opened once and not per dial, because opening reads no file and dials
nothing — it is a fact about this box's own material, so a failure there is
over rather than retried.

### 3.9 A channel's ending is reported by that channel (bl-e834)

**A return value is read where the reader gets to it, and `run::fan` reads its
threads at a join, in filing order.** So a sentence that is only returned is a
sentence held until every earlier-filed sibling has stopped — which for a
healthy sibling is never. On a one-entry box the process exits at the first
death and nothing is lost; on a multi-entry box the operator's symptom is a
live-looking process serving one server and silently not serving another.

That is a report that does not ship, and §2 makes the sentence the whole
product: thrall's channel does not reconnect *the process*, so a supervisor's
log is all an operator gets. It also blunts the two refusals yog bl-1462 added,
which are the server telling this box that something else is presenting its
certificate — the loudest thing the far end can say, arriving at a process that
will not repeat it.

**So each channel says its own terminal sentence the moment it stops**
(`run::served`), through the same §3.7 sink and under the same name `fan` joins
with, and the joined vector stays exactly what it was: the summary the exit is
written from. Four properties are the decision:

- **It is said in the channel's OWN thread**, not in the join loop. Saying it
  at the join is the near miss and it is still buffered — the second channel's
  sentence would wait on the first channel's thread. The suite proves the
  difference: the sibling that is still serving is the one filed FIRST, and its
  wait does not end until the sink has heard the other's ending.
- **It is the same words in both places.** An operator reading a log and an
  operator reading the exit must not have to reconcile two wordings of one
  ending, so the notice carries the line the summary will carry.
- **It is beside the verdict and never instead of it.** The exit code and the
  verdict text are `cli`'s and are tested as values; nothing here changes them.
- **It stays off the pure-function path.** `cli::run` decides and says nothing,
  which is what keeps `src/main.rs` the one file outside the coverage floor.

The one ending no channel says for itself is a **panic**, which unwinds past
the saying: `fan` names it at the join, because a thread that broke had no
sentence to hand over and that outcome is this program failing rather than a
channel ending.

---

### 3.10 A foot is a deployment, not a process somebody started (bl-6c98)

§3.8's redial is what keeps a channel alive across a sleep, a network change or
a relay switch, and it is deliberately the *process's* own job: supervision
restarts a process, and a dropped channel does not kill one. That covers the
failure a running foot survives. It says nothing about the foot not running at
all — and until bl-6c98 nothing in this repository did. `make install` put a
binary on a box; what made it a foot was somebody typing `thrall run`. That foot
ended at the next logout, never came back from the exits §3.9 reports, and never
picked up a release.

**The consequence is invisible from both ends, which is what makes it a design
problem rather than an operational one.** §3.7 rules that a working foot is
*absent* from the server's view — the advertised set is stored per identity and
a foot that is up is simply a set that is present. A server whose foot is not
running sees an identity that advertised once and has not since; it has no probe
to send, because §3.1 forbids it speaking first. So the box holds a certificate,
holds a tool document, holds a channel directory, and executes nothing, and
neither end has a place to say so.

`scripts/deploy/` is the answer, and it is the same shape yog's own server unit and
lernie's seat carry: a user unit with `Restart=always` and a StartLimit, plus an
hourly reconciler that installs the newest live crates.io version and restarts
the unit only when this box is not executing anything. README's "Deployment"
states the mechanism. Three properties are architectural rather than
operational:

- **The busy read is the unit's own cgroup, and it needs nothing from the
  wire.** thrall runs every tool as a child process (§4, `spawn`) and its own
  concurrency inside one process is threads, so an idle foot is exactly one
  process in its cgroup. §1's three acts stay three: adding a fourth so a
  reconciler could ask "are you busy" would put a machine-facing question on a
  wire whose whole point is that a foot asks nothing and answers only its own
  mailbox. The fact is already there to read, on the box, by the box.
- **A killed invocation does not settle, and the deferral is sized for that.**
  The server's equivalent restart costs the spend that bought a turn; the
  conversation survives because litany settles the unanswered tool window. Here
  the act was not a message. A command that ran half leaves its side effects on
  this box, the capture never arrives, and §3.9's channel report has nothing to
  say about it because the channel did not end. So an invocation in flight is
  never interrupted for an upgrade, at any latency cost.
- **Version skew is closed by the schedule, not by a shim.** §3.6 makes a
  protocol mismatch a fail-closed refusal naming both versions, and §3.8 makes
  that refusal end the channel. That is only tolerable because both ends reach
  the newest release on their own: the server's box reconciles from its registry
  and this box reconciles from the index, so a skew closes itself within the
  hour with nobody logging in to either machine. Before bl-6c98 the foot half of
  that sentence was not true, and §3.6's ruling rested on a schedule that did
  not exist on this side.
- **The seating must reach a box nobody is logged in to** (bl-605f). bl-6c98's
  recipe seated the box it was run on and had no other form, so a foot could be
  deployed only by a human at that machine's own keyboard — which is backwards
  for the box class the paragraphs above are about. The always-on box is
  awake when a laptop is not, and it is the only box that can execute anything
  ON ITSELF; a deployment whose server ran there while the only foot certificate
  it held was issued for a laptop could act on nothing most of the time and on
  its own machine never, with neither end able to say so. So `seat.sh` carries
  ONE payload over two carriers — `put` and `run` are the whole of what a HOST
  changes — and the local form stays for the box running no sshd, which cannot
  ssh to itself. The preflight moves with the payload: every refusal above is
  asked of the TARGET, and a target with no toolchain is refused too, because
  the unit of install is a published version and a box that cannot install one
  can hold a foot but never a deployment.

### 3.11 The public wire — the address list and its ladder (bl-bc2c; yog REMOTE §15.3)

**This section used to be the punched wire** (bl-0a8b; REMOTE §13): a server
behind a NAT found through the mainline DHT and reached by a TCP simultaneous
open, with a held connection, keepalive pings and a four-rung ladder. REMOTE
§15 retired it — the punch measured out as unreliable where it mattered, and
the server now listens on a public port. So it is deleted here rather than
kept beside its replacement: `src/rendezvous*`, `src/dht*`, the `socket2`
dependency, the held connection, the ping discard and every `rendezvous:`
notice line are gone. An entry that still holds `rendezvous.pub` and
`pairing.salt` works unchanged, because nothing reads them.

**The material** (`channel::material`). An entry's `address` file is a list:
one `host:port` per line, in dial order, blank lines ignored. A file of one
line is a list of one, which is every entry filed before this.

**The ladder** (`channel::ladder`). One dial tries, in order:

1. **the endpoint that answered last** in this run — until one has, the first
   the entry states;
2. **every other endpoint**, in the entry's order.

A rung is one TCP connect and the mTLS handshake over it, each under a
five-second bound. The first endpoint that connects **and verifies** is the
connection, and its place in the list is **kept for the rest of the run — in
RAM, never on disk**: the file is the operator's statement and the run's
finding is not. No rung answering is every rung's sentence, joined — `connect
<endpoint>: …` for a socket that would not open, `handshake <endpoint>: …` for
one that opened and was not the server.

**Why a list.** A box on the server's own network cannot reach the server's
public name through a router that will not hairpin, so the operator states
the LAN address second and a foot at home falls through to it — and, having
kept it, does not pay the public name's bound on every ask.

**A rung is the connect AND the handshake** (bl-45e9). This paragraph used
to say the opposite — that a failed handshake was the channel's failure and
ended the dial — on the grounds that the request was already in flight. It was
in flight only because the handshake was left to happen inside the first
write. The ladder now drives the handshake to its end before this end's
preface or its request is written, so when an endpoint cannot present the
operator's CA **nothing has crossed** and the next rung repeats no gesture.
That is the case a list exists for as much as the dead socket is: a private
address dialled from somebody else's network may well be answered, and a
captive network answers everything. The seat passes over the same two
failures (lernie bl-2723). What still ends the dial is everything after the
rung — a write that fails, a preface that never comes, a server that refuses
this box's own leaf (which a TLS 1.3 client learns only on its first read) —
because by then the endpoint has proved it is the server and the request has
been said to it (§3.8).

**The bound is per step, not per rung.** Each resolved address gets five
seconds to take the connect, and each read of the handshake gets five seconds
to arrive; a listener that takes the socket and never speaks costs one bound,
not the kernel's minutes. The channel replaces it with its own two-minute read
bound before it says anything.

**The server's name is the endpoint's.** Each endpoint's host is what the
mTLS verifies when that endpoint answers — an IP literal as an `IP:` subject
alternative name, anything else as a DNS name — so every host the operator
lists must be on the server's certificate. An endpoint that names no server
refuses when the channel opens, before anything is dialled.

**Nothing is held between asks.** A connection is one per ask (§3.7). The held
connection existed only because a punch cost seconds; a dial costs milliseconds
again. The one exception is §3.12's: the posts of one run share a connection,
for the length of that run.

### 3.12 A capture is N posts, and a run lives while its asker listens (bl-769b)

yog `docs/REMOTE.md` §5.7 is the authority; this is what thrall does about it.
It amends three things this document used to say flatly: that a capture is one
post, that a child has two minutes, and that the capture limit bounds a run.

**The switch is the server's edition and nothing else.** Every dial reads the
server's preface, and the channel keeps the edition it states
(`Channel::streams`). At 28 or more — the stamp of `partial` — every run of
every tool is posted in pieces. Below it, every run is one capture under the
two-minute deadline and the per-run limit, exactly as before. There is no
per-entry key and no flag: a switch would be a second form.

**What a streamed run does, in order.**

1. The loop hands the executor a place to post (`run::Handoff`'s third
   argument). The executor pumps the child's pipes as it always did.
2. Whenever either stream holds text, or ten seconds have passed with none
   (`exec::CADENCE`), it posts `{op: complete, invocation, partial: {stdout,
   stderr}}`. Text is cut where no character is split
   (`exec::stream::boundary`): the head of an unfinished character stays
   behind for the next post, so the posts concatenate to exactly what one
   transcode of the whole would have produced.
3. Every post of the run rides one connection (`channel::Line`,
   `Channel::post`), opened by the first.
4. When the child exits, the last post carries `capture`: the exit code and
   only the text not yet posted.

**What the answer to a post does** (`run::held::run`).

| Answer | The child | The channel |
|---|---|---|
| Refused in band — nobody polled for thirty seconds, or the slot is gone | Stopped by the cascade (§3.5) | Reads on. The run is dropped and nothing is posted for it again. A refusal of the `capture` post is dropped the same way. **Never the end of the channel** — it is the asker's ordinary stop |
| The wire, on a `partial` | Stopped: a run nobody can be told about has no asker | Dialled again (§3.8), carrying nothing |
| The wire, on the `capture` post | Already exited | Dialled again, and the capture — the unposted remainder — is posted first on the next dial, as §3.8 always had it. A pushed job (§3.13) posts it again itself, on its own connection, after the redial's waits, until it is answered or the channel is over |
| An answer no gesture can earn | Stopped | Over, as at any leg |

**One dial is tried twice.** A run's first post opens its connection, and a
ladder that cannot be climbed is climbed once more, with no wait
(`channel::REACHES`). Nothing else is retried: a post is an append and states
no offset, so one that was written and whose answer was lost may have landed,
and sending it again would make the asker read that text twice.

**The limit bounds a post.** A streamed run's pipes are read no faster than
they are posted: a buffer at `exec::CAPTURE_LIMIT` stops being read until the
next post empties it, the child waits on its own write, and nothing is dropped.
The final read after the child exits is unpaced and keeps what fits, with the
old sentence for anything past it — which takes a megabyte arriving between
the last post and the exit.

**What it costs, said plainly.** A streamed run has no deadline of this box's.
A tool that hangs runs for as long as its asker keeps polling, and the party
that stops it is the server refusing a post. To a server that does not push,
a foot is still serial per channel (§2), so a long model call there is a tool
call waiting; to one that pushes, nothing waits (§3.13).

### 3.13 Push, not poll (bl-a7f0; yog REMOTE §5.8)

yog `docs/REMOTE.md` §5.8 is the authority; this is what thrall does about it.

**The switch is the server's edition.** Every dial reads it (§3.12); at 32 or
more — the stamp of `holding` — the channel pushes (`Channel::pushes`). Below
it the loop is the serial one, byte for byte. It is one loop
(`run::hold`): a serial read is a read that ends after its one frame, and an
empty serial answer is read past exactly as a heartbeat is. Only two things
differ, and both turn on the one predicate: which read is sent and how its
answer is read (`run::hold::read`), and whether a job runs here, in turn, with
the set asserted again after it — or on a thread of its own.

**What a pushing channel does, in order.**

1. It dials and advertises. Its own read is not open, so nothing is
   superseded.
2. It opens one read stating `holding` — every job it is running, computed
   from the job threads at that moment (`run::pushed`), the empty list
   included — and keeps that connection open.
3. Each frame with a row starts that job at once on its own thread, unless the
   id is already running. There is no limit and nothing is queued here.
4. Each job is `run::held::run` on a clone of the channel: its posts ride a
   connection of its own, never the read's.
5. An empty frame is a heartbeat and is read past. The channel's read bound
   (`channel::line::READ_TIMEOUT`, two minutes) is exactly four heartbeat
   intervals, so a quiet read fails on the socket and is the wire: the redial
   dials again (§3.8), advertises, and re-opens the read with `holding`.
6. A `superseded` frame ends the channel as it always did (§3.8), and the
   channel then **waits for every job it started** before it reports itself
   over, so a process whose channels have all stopped never exits with a job
   unposted.

**When an id leaves `holding`: when its job's thread ends.** That is when its
final post was answered — landed or refused — and also when the run was
dropped on a `partial` that could not be posted: refused (the server ended the
slot in doubt, REMOTE §5.7) or swallowed by the wire (the executor stopped the
child, §3.12). REMOTE §5.8 names only the first; the other two end the run with
no final post to answer, and an id held for a run that no longer exists would
be listed forever. Unlisting it is safe either way: the server has already
ended a refused slot, and answers a posted-for slot that is no longer listed
in doubt. A final post the wire swallowed keeps its id listed and is posted
again by its job until it is answered (REMOTE §5.6 ruling 1's note) — or until
the channel is over, which drops it as the serial loop's `Over` does.

**The hazards, and their answers.**

- **Locks.** None: the list is the read thread's own vector of job handles, a
  job hands back only that its thread ended (`JoinHandle::is_finished`), and
  the one cross-thread flag — the channel is over — is an atomic. `src/state.rs`
  stays unbuilt.
- **Many children at once.** Every child is still forked at `src/spawn.rs`;
  `std` opens its pipes close-on-exec, and this program writes no executable,
  so the fork-to-exec window (no-bare-fork's ETXTBSY) has nothing of its own to
  leak in production. The suite's fork lock is unchanged.
- **Two jobs on one working directory** run at once. That is the asker's
  choice, made at the server; this foot neither serializes nor refuses it.
- **A job finishing while the read reconnects.** The old read's connection is
  dropped before the next list is computed (REMOTE §5.8.2's order), and either
  outcome is safe: listed and finished is ignored, unlisted and finished has
  nothing left to hand out.
- **The process killed with jobs running.** Children lead their own process
  groups (§3.5) and are not signalled by this process's death, exactly as a
  serial foot's one child is not; the next process lists nothing, and the
  server hands unposted work out again and answers posted work in doubt
  (REMOTE §5.8.2).

**Re-advertising after a config change is a restart.** The set is read once,
when the process starts (`serve`). A changed document takes a new process,
which advertises before it reads — ending the old process's read as
superseded, which the old one obeys after its jobs finish. Nothing here
advertises over an open pushing read.

## 4. Module map

The map is the design-time split, kept ahead of the 300-line cap rather than at
it. Rows below the line are unbuilt; each names the ball that will build it.

| Path | Role |
|---|---|
| `src/lib.rs` | Crate root. Module declarations and the crate's own statement of what it is. |
| `src/cli.rs` | The command line as a pure function: arguments in, a `Verdict` (exit code + text) out. No process state is touched, which is what lets `main.rs` be the one coverage exclusion without excluding a decision. |
| `src/main.rs` | The process entry and nothing else: argv in, stream selected by the code, exit. The single `tarpaulin.toml` exclusion. |
| `src/channel.rs` | **The channel** (bl-a4a5): one wire to one server. There is an `ask`, and a `post` that is the same ask over the connection a run holds (§3.12) — the shape of the file is the dial-in invariant. A connection is one per ask, held only while waiting; the entry's endpoints, the one kept for the run and the server's edition live here (§3.11). |
| `src/channel/line.rs` | **One open connection** (bl-769b, §3.12): the two prefaces, a request written, an answer read to its terminator, and the sentence a failure earns. Split from `channel.rs` on the seam between which server and this connection to it. |
| `src/channel/failure.rs` | Why a channel could not carry a gesture, in the two classes that differ in what to do next — the wire, and version skew (split from `channel.rs` by bl-0a8b at the pre-split band). |
| `src/channel/ladder.rs` | **The dial ladder** (§3.11, bl-bc2c): the endpoint that answered last, then every other the entry states, each one TCP connect and the mTLS handshake over it under a bound — stopping at the first that connects and verifies and saying which it was (bl-45e9). The registration door is reached through the same connect. |
| `src/channel/frame.rs` | The framing: a big-endian `u32` length, then that many bytes of JSON; a zero-length frame terminates an answer (REMOTE §3). |
| `src/channel/hello.rs` | The version preface, and this end's half of it — state the major and the edition beside it (REMOTE §3.2), confirm, refuse fail-closed naming both versions. The server's edition comes back from the confirmation, defaulted at the floor when it states none, and the channel keeps it (§3.12). The number itself is in no Rust file: the repo-root `PROTOCOL` file states it and `build.rs` compiles it into the constant this module re-exports (bl-c618), because the release gates that read it are other repositories fetching one path out of a tree they do not build. A foot never *admits*, because a foot is never dialled. It also draws §3.8's one distinction REMOTE does not: a preface that arrived and states a version this end cannot speak is skew, one that never arrived is the wire. |
| `src/channel/hello/version.rs` | The vendored numbers and nothing else (bl-6fcf): the major, the edition this build states, the floor an absent one reads as, and the edition a server must state before this foot streams to it (bl-769b). Split from the exchange because they are the SERVER's facts copied, and a re-vendor rewrites this file alone. |
| `src/channel/tls.rs` | The rustls client configuration: the operator CA as anchors, this box's leaf as its identity, and the one provider of the crate named rather than defaulted — `aws-lc-rs`, whose first key-exchange group is the hybrid post-quantum `X25519MLKEM768` (bl-9e29, 2026-12-03; `ring` before it, which has none). A peer offering only X25519 is still reached. |
| `src/channel/leaf.rs` | The foot grade, read off this box's own certificate — a DER walk, because thrall links no certificate library. |
| `src/channel/material.rs` | What an entry holds, and the three answers a directory can give: nothing, half, or a channel — the address read as a list, one endpoint per line (§3.11). It only reads; `register` is what files one. |
| `src/channel/entries.rs` | The entries this box holds, one per channel. A refusal is one entry's, never the set's. |
| `src/config.rs` | **The operator's document** (bl-05fe): what this box offers, and the projection that drops the local half. The gate on what is enabled. It also holds `EXAMPLE`, the worked document compiled in from `docs/tools.example.json` so `thrall --example-tools` can print it on a box that has only the binary (bl-bb7d). |
| `src/tools.rs` | The advertised element — the three facts REMOTE §5.1 fixes, in one spelling spent by the wire and by the document alike, and the check that a set is addressable. |
| `src/json.rs` | The strict field reads every decoder here shares: a missing field, a mistyped one and a wrong-shaped one each refuse with the key an operator typed. |
| `src/gestures.rs` | **The foot set** (bl-a2ea): `advertise`, `invocations`, `complete`, and the answers they can earn. The enumeration is the enforcement thrall can keep — there is no spelling here for a fourth verb. |
| `src/invocation.rs` | What crosses the routing leg: the invocation a foot is handed and the capture it hands back, each in one strict spelling. |
| `src/run.rs` | **The loop**, and the three seams that are parameters: what runs a command (`Handoff`), where a channel says something while it is still serving (`Notice`, §3.7) and where it waits between dials (`Pause`, §3.8). All three are effects no test can read back, so the one implementation of each is `src/main.rs`'s — which is what lets the whole conversation be tested against a real server, a one-line executor and two recorders. This file itself is `fan`: every channel this box holds, one thread each — and `served`, which says a channel's terminal sentence in that channel's own thread rather than at the join (§3.9). |
| `src/run/hold.rs` | **One channel's conversation** (split from `run.rs` by bl-916d): present, wait, hand off, answer, present again — or, to a server that pushes, present once and start each pushed job (§3.13). One loop for both. |
| `src/run/hold/read.rs` | **The read, in its two forms** (bl-a7f0, §3.13): answered once and the connection dropped before any of it runs, or held open and read a frame at a time. |
| `src/run/pushed.rs` | **The jobs a pushing read has handed this channel** (bl-a7f0, §3.13): each on its own thread and its own connection, `holding` read off the threads still running, a swallowed final post posted again, and the wait for them all when the channel is over. |
| `src/run/hold/ending.rs` | **How a channel ended, and who ended it** (split from `hold.rs` by bl-5d62): the `Ending`, the party that failed, and the leg it failed at — the classification of §3.8's table, kept apart from the conversation that produces it because they are two questions. |
| `src/run/held.rs` | **The capture going back** (bl-f9d2): one invocation run and posted — once, or in pieces with a refused post dropping the run (bl-769b, §3.12) — and the one this process is still holding when that post fails on the wire — carried out with the ending and posted first on the next dial, ahead of the read that releases the server's lease (§3.8, REMOTE §5.6 ruling 1). |
| `src/run/redial.rs` | **One channel's lifetime** (bl-916d): the endings worth another dial, the backoff that settles, and the sentence said in the meantime. It is a separate file because it is a separate question — what happened, against what to do about it — and because its whole decision is three numbers and one line of arithmetic, testable as values. |
| `src/exec.rs` | **The executor's dispatch** (bl-4cda): which entry an invocation names, whose working directory it may run in (§3.4's `subject_cwd`), and the three facts that come back. Every outcome is a capture — a tool that ran, one that overran, one nobody was listening to, a name this box does not carry, a command that would not start. |
| `src/exec/stream.rs` | **A run posted while it is produced** (bl-769b, §3.12): the cadence, and where a stream may be cut so no character is split. |
| `src/exec/child.rs` | One child, from the fork to the capture: the spawn, the poll that is also the drain, and the cascade that stops a tool which will not stop itself. Split from `exec.rs` when the drain moved into the poll (bl-6c14) — the seam is *deciding what to run* against *running it*. |
| `src/exec/pipes.rs` | The child's three pipes, pumped without blocking and read within a bound (bl-6c14, bl-6028; §3.5). A read answers with what the pipe holds now, so a write end a helper still holds cannot outlast the invocation — and the drains and the input feed stop being threads, because none of them can block any more. Past `exec::CAPTURE_LIMIT` it keeps reading and stops keeping, counting what it dropped so the capture can say so — unless the run is posted in pieces, when it stops reading until the next post has emptied the buffer (§3.12). |
| `src/serve.rs` | What `thrall run` does: read the document, read the channels, serve until they stop. There is no success exit, so none is spelled. |
| `src/paths.rs` | The one data root, named by `$XDG_DATA_HOME` or `$HOME` and by nothing of thrall's own. Neither set is a refusal, never a relative guess. |
| `src/register.rs` | **`thrall register <url>`** (§3.3, bl-bc2c): the claim in the order it happens — read the URL, make a key, post the public half, judge the reply, file the entry, say the word, dial the wire once. Also `web_roots`, the one place `webpki-roots` is named. |
| `src/register/url.rs` | The registration URL read as three facts — where to connect, the `Host` to state, the path to post to — with every part judged before a byte is sent. |
| `src/register/key.rs` | The P-256 pair made with `ring`, its public half wrapped as `SubjectPublicKeyInfo`, PEM written by hand, and the confirmation word — pinned to yog's vector. |
| `src/register/post.rs` | The one HTTPS request: hand-written HTTP/1.1 over `rustls`, roots as a parameter, the reply read under a cap, and anything but a `200` one answer. |
| `src/register/claim.rs` | The door's reply read as a claim, and the claim filed as an entry: a directory made once and never overwritten, the key at 0600. |
| `src/spawn.rs` | **The spawn boundary.** Every child process is built AND forked here — nowhere else builds a `Command`, and nowhere else spends one. It decides three things a spawn site could forget: the git-environment scrub, the **process group** the child is born leading (bl-a78e, §3.5), and the fork lock the suite needs. **Founded by bl-a4a5**, before it had a production tenant, which is the point of the row: a boundary rule that arrives after the first spawn site is a rule that has to be argued with. |
| `src/sys.rs` | **The confined `unsafe` file**, and it holds two things, both raw process effects `std` does not wrap. Signalling a process GROUP, which `std` has no spelling for at all (`Child::kill` is `SIGKILL` to one process, and there is no `Child::terminate`); the sign guard did not move when the group arrived (§3.5) — the negation is this file's, the callers pass a positive id. And putting a pipe into non-blocking mode (bl-6c14), which `std` spells for sockets and for nothing else — a `ChildStdout` has no `set_nonblocking`, and borrowing the socket one by wrapping the descriptor in a `UnixStream` would read the pipe with `recv(2)`, which a pipe refuses. Both are declared rather than depended on: `kill(2)` and `fcntl(2)` are in the libc `std` already links, so neither costs a crate, a build script or a lockfile line. |
| `src/state.rs` | **The lock chokepoint.** Every `Mutex`/`RwLock` in the crate. Unbuilt, and it stayed that way: the only cross-thread hand-offs thrall has are a `JoinHandle`'s own answer (the pipes a child writes, the sentence a channel ends with, whether a pushed job is still running) and one atomic flag (§3.13), which need no lock. The suite's fork lock is **not** a tenant — a test's serialization lock is scaffolding, and the rule's own text sends it to `src/test_support.rs`. |
| `src/corpus.rs` | `cfg(test)` only. **The server's conformance corpus, vendored as literal text** (REMOTE §3, bl-e0f0): the protocol number and the frames of every shape a foot speaks, copied from yog rather than derived from anything here. `corpus/tests.rs` pays what §3 says a client owes them — decode every frame, and round-trip every request byte for byte. It is the crate's one statement of what the FAR end says, which is why the stand-in server reads its version from here and not from the pin it is testing. |
| `src/corpus/ledger.rs` | `cfg(test)` only. **The server's shape ledger, vendored** (REMOTE §3.2, bl-6fcf, §3.6): the floor, the deprecation list, and the reads a replay walks a signature by. What a stamp is FOR lives here; what the stamps ARE is the file below. |
| `src/corpus/ledger/shapes.rs` | `cfg(test)` only. The seven shapes a foot speaks, every field path stamped with the edition it appeared at, copied key for key out of `corpus/shapes.json`. A file of data, so a re-vendor's diff is the whole file and reads as one. |
| `src/corpus/replay.rs` | `cfg(test)` only. **The two replays a consumer owes** (REMOTE §3.2, §3.6): projection — one record replayed at every edition a server can be at, with every key stamped above it deleted — and word mutation, a token no build has heard of in every string-typed path but `kind`. It replaces the by-hand frame-by-frame comparison every re-vendor up to 18 was paid for. |
| `src/test_support.rs` | `cfg(test)` only. The scratch directory, the fork lock, the stand-in server, the recording notice sink (§3.7 — a serving foot writes to stderr, and a test cannot read that back), and the certificate mint the suite performs on the operator's behalf. |
| `src/test_support/door.rs` | `cfg(test)` only. The stand-in registration door: an HTTPS listener under the mint's server leaf that takes one request with no client certificate and answers what the test hands it. |
| `src/packaged_tests/embeds.rs` | `cfg(test)` only. **What the build reads, and whether it ships** (split from `packaged_tests.rs` by bl-bb7d): every compile-time embed under `src`, resolved against the file that names it and held to both halves of the policy — the class `is_ruled_in` admits and the path `cargo package --list` actually carries. It was a prohibition (*there are no embeds*) until the crate wanted one; a prohibition that has to be lifted the first time it binds was never the check. |
| `src/packaged_tests.rs` | `cfg(test)` only. **The publication guard** (bl-d25a): what `cargo publish` would upload, read off the real `cargo package --list` and judged against the classes `Cargo.toml`'s `include` allowlist rules in — both directions, since a shape guard dies by matching nothing. It is in `src` rather than a `tests/` crate because it forks a child and the spawn boundary is `pub(crate)`; an integration crate could only reach a bare `Command::new`, which the confinement rules refuse. |

| `src/mcp.rs` | **The bridge verb** (§6.2, bl-e104): `thrall mcp <tool> -- <server argv>`, an ordinary tool command whose program is this binary — input on stdin, the server spawned through the boundary, one `tools/call`, the capture on stdout, the server torn down. Its answer is an `invocation::Capture` and not a `cli::Verdict`, because it is being run AS a tool: the three facts are what the executor at the far end will post, and a failure still writes to stdout. |
| `src/mcp/rpc.rs` | The stdio transport and the requests a bridge makes — `initialize`, `tools/call`, and `tools/list` for the pin — as strict hand-read frames in `json.rs`'s style. The teardown is a `Drop`, so no early return can skip it. |
| `src/mcp/render.rs` | Content parts to capture bytes (§6.5): text in order, structured content as its JSON, a non-text part as one line naming what was dropped. |
| `src/mcp/pin.rs` | **The operator verb** (§6.3, bl-b6ab): `thrall mcp pin -- <server argv>` — one `tools/list`, printed as complete document entries for the operator to paste, annotations on stderr, nothing written. It refuses no name: a name that is not a single path component, or one that collides, is refused at `config::read` like every other, so the operator meets one answer to that question rather than two that could disagree. |

**There is no flat material root, and its absence is a simplification rather
than an omission** (bl-a4a5). Upstream a client box also holds material
directly under `wire/`, because that same directory is where a *server* keeps
the address it binds. A foot never binds anything (§2), so that second meaning
does not exist here and one shape covers every case: every channel is an entry
at `wire/workspaces/<leaf>/`, and a box that dials one server has one entry. The four
file names inside are REMOTE §8.2's, unchanged, so a pair the operator minted
for a client box is filed the same way whichever program reads it, and so is
the entry `thrall register` files (§3.3). `address` is a list (§3.11).

The last three rows are named by their **confinement rules** (bl-1827) rather
than by the code that will fill them, and the naming is deliberately ahead of
the code. A confinement rule has to name one location before the first site is
written, or the first site picks the location by being written — and a rule
that arrives afterwards is a rule that has to be argued with. Each rule's
`ignores` list is the one location authority for its kind: a site is added to
the named file, never a path to the list, because a second confined file is two
inventories, which is no inventory.

**A rule with nothing in `src` to match cannot be measured by scanning `src`.**
All four confinement rules are still in that state and always will be — their
one lawful site is inside the file each `ignores` — which is how a rule passes
as green forever. They are proved from the other direction instead: `make
rules-audit` runs every rule ALONE, by the id in its own file, against
`rules/fixtures/violations.rs`, and fails the rule that flags nothing.

---

## 5. Deferred directions

Recorded so nobody builds toward them by accident, and so nobody re-litigates
them from scratch.

### 5.1 The MCP bridge (bl-d5d6)

**No longer deferred — ruled in §6** (bl-3b03). The two properties this stub
named — yog never learns MCP, the local config stays the gate — are
§6.1 and §6.3, and the four questions bl-d5d6 left open are answered at
§6.3 (names), §6.4 (lifetime), §6.5 (content) and §6.8 (no passthrough).

### 5.2 What is deliberately absent from the gate

- **A post-publication scan of the crate on the registry.** The two halves of
  the disclosure gate have both landed and neither reaches this. The early half
  is the scanner (bl-e878): the tree, the commit message and the store op's own
  commit are read by one rule table before anything is written, on the author's
  box, bypassably. The late half is `.github/workflows/store-scan.yml`
  (bl-e95a), which runs that same scanner over the published `balls/tasks` ref
  daily, on dispatch and on a rule-table change — the only check an author
  cannot switch off, detecting rather than preventing, since by then the remedy
  is a history rewrite. `main` needs no such job: CI runs `make leak-scan` over
  that tree on every pull request and every push. What remains absent is the
  **third** published surface bl-006e's publish half opened, and it is the one
  where a hit has no remedy at all — a git ref can be rewritten, a published
  version cannot, and yanking it leaves it downloadable. What stands between a
  leak and that surface is the `include` allowlist and `src/packaged_tests.rs`,
  which judge file CLASSES; the CONTENT of a shipped `src` file is read by the
  tree scan before it is committed and by nothing after. No workflow can close
  that — a scan after the fact would find what cannot be withdrawn — so it is
  the publication checklist's, run by a person, every time. That is worth
  stating plainly rather than implying a gate that reaches further than it does.
Nothing else. The confinement rules that stood here — `unsafe`, the lock
chokepoint, the spawn boundary — landed in bl-1827, ahead of the surfaces they
govern, and §4 says where each one points and why that order is the right one.
The founding's objection was real and is answered rather than waived: a rule
with nothing to measure passes as green forever, so `rules-audit` stopped
measuring rules by scanning `src` and now measures every one of them,
individually, against its own deliberate violation.

---

## 6. The MCP bridge (bl-3b03)

**Ruling: the bridge is the foot's.** thrall is the Model Context Protocol
(MCP) *client* in the suite: it speaks MCP to servers on its own box and
advertises their tools up the wire as ordinary entries of its tool document.
yog learns no verb, no field and no transport; litany learns nothing at all.
The web tool is the first server pinned this way. What follows is the
reasoning, the mechanism, and the contracts the four children implement.

MCP, for this document: a JSON-RPC protocol in which a **server** (a process
that fronts some resource — a database, a SaaS API, the web) publishes a
catalog of **tools** — each a name, a description and a JSON Schema for its
input — and a **client** calls them. The catalog is exactly the shape of a
REMOTE §5.1 advertisement, which is the whole reason the bridge is cheap.

### 6.1 Placement, and why there is one answer and not two

Three homes were weighed (usability round 1, TRIAGE ruling 8: *MCP before
web; the bridge is the general path*):

- **Server-side** — a `litany-tool-mcp` binary yog ships beside its embedded
  litany, the framing of litany's `docs/DESIGN_MCP_BRIDGE.md`. **Dead on
  arrival in this suite**, and not on taste: yog's router is total and its
  driver keeps no local executor (REMOTE §5, *the server's driver keeps no
  local executor*), so nothing beneath yog ever resolves a `litany-tool-<name>`
  binary — every tool call is adjudicated, queued to a foot's mailbox and
  executed on that foot's box, and a granted name no foot advertises and
  yog does not implement is refused in band (REMOTE §5.4's ladder, rung 4).
  A bridge in that slot would be a binary nothing forks.
- **Foot-side** — this section. It is also what REMOTE §5.4's own closing
  paragraph named, deferred, and what bl-d5d6 filed.
- **Both, with a ruled default** — refused. Two homes for one capability is
  two adjudication stories, two credential stories and two places for a
  server's quirks to be handled differently; REMOTE §5's *one pipeline, and
  there is no second one* is the same refusal one layer up.

Four facts pick the foot, and each is a law this suite already has:

1. **The layer law** (yog VISION §2): mechanism sinks, policy rises. Speaking
   a wire protocol to a process is mechanism, and the component already on
   the box, already spawning operator-named argv, already owning *what this
   box will run* is the foot. What rises is exactly the policy — which
   servers, which of their tools, what each reaches — and each of those has
   a home above: the tool document (this box's operator), the workspace
   policy (yog's operator, §6.6).
2. **Blast radius** (yog DESIGN §3.1; §16.2's *nothing ambient*): an MCP
   server's credential is a fact about a box, not about the world. The foot's
   document is out of world by construction (§3.4: *it describes this
   machine*), its local half never crosses the wire (REMOTE §5.2), and a
   credential that sat beside yog would be one every workspace yog hosts
   could spend.
3. **Fleet reach**: the servers are where the resources are. A database
   server on box 2 runs on box 2; the foot on box 2 is the process that can
   spawn it, and REMOTE §5's subject-locality invariant — *a tool executes
   where its subject lives* — says that is the only honest executor.
4. **Adjudication is already total over routed names** (yog bl-72bd): a foot's
   tool reaches `yog tool-control` like every other, and the control's answer
   for a tool it cannot read is a hold. A bridged tool needs no MCP case there
   — it is a routed name, which is the case the control already has (§6.6).

### 6.2 The mechanism: the bridge is a tool command, and the command is thrall

`thrall mcp <tool> -- <server argv...>` is a subcommand that behaves as an
ordinary tool command under the document's stdin/stdout/exit-code contract
(§3.4, README *The tool document*). A pinned MCP tool is therefore a plain
entry:

```json
{
  "name": "fetch",
  "description": "Fetches a URL from the internet and extracts its contents as markdown.",
  "input_schema": { "type": "object", "properties": { "url": { "type": "string" } }, "required": ["url"] },
  "command": ["/usr/local/bin/thrall", "mcp", "fetch", "--", "uvx", "mcp-server-fetch"]
}
```

**The document gains no key.** `config::read`, the advertisement projection,
`exec` and its deadline are untouched, and deleting the entry deletes the
capability (§3.4). One invocation: read the input from stdin, spawn the server
through the spawn boundary, `initialize`, one `tools/call {name, arguments:
input}`, render, exit, tear down. Contract and tests are bl-e104's body.

**The teardown is the bridge's own act and not the executor's** (amended by
bl-e104; the section as ruled said the server sat inside the process group the
§3.5 cascade already signals, and that is not what the boundary does). Every
child built at `spawn::command` is born LEADING a group of its own — the
server included — so a cascade aimed at the bridge's group does not reach the
server's. The bridge therefore performs §3.5's cascade itself, one register
down and on its own subject: close the server's stdin, which is the stdio
transport's own shutdown and what a well-behaved server leaves on; wait a
grace; then signal the server's group unconditionally, so a helper the server
started cannot outlive the invocation either. The one case that reaches past
it is the bridge being killed outright rather than asked, where no teardown of
any kind runs — and there the closed stdin is what the server sees, which is
the same end of file it was going to be asked with.

**Transport is stdio and only stdio.** A remote or HTTP server, and any OAuth
flow, is refused until a named deployment needs a specific one — and when it
does, it is still a server argv on this box (a local stdio proxy the operator
installs), so the seam does not move. litany's §4 ruling, carried over.

### 6.3 Pin: discovery is an operator act, once

`thrall mcp pin -- <server argv...>` runs the server once, requests its
catalog (`tools/list`) and prints every tool as a complete entry in the shape
above, with `command` naming this binary's absolute path. **It writes
nothing**: the document is operator-authored (§3.4), and the allowlist is the
paste — the operator copies in the entries they vouch for and no others.
Never a server's whole catalog: an unpinned tool costs nothing and a pinned
one costs its schema in every prompt of every role that loads it.

- **Names**: the MCP name verbatim; a prefix is the operator's edit. A name
  that is not a single path component, or that collides with an entry already
  in the document, is refused where every such name is refused today —
  `config::read`, at the next `thrall run` (bl-d5d6's first question).
- **Annotations are commentary, never advertised.** Servers hint at a tool's
  reach (`readOnlyHint`, `destructiveHint`, `openWorldHint`). Pin prints them
  on stderr for the operator writing yog's policy row (§6.6) and
  puts none of them in the entry: REMOTE §5.1 admits nothing yog stores and
  cannot check, and a hint from an untrusted server is exactly that.
- **Drift**: a server whose schema moved surfaces as its own in-band error on
  the next call (non-zero exit, the server's sentence). The remedy is a
  re-pin. There is no live catalog, no `list_changed` receiver and no
  auto-advertise — the advertisement changes when the operator reconfigures
  the box, which is REMOTE §5's rate-of-change ruling.

Contract and tests are bl-b6ab's body.

### 6.4 Lifetime: the server's is contained in the invocation's

Per invocation: spawn, handshake, one call, tear down (bl-d5d6's second
question). The per-channel rule (§2) is untouched because nothing
outlives the call; §2's *it holds no world* stays true because there is no
resident connection to be state; and every failure — would not start, no
handshake, died mid-call — is one observable, a non-zero exit with a sentence.
The cost is a server start per call, which for an `npx`/`uvx`-hosted server
is seconds. **A warm server is deferred until a deployment measures that
cost** (the acceptance child records the number); if it is ever paid for it
lives behind the same argv, invisible at the document and at the wire.

### 6.5 Content: a capture is text

Text parts, in order, each on its own line; `structuredContent` as its JSON
when no text part is present; a non-text part (image, audio, resource blob)
replaced by one line naming its type, mime type and byte length, dropped and
said so (bl-d5d6's third question). `isError: true` writes the content and
exits 1. A capture is text because a tool result is a model's message (REMOTE
§5.3); an image a vision model could read is a later ask with its own ball.

### 6.6 Adjudication: opaque, held, then a row the operator writes

A pinned tool reaches yog's control as `<client>_<tool>` with an input
shaped by the server's schema — no `command` field — so yog's routed lane
classifies it **opaque** and the shipped table **holds** it (yog bl-72bd): the
first call parks for the operator with the tool and its input in front of
them. Fail-closed by default, which is the right default for a tool whose
reach the adjudicator cannot read (§3.5's honesty clause, from the far side).

The standing answer is one line in the workspace's `capability.yaml`:

```yaml
rules:
  box2_fetch: open-world
```

— the operator's own statement of what that tool on that box reaches, keyed
on the **host-qualified** name because the same server on two boxes is two
trust decisions (REMOTE §5, *locality rides in the name*). The hold sentence
names that row as the way out. That is yog bl-b65d; the effect vocabulary
gains no class and the file gains no key. A shell-shaped MCP tool — one whose
input carries `command` — is classified by its line like every other shell,
and a row does not outrank the line.

Two things are refused so that this stays exact. The foot never advertises a
class (§6.3). And there is no generic `mcp_call {server, tool, arguments}`
passthrough (bl-d5d6's fourth question): one entry per tool, so the load act
on the far end names one, the policy row names one and the hold shows one —
the same reason the far end has one `clients` tool with named ops and not a
`call`.

### 6.7 Credentials: the server's, on the box

A server's token lives in the server's own argv — or in the wrapper script the
operator writes on this box, which is the document's existing answer to *a
tool that wants a shell* (§3.4). Nothing credential-shaped enters the
document (the leak gate refuses it), nothing is placed in thrall's environment
by thrall, and nothing crosses the wire, because the local half never does.

**Reach**: a foot is per box and per enrolment, so a credential's reach is
the foot's. A workspace that must not share one is served by its own foot —
its own leaf, its own data root, its own document — which is the blast-radius
ruling applied at the layer that owns the credential. The bridge scrubs its
known secret values from any sentence it emits and never quotes the server's
argv or environment: a spawn failure loves to quote the command line, and
that line is where the token is.

**And what a transport sentence names INSTEAD is the tool** (bl-3c8d). The
first version named the argv's first word, which is the one word this rule
leaves available — and that word is nearly always a launcher (`uvx`, `npx`,
`pipx run`, `docker run`), i.e. exactly the process that is not the server.
*the MCP server "uvx" ended before answering initialize* sends an operator to
read the launcher's documentation for a server's fault. The name the operator
typed costs nothing, carries no argv, and is the same word the document, the
roster and yog's hold sentence (§6.6) already spell. The one sentence
that still names the program is the spawn failure, where it is the right
answer: nothing has become a server yet, and what would not start is the file
this box tried to execute. `thrall mcp pin` names the program too, having been
given no tool name to use.

### 6.8 Refusals

- **No MCP in yog or litany** — §6.1. Not a verb, not a field, not a transport.
- **No new key in the tool document** — §6.2. The bridge is a `command`.
- **No live discovery, no auto-advertise, no catalog surface** — §6.3.
- **No resident server** — §6.4, until a measured cost says otherwise.
- **No HTTP/SSE transport** — §6.2, until a named deployment.
- **No class on the wire** — §6.3, §6.6.
- **No generic passthrough** — §6.6.
- **No native fetch in thrall or in yog** — §6.9.

### 6.9 The web tool is the first pinned server

litany bl-4409 asked whether the suite's missing fetch is a native tool or the
bridge's first server, and asked for the general path to be decided first so
the specific one is not a second home. It is the first server. A fetch is a
machine's act and yog executes none (REMOTE §5.4: *nothing new goes
into the server that a thrall could advertise*); a fetch native to thrall
would be this crate carrying HTTP, HTML-to-markdown and pagination — code
whose whole subject is the web's quirks, the trusted-computing-base argument
litany made against an in-process bridge, applied here. The reference
`mcp-server-fetch` already does all three and needs no credential, which is
why it is also the acceptance story: litany's §7 Slack swap never ran because
nobody supplied a workspace token, and a fetch needs none.

So `docs/tools.example.json` gains a `fetch` entry (bl-b6ab), the README says
it is a pinned server and that its runtime is the operator's to install, and
a web *search* — which needs a credentialed provider — is the operator's own
pin, exercising §6.7.

**It was pinned and called for real** (bl-b6ab): `mcp-server-fetch` under
`uv tool install`, pinned by this verb, pasted, and one page fetched through
`thrall mcp fetch`. Two facts came back that no fixture would have produced.
The description a server states is **prose aimed at a model** — the reference
fetch server's tells the reader it now has internet access and to say so —
which is why it is carried verbatim into the operator's document where they
read it before pasting, and why the README says as much beside the entry. And
a server's own CHILD writes to the stdout it inherited, which is the bridge's
transport: this one bootstraps a node helper on a box's first fetch, and its
package-manager warnings arrived mid-conversation as prose. §6.2's transport
therefore skips anything that is not the answer in flight, a line that is not
JSON included — the general rule it already had, with the special case that
sat inside it removed. `bash` reaching the web is already visible to
yog's control (`curl` and `wget` classify open-world in the shipped
ruleset); what the pinned tool adds is a name in the roster and a row in the
policy, which is what bl-4409 meant by *visible*.

### 6.10 Children

Four, each one lane-day, tagged `usability-r2`:

1. **thrall bl-e104** — `thrall mcp <tool> -- <server argv>`, the bridge verb
   (§6.2, §6.4, §6.5).
2. **thrall bl-b6ab** — `thrall mcp pin`, and the `fetch` example entry (§6.3,
   §6.9).
3. **yog bl-b65d** — the `rules:` row keyed on a routed tool's host-qualified
   name, and the hold sentence that names it (§6.6).
4. **thrall bl-73db** — the round trip: `mcp-server-fetch` through a yog
   server, first call held, row written, page read; the wall time of one
   fetch recorded against §6.4.

The sibling amendments land beside this section: yog REMOTE §5.4's closing
paragraph (yog bl-df52) and litany `docs/DESIGN_MCP_BRIDGE.md` §10 (litany
bl-795c). litany bl-0f26 and bl-4409 and this repo's bl-d5d6 close superseded
by the four above.
