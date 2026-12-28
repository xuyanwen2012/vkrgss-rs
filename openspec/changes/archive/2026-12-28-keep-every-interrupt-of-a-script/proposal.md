# Keep every interrupt of a script

## Why

The test `a_script_rescues_the_interrupt_of_sigint` failed once on aarch64 (CI of #8): a script
over Ruby 1.9.2 that waited in `STDIN.gets` did not end within 60 seconds after SIGINT. The same
happened on x86-64 in 11 of 2,109 runs. It is a defect of the interpreter and not of the test:
the timer thread hands the signal over while the main thread clears its interrupt flags, and the
flag that the signal just set is cleared with them. The script then waits on as if no Ctrl-C had
come.

## What Changes

- The main thread takes its interrupt flags atomically and before it reads the signal, and the
  flags are set atomically.
- The counts of pending signals change atomically.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `embedded-ruby-1-9-2`: no signal that the interpreter took is lost.

## Impact

`thread.c`, `vm_core.h` and `signal.c` of `third_party/ruby-1.9.2` through recorded patches, a test
of `vkrgss-ruby192-sys`, `CHANGELOG.md`. A game keeps its own handling of SIGINT; its script
threads use the same flags.
