## ADDED Requirements

### Requirement: A dump cannot link to a symbol that is not read yet
`Marshal.load` SHALL raise `ArgumentError` for a link to a symbol whose encoding is still being
read, as for a link to no symbol.

#### Scenario: A symbol linked from its own encoding
- **WHEN** the input `symbol-link-to-itself.bin` of `fuzz/fixed/marshal/` is loaded
- **THEN** an `ArgumentError` with the message "bad symbol" is raised and the interpreter goes on
