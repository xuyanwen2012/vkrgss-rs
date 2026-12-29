## ADDED Requirements

### Requirement: Licence texts in the APK
An APK built by `cargo xtask apk` SHALL carry, below `assets/`, the documents and licence texts
that the Linux package carries, under the same names.

#### Scenario: Licence texts in the APK
- **WHEN** `unzip -l` lists an APK that `cargo xtask apk` built
- **THEN** it names `assets/LICENSE`, `assets/THIRD-PARTY.md`, and below `assets/licenses/` the texts of Ruby 1.8.7, Ruby 1.9.2, Oniguruma and CORE-MATH
