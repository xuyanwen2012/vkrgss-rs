# Tasks

## 1. Collector stress

- [ ] 1.1 Keep the sprites of `collection_on_a_script_thread_frees_bitmaps_and_elements` until they are counted. Verify: the test passes repeatedly with `VKRGSS_GC_STRESS=1` and without it.

## 2. Findings of the fuzz targets

- [ ] 2.1 Reproduce the report at `gc.c:858` of Ruby 1.8.7, fix it as a recorded patch, add the input. Verify: scenario "A constant whose name ends in an equals sign"; `cargo test -p vkrgss-ruby-sys --locked` passes.
- [ ] 2.2 Reproduce the report at `variable.c:256` of Ruby 1.9.2, fix it as a recorded patch, add the input. Verify: scenario "A symbol linked from its own encoding"; `cargo test -p vkrgss-ruby192-sys --locked` passes.

## 3. Workflow and documents

- [ ] 3.1 Remove the unused package source in the jobs of `nightly.yml`. Verify: the log of a run started by hand names no `packages.microsoft.com`.
- [ ] 3.2 `docs/vendored-security.md`, `CHANGELOG.md`. Verify: the tests of `xtask` that check the documents pass.

## 4. Integration check

- [ ] 4.1 Run the full gate. Verify: `VK_LOADER_DRIVERS_SELECT='*lvp*' cargo xtask gate` exits 0 and `openspec validate fix-the-nightly-stress-and-fuzz-findings --strict` passes.
- [ ] 4.2 Start `nightly.yml` by hand on the branch. Verify: every job succeeds.
