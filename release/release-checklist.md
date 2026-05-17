# Release Checklist

Please perform these checks before publishing a new release:

---

## 1. Code Quality & Integration Gates
* [ ] Verify that all Rust unit and integration tests pass successfully (`cargo test`).
* [ ] Verify that the repository integrity scan passes (`./validate.ps1`).
* [ ] Confirm that no temporary binary files are tracked in the repository.

---

## 2. Release Configuration & Packaging
* [ ] Increment the compiler version in `compiler/Cargo.toml`.
* [ ] Update the version and capabilities matrix in `spec/14_tooling.md`.
* [ ] Document all updates, fixes, and changes in `CHANGELOG.md` using the release template.
* [ ] Create a git release tag (`vX.Y.Z`) on the production branch.
