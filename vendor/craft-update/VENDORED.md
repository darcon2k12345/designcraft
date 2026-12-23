# craft-update (vendored)

A copy of `crates/update` from https://github.com/storytold/craft-libs at commit
`48083dd36e06fd27bea8f64c15627e7e7fa20ffc` (MIT OR Apache-2.0; see LICENSE-MIT, LICENSE-APACHE and NOTICE here). The manifest was
made standalone (workspace-inherited fields written out; the screenshot tests and their
dev-dependencies were left out). Four behavioural changes:

- `src/detect.rs`: a Windows Installer entry counts as ours when its publisher is `Patronus` (as
  well as the previous publisher, `Learning Machines LLC`, so installs made before the rename are
  still found and upgraded).
- `src/msi_migrate.rs`: the suite folder under Programs is `Patronus` rather than `ArtCraft`.
- `src/detect/windows.rs`: finding a Windows install in both `HKEY_LOCAL_MACHINE` and
  `HKEY_CURRENT_USER`, falling back to the package's `Craft.<stem>` uninstall entry and per-user
  default folders (`%LOCALAPPDATA%\Programs\Patronus\<App>`, then `Programs\<App>`).
- `src/msi_migrate.rs`: `MOVE_PER_USER_TO_EVERYONE` is `false`, so updating a per-user copy keeps it a
  per-user copy instead of turning it into an install for everyone under Program Files.

To move to a newer craft-libs revision, copy `crates/update` again and re-apply those changes.
