# 3. Paperwork is local and encrypted

- **Status**: accepted (moved from cashcast, first decided 2026-11-22)
- **Date**: 2026-12-29

## Context

Immigration dates, travel history and ID numbers must not sit on a hosted service.

## Decision

- Everything private is sealed with AES-256-GCM. The key is in the macOS Keychain, never in a file.
- The file format stays `SQV1`, byte for byte.
- Agents get a redacted view. Private verbs need a terminal and Touch ID.
- Nothing about paperwork is logged, sent as telemetry or published.
- The guided application is the one trade-off: the owner lets their agent read the answers.

## Consequences

- The tracker needs macOS.
- Losing the Keychain key loses the data.
- Limits: [threat-model.md](../threat-model.md#not-protected).
