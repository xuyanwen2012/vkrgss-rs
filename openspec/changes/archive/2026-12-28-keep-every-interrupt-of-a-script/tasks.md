# Tasks

## 1. Interpreter

- [x] 1.1 Take and set the interrupt flags and count the signals atomically, as recorded patches. Verify: scenario "Read interrupted again and again"; the test fails without the patches.
- [x] 1.2 Run the tests of the interpreter and of the program. Verify: `cargo test -p vkrgss-ruby192-sys --locked` and `cargo test -p vkrgss --test script --locked` pass.

## 2. Integration check

- [x] 2.1 Run the full gate. Verify: the CI of the pull request passes on x86-64 and aarch64, and `openspec validate keep-every-interrupt-of-a-script --strict` passes.
