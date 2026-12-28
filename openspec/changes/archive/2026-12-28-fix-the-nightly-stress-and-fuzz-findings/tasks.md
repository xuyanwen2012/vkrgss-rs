# Tasks

## 1. Collector stress

- [x] 1.1 Keep the sprites of `collection_on_a_script_thread_frees_bitmaps_and_elements` until they are counted. Verify: the test passes repeatedly with `VKRGSS_GC_STRESS=1` and without it.

## 2. Findings of the fuzz targets

- [x] 2.1 Reproduce the report at `gc.c:858` of Ruby 1.8.7, fix it as a recorded patch, add the input. Verify: scenario "A constant whose name ends in an equals sign"; `cargo test -p vkrgss-ruby-sys --locked` passes.
- [x] 2.2 Reproduce the report at `variable.c:256` of Ruby 1.9.2, fix it as a recorded patch, add the input. Verify: scenario "A symbol linked from its own encoding"; `cargo test -p vkrgss-ruby192-sys --locked` passes.

## 3. Workflow and documents

- [x] 3.1 Remove the unused package source in the jobs of `nightly.yml`. Verify: the logs of the nightly run of 2026-12-28 name `packages.microsoft.com` in no step.
- [x] 3.2 `docs/vendored-security.md`, `CHANGELOG.md`. Verify: the tests of `xtask` that check the documents pass.

## 4. Integration check

- [x] 4.1 Run the full gate. Verify: `VK_LOADER_DRIVERS_SELECT='*lvp*' cargo xtask gate` exits 0 and `openspec validate fix-the-nightly-stress-and-fuzz-findings --strict` passes.
- [x] 4.2 Wait for a nightly run of `main` with the change. Verify: every job succeeds, as in that of 2026-12-28.
