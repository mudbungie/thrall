+++
title = "PROTOCOL 20: re-vendor yog's corpus at the major that removes held calls"
created = 1796704580
updated = 1796704592
claimant = "Retraining-T1"
priority = 1
root_commit = "32be9f81c8ae1d50610ed025db0de83568b6736b"
+++
yog bl-42c7 landed PROTOCOL 20 on its main: the hold verdict, the answer op and every held key are gone, floor 33. This repository's main must carry 20 before yog may publish.

Scope: the repo-root PROTOCOL file becomes 20; yog's corpus is re-vendored whole (every fixture is restamped, shapes.json carries floor 33; the answer request and answered reply fixtures are deleted); any reader or constant derived from them follows. The foot reads no held key, so no behaviour changes.