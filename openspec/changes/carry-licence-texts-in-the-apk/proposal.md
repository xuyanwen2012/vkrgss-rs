# Carry the licence texts in the APK

## Why

The native library and the guest executables of the Android APK hold the vendored Ruby 1.8.7,
Ruby 1.9.2, Oniguruma and CORE-MATH, whose licences ask that their notices accompany a binary.
The Linux package and the macOS app carry the texts; the APK, up to 0.5.0, carries none.

## What Changes

- `cargo xtask apk` puts the documents and licence texts of the Linux package below `assets/`
  of the APK, from the one list that the Linux package and the macOS app use.
- `docs/building.md`, `docs/releasing.md`, `THIRD-PARTY.md`, `CHANGELOG.md`.

The app does not show the texts, and the APK of 0.5.0 is not replaced.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `supported-platforms`: the APK carries the licence texts of the bundled source.

## Impact

`xtask` (`apk`, `dist`, `app`), the documents above.
