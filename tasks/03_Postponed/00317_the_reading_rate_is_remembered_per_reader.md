# The Reading Rate Is Remembered Per Reader

**Priority:** 00317
**Status:** POSTPONED — 2026-12-16, **gated on a reader identity the app does not have yet**: the rate is
remembered per reader, and the reader's reason for putting it here is the app's own shape — *"this app does
not have per reader user login mechanism"* (`00316`, the reader's answer of 2026-12-16). Until there is an
identity to remember against, the rate is per session.
**Stage:** app
**Created:** 2026-12-16
**Owner:** Agent

## Goal

The speed-reading rate a reader sets is kept and restored, so it is entered once rather than every session.

## Context

`00316` is the speed-reading mode: a window beside the chat, the reader's words-per-minute rate, one paragraph
flashed at a time. Asked whether the rate is remembered between sessions, the reader chose **per session** and
filed the remembered rate here as a feature request:

> *"It is per session because this app does not have per reader user login mechanism, however add this as a
> feature request in the postponed tasks."*

The app has no reader identity today — `ui/` is a single-user local service on :8090 with no accounts, and
`UI_Preferences.md` records no per-reader state.

## Steps

1. **Name what the rate is remembered against** — a reader identity, a profile, or a local setting the app
   already has. The choice is the task's first decision, not an implementation detail.
2. **Store the rate** — where the app keeps state today, and whether a rate belongs beside the other
   preferences or in the app's own settings.
3. **Restore it** — the mode opens at the reader's own rate rather than a default.
4. **Decide what a changed rate does** — the session's rate and the remembered rate, and which one wins when
   they differ.

## Verification

- A rate set in one session is the rate the next session opens at, with the command that produced it.
- The rate survives a restart of the app, and is not written into the archive.

## Notes

- **It is postponed, not cancelled** — the feature is wanted and the gate is the app's shape, so it returns to
  `00_Pending/` when an identity exists.
- Related: `00316` (the mode the rate belongs to), `UI_Preferences.md` (the app's recorded decisions),
  `00293` (the edition the mode reads).
