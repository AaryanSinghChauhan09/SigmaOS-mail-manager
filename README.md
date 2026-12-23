# SigmaOS-mail-manager

Email client configuration for SigmaOS.

## Features

- **Email Accounts**: IMAP/SMTP configuration with TLS/StartTLS support
- **Account Management**: Add, remove, list, enable/disable accounts
- **Default Account**: Set default email account
- **Signatures**: Per-account email signatures
- **Filters**: Email filtering rules (subject/from/body conditions)
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/mail-manager.json`

## CLI

```
sigmaos-mail-manager add-account <email> <name> <imap-server> <imap-port> <imap-sec> <smtp-server> <smtp-port> <smtp-sec>
sigmaos-mail-manager remove-account <email>
sigmaos-mail-manager list-accounts
sigmaos-mail-manager set-default <email>
sigmaos-mail-manager add-filter <id> <account> <name> <condition> <action>
sigmaos-mail-manager remove-filter <id>
sigmaos-mail-manager list-filters
sigmaos-mail-manager path
```

## Build & Test

```sh
cargo build
cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-thunderbird](https://github.com/AaryanSinghChauhan09/SigmaOS-thunderbird) — Thunderbird email client integration for SigmaOS
