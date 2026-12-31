# Privacy policy

OpenPassword is a local application. It has **no account, no telemetry, no analytics and no advertising**, and the
developer receives no data from it.

Your vault is stored encrypted on your own computer. It leaves the computer only when you decide: when you sync with
your own devices (end-to-end encrypted), share items or groups (end-to-end encrypted), make a backup or export.

OpenPassword connects to the internet only for these features, and only when you use them or turn them on:

| Feature | What is sent | To whom |
|---|---|---|
| Website icons | The website's address, to fetch its icon | The website itself |
| Breached-password check | The first 5 characters of the SHA-1 hash of each password (k-anonymity); never the password | Have I Been Pwned |
| Compromised websites | Nothing about you: the public list of breaches is downloaded and compared on your PC | Have I Been Pwned |
| Exposed e-mail addresses (off by default) | The e-mail addresses you choose to check | XposedOrNot |
| Direct import from 1Password | Your 1Password sign-in, only while importing | 1Password |

The browser extension talks only to the OpenPassword app on the same computer, never to a server.

Questions: open an issue at https://github.com/DemiLexor/OpenPasswordManager/issues.
