+++
title = "Delete the executor's one-capture arm and the predecessor wait: nothing reaches either at major 20"
created = 1796705238
updated = 1796705238
priority = 1
root_commit = "32be9f81c8ae1d50610ed025db0de83568b6736b"
+++
bl-25a0 deleted the serial read and the one-post completion, so the loop now hands every run a place to post and every read is the held one. Three things that existed only for the deleted paths are still in the tree, each reachable from tests and from nothing in production.

1. The executor's no-post arm. run::Handoff still takes the post as an Option and run::held always passes Some. Behind the None: exec::DEADLINE, exec::TIMED_OUT, the deadline branch of exec::child::waited, and the unpaced per-run truncation in exec::pipes. Most of exec's own suite calls execute with None, so this is a test rewrite as much as a deletion. Narrow Handoff to a plain post, then delete what only None reached.

2. The predecessor wait. run::redial::PREDECESSOR and Ending::Again's predecessor flag wait out the one-reader refusal of a read, which a server at edition 29 or later never gives a restarted foot (REMOTE 5.1: an accepted advertisement ends the old read). The floor is 33. Confirm against REMOTE what a refused held read means at this major before deleting; if it is still a refusal a server can give, keep the classification and fix only the prose.

3. Reply::Advertised's wrote flag. It is decoded and required, and nothing acts on it since the re-assertion that read it is gone. Decide whether the decoder keeps requiring it.

DESIGN 3.5, 3.7 and 3.8 describe the first two as standing; they follow.