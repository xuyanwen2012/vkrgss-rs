# Tasks

## 1. Package

- [x] 1.1 Copy the documents and licence texts of the list of `dist` below `assets/` of the APK. Verify: the test of `apk` for the scenario "Licence texts in the APK" passes, and `aapt2 link -A` packs files without an extension and in directories.
- [ ] 1.2 Build an APK. Verify: `unzip -l` names the files of the scenario "Licence texts in the APK", and the app starts on a phone.

## 2. Documents

- [x] 2.1 `docs/building.md`, `docs/releasing.md`, `THIRD-PARTY.md`, `CHANGELOG.md`. Verify: `cargo test -p xtask --locked` passes.

## 3. Integration check

- [ ] 3.1 Run the full gate. Verify: the CI of the pull request passes on x86-64 and aarch64, and `openspec validate carry-licence-texts-in-the-apk --strict` passes.
