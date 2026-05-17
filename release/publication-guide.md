# Publication Guide

This guide walks you through the step-by-step process of publishing a new release of the OriginPM compiler.

---

## 1. Prepare Release Branch
Create a dedicated release branch and run final verification checks:

```bash
git checkout -b release/v0.1.0
./run.ps1
./validate.ps1
```

Confirm that the compliance scan returns a success status.

---

## 2. Commit Version Updates
Update compiler package manifests, commit changes, and merge into `main`:

```bash
git add compiler/Cargo.toml CHANGELOG.md
git commit -m "release: v0.1.0"
git checkout main
git merge release/v0.1.0
```

---

## 3. Create Tag and Publish
Tag the release and push it to the remote repository to trigger the automated CI release pipelines:

```bash
git tag -a v0.1.0 -m "Release v0.1.0"
git push origin main --tags
```
