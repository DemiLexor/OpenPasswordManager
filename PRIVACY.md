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

## Browser extension

The OpenPassword extension for Chrome and Edge talks only to the OpenPassword app on the same computer, through Chrome
native messaging, over a channel that is end-to-end encrypted and paired with a code you confirm in the app. It never
talks to a server.

- **What it handles:** the address of the page you are on (to find that site's logins in the app); the passwords,
  passkeys and one-time codes you choose to fill; the username and password of a form you submit, so it can offer
  to save them; and which provider (Google, Facebook…) you used to sign in to a site, so it can offer to remember it.
- **What it stores in the browser:** the pairing key with the app and your password-generator preferences, in
  extension storage on this device. A pending "save this password?" prompt is kept in memory only, for up to 3 minutes.
- **What it never does:** send data to CloudBird Technologies or third parties, track your browsing, run remote code,
  or show ads. Its data is not sold or used for anything other than filling and saving your passwords.

## Who we are

OpenPassword is developed by **CloudBird Technologies** (maintainer: DemiLexor).

Questions: open an issue at https://github.com/DemiLexor/OpenPasswordManager/issues.
