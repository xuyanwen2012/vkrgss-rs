# Fix the nightly stress and fuzz findings

## Why

Every nightly run since 2026-10-29 failed, 58 in a row until 2026-12-26, for four reasons:

- `stress` failed in all of them at one test of the step `binding-1.9.2`,
  `collection_on_a_script_thread_frees_bitmaps_and_elements`. The test drops a hundred
  sprites and bitmaps and expects them alive until it collects, but the step collects at
  every allocation. The test came with `call-rgss-from-script-threads`, whose checks do not
  include the stress run. No value is lost.
- `audit` failed since 2026-10-30 on advisories against locked crates. #3 updated them.
- `fuzz (parse)` failed in four runs (2026-11-17, 2026-11-29, 2026-12-17, 2026-12-19) at
  `gc.c:858` of Ruby 1.8.7, and `fuzz (marshal192)` in one (2026-12-10) at `variable.c:256` of
  Ruby 1.9.2. Both are defects that end the process in any build.
- `fuzz (marshal192)` on 2026-12-13 and `fuzz (parse192)` on 2026-12-15 failed before they
  built anything: `packages.microsoft.com`, a package source of the runner image that no job
  uses, answered 403 to `apt-get update`.

## What Changes

- The test keeps the sprites until it has counted them, so it asks the same with and without
  stress.
- The collector of Ruby 1.8.7 marks `NODE_COLON3` without its name, as that of Ruby 1.9.2
  does since patch 28 of its tree.
- `Marshal.load` of Ruby 1.9.2 refuses a link to a symbol that is not read yet.
- The jobs of `nightly.yml` remove the package source they do not use.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `embedded-ruby`: the collector follows no name as a node.
- `embedded-ruby-1-9-2`: `Marshal.load` refuses a link to an unread symbol.

## Impact

`crates/vkrgss-binding-rgss3/tests/script_threads.rs`, the fuzz tests and `fuzz/fixed/` of both
interpreter crates, `gc.c` of `third_party/ruby-1.8.7` and `marshal.c` of
`third_party/ruby-1.9.2` through recorded patches, `.github/workflows/nightly.yml`,
`docs/vendored-security.md`, `CHANGELOG.md`.
