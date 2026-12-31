# Contributing to OpenPassword

OpenPassword is developed by CloudBird Technologies and maintained by DemiLexor. Thank you for helping! Bug reports, ideas, translations and pull requests are welcome.

## Reporting a bug

Open an [issue](https://github.com/DemiLexor/OpenPasswordManager/issues) with the steps to reproduce it, what you
expected and what happened, plus your Windows version and the OpenPassword version (Settings). **Never paste real
passwords, Secret Keys or vault files.**

Security problems must not go in public issues: see [SECURITY.md](SECURITY.md).

## Pull requests

1. Fork the repository and create a branch from `main`.
2. Keep the change focused; explain the why in the description.
3. Before sending it:
   ```
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cd apps/desktop && npx tsc --noEmit
   ```
4. Changes that touch cryptography, the vault format, sync, sharing or the browser bridge need tests and an update
   of [docs/SECURITY.md](docs/SECURITY.md).
5. New interface text goes in both languages in `apps/desktop/src/i18n.tsx`.

By contributing you agree that your contribution is licensed under the [MIT license](LICENSE).
