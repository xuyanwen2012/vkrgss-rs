## ADDED Requirements

### Requirement: No signal to a script is lost
With `Options::interrupt`, every SIGINT that the interpreter takes while the main Ruby thread waits
in a blocking call SHALL raise `Interrupt` in that thread.

#### Scenario: Read interrupted again and again
- **WHEN** a script waits in a read, rescues `Interrupt` and reads again, and gets SIGINT in each of 800 reads
- **THEN** it rescues 800 interrupts
