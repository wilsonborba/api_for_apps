# Room-private visibility of existing collected events

A successful room GET issues an encrypted reference to that room generation. Existing queued view events may carry that reference in the private x-instant-entries header. Codes and references never enter the ordinary usage payload. No event, device identifier, departure, identity field or historic backfill is introduced. Traffic without collected view events produces no association.

Only freshly inserted room-template view events qualify. Cache snapshots contain the current server request IP, current authenticated account flag/masked email, existing agent and locale. They never read historical tracker profiles. Manager reads first enforce creator ownership and generation, then verify immutable committed event ID/session/sequence/timestamp references. A precommit cache orphan after rollback stays invisible. Room-generation hashed cache keys expire with the room.

Replays do not associate old events. Rows group existing sessions within one generation, with factual observation times and unavailable departure/duration. Malformed/expired hints do not fail ingestion. The 5,000-reference cap marks association_complete=false while accepting other events. The client displays this incomplete-history state. Transient storage errors retry before SQL commit.

Validation: all 106 gateway tests pass, including encrypted generation memoization, rollback ID reuse, fresh-request profile isolation, replay/capacity handling, ownership and stale-generation guards. Ordinary public-browser acceptance is recorded separately after compatible client deployment.
