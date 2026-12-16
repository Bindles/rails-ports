# Extra standalone Rails ports

These six small Rails ports live in their own GitHub repositories on the shared
map and site. Their source is kept here so `tools/build_release.py` rebuilds
their deterministic source archives under `/packages/`; the repository sync
workflows pull those archives into the standalone repositories.

- `acts-as-list` — [Bindles/acts-as-list](https://github.com/Bindles/acts-as-list)
- `ancestry` — [Bindles/ancestry](https://github.com/Bindles/ancestry)
- `double-entry` — [Bindles/double-entry](https://github.com/Bindles/double-entry)
- `interactor` — [Bindles/interactor](https://github.com/Bindles/interactor) (catalog name `interactor-hooks`)
- `taggable` — [Bindles/taggable](https://github.com/Bindles/taggable)
- `wisper` — [Bindles/wisper](https://github.com/Bindles/wisper) (catalog name `wisper-listeners`)

Each directory is excluded from the root Cargo workspace and passes its own
fmt, clippy (`-D warnings`), test and strict rustdoc checks.
