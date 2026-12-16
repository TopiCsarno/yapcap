# Contributing to YapCap

Thanks for wanting to improve YapCap. Contributions are welcome, including ones
written with AI tools. To keep review time focused on changes that fit the
project, every contribution starts with an issue, and pull requests are only
accepted for issues that have been accepted first.

## 1. Open an issue first

Before writing code, [open an issue](https://github.com/TopiCsarno/yapcap/issues/new)
that explains both the problem and your proposed solution.

**The problem**

- What is wrong or missing, and who it affects.
- For bugs: steps to reproduce, what you expected, what happened, and your
  YapCap version, COSMIC version, and distribution. Relevant lines from
  `~/.local/state/yapcap/logs/` help; remove tokens and account details first.

**The proposed solution**

- The approach you intend to take and the user-visible behaviour that results.
- Which parts of the codebase it touches.
- Alternatives you considered and why you chose this one.
- How you will test it.

## 2. Wait for acceptance

A maintainer reviews the issue and either accepts it, asks questions, or
declines it. Only start the pull request once the issue is accepted.

Pull requests without a linked, accepted issue are closed without review. This
applies to small changes too.

## 3. Open the pull request

- Link the issue (`Closes #123`) and keep the change within the scope that was
  agreed. If the approach needs to change, discuss it on the issue first.
- Follow the conventions in [AGENTS.md](AGENTS.md): no source comments other than
  the SPDX header, no clippy exceptions, files around 300 lines, and every
  user-facing string translated in both `i18n/en` and `i18n/pl`.
- Make sure these pass with no warnings:

  ```sh
  cargo fmt
  just check
  cargo test
  ```

- Add tests for behaviour changes and for the edge cases the issue describes.
- Update the README, `CHANGELOG.md` (under `[Unreleased]`), and AppStream
  metadata when user-visible behaviour changes.

## AI-assisted contributions

AI-generated code is welcome under the same rules as any other contribution. You
are responsible for every line you submit: you must understand it, be able to
explain it in review, and have run the checks above yourself. Note in the pull
request description that AI tools were used and how. Unreviewed bulk output,
speculative refactors, and changes beyond the accepted issue will be closed.

## License

By contributing, you agree that your contribution is licensed under the
[Mozilla Public License 2.0](LICENSE), the same license as the project.
