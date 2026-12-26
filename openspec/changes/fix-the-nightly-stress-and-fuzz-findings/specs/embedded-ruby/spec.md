## ADDED Requirements

### Requirement: The collector follows no name of a node
Marking the nodes of any script, valid or not, SHALL NOT follow the name that a node holds as
a reference to an object.

#### Scenario: A constant whose name ends in an equals sign
- **WHEN** the input `constant-name-ends-in-equals.rb` of `fuzz/fixed/parse/` is replayed through the fuzz harness of `parse` under the sanitizers
- **THEN** no report is made
