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

## See Also

- [SigmaOS-email-client](https://github.com/AaryanSinghChauhan09/SigmaOS-email-client)
- [SigmaOS-thunderbird](https://github.com/AaryanSinghChauhan09/SigmaOS-thunderbird)
- [SigmaOS-claws-mail](https://github.com/AaryanSinghChauhan09/SigmaOS-claws-mail)
