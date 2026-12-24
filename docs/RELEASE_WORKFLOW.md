# Release workflow

- A tag push publishes only if the tag is exactly vMAJOR.MINOR.PATCH and equals the checked-out Cargo package version; its peeled commit must be the checkout SHA.
- Manual dispatch is dry-run by default. Set publish explicitly to create a release; a missing version tag is created at the verified dispatch commit, never moved. Existing tags must resolve to that same commit. A competing tag creation is rejected.
- Existing releases (draft or published) are always rejected, even for identical retries. No asset replacement or automatic deletion is performed. An interrupted publication requires explicit operator inspection.
- PR verification is read-only, runs for PRs (including fork PRs, on isolated hosted runners) affecting release inputs; it builds, packages, extracts and smoke-tests four native CLI archives, validates both Wasm profiles, checks the exact nine-file set (four CLI archives, two Wasm files, `LICENSE`, `THIRD_PARTY_NOTICES.md` and `BUILD_INFO.json`; each CLI archive also contains the binary, `README.md`, `LICENSE` and `THIRD_PARTY_NOTICES.md`), and generates/verifies SHA256SUMS.txt over them. It does not create tags or releases.
- The policy negative controls also run in the repository's Parser tests job. Only the publication job has contents: write. All checkouts disable credential persistence and all builds use the verified SHA.
- The tag is checked immediately before publication; GitHub does not offer an atomic tag-SHA condition on release creation. Protect version tags against concurrent external mutation. Hosted-runner availability and cross-platform CI must be verified before enabling production publication.

## Runner contract

Verification, the x86_64 Linux package and final assembly run on the GitHub-hosted `ubuntu-24.04` runner (the repository is public, so hosted minutes are free), matching Parser tests. Fork PRs run the non-publishing verification on isolated hosted runners without secrets or write tokens. All other platform packages still run on native GitHub-hosted Windows, Apple Silicon macOS and Intel macOS runners; they remain mandatory, with no cross-compile or fixture substitution. Publication remains on a separate GitHub-hosted runner with the only write token. No failure is ignored or treated as a successful release. A runner allocation failure must be resolved in GitHub/runner settings.

## Pinned inputs and update policy (#47)

- Rust: release builds use the exact toolchain `RUST_TOOLCHAIN` (now `1.97.0`), set once in `release.yml` and equal to `RUST_TOOLCHAIN` in `scripts/release_policy.py` (`test_release_policy.py` checks both). Each build job records `rustc -vV` and fails if it is not that release. The Parser tests workflow keeps testing current `stable`, so a new compiler is noticed before a release uses it.
- GitHub Actions: every `uses:` of `release.yml` names a full commit SHA, with the tag it came from in a comment. A tag can be moved; a SHA cannot.
- Rust dependencies: none in production; `Cargo.lock` is used with `--locked` and its SHA-256 is recorded.
- Updates: change the pinned toolchain or an action SHA only in a pull request of its own. The PR run of this workflow builds, smoke-tests and records every artifact with the new pin; review compares its `BUILD_INFO.json` (artifact hashes, rebuild results) with the previous release.
- Not pinned, recorded: the hosted runner image (`ImageOS`, `ImageVersion`), Python and Node. Python and Node only package and test; the archive bytes still depend on Python's zlib.

## Build record and reproducibility

Each build job writes `buildinfo-<group>.json` with the checkout SHA, tag, runner, tool versions, the SHA-256 of each file of its artifact group, and a second build of the same artifact on the same runner in another target directory (`same_runner_rebuild`, with both hashes, `identical`, and `difference`: `null`, or the sizes and the byte ranges where the two builds differ, with a bounded listing). The rebuild record names the released file of each pair: each Wasm file, and for a CLI archive the binary inside it. The build job refuses a pair whose first build is not a released build, or whose second path is not the same file under `target-rebuild/` instead of `target/` (so one file cannot stand for both builds; `test_release_policy.py` applies the same check to the paths in `release.yml`), and requires exactly one pair per released build (two for Wasm, one for each CLI archive). Assembly checks every record against the files it received (group, tag, SHA, hashes), and checks the rebuild record: the expected set of released files with no gap or duplicate, the hash of each released Wasm file or extracted CLI binary, a well-formed rebuilt hash, `identical` equal to whether the two hashes match, a `difference` exactly when they do not, and rustc from the pinned toolchain. It also checks that the released `LICENSE` and `THIRD_PARTY_NOTICES.md` equal the checkout, then merges them into `BUILD_INFO.json` with the workflow run, `Cargo.lock` hash, Cargo profiles and build commands. `BUILD_INFO.json` is a release asset and is covered by `SHA256SUMS.txt`.

Archives are written with fixed metadata: member times are the commit time, owner 0 with no names, modes 0644 (0755 for the binary), and the gzip header time is 0. Repacking the same files gives the same bytes.

What has been verified, and what has not:
- A rebuild difference is recorded, not hidden, and does not fail the release; its cause must be investigated before claiming reproducibility for that artifact.
- Locally (Linux x86_64, toolchain 1.97.0, two checkouts in different directories), the CLI and both Wasm profiles were byte-identical, and repacking the Linux archive gave the same bytes.
- In the pull-request release run 51597715929, the rebuilds of the Linux CLI and both Wasm profiles were identical; those of the Windows and both macOS CLIs were not. The Windows binary carries its link time (PE header and debug directory). The macOS cause is not established.
- Builds on different machines or runner images, and the Windows and macOS rebuilds, are verified only as far as a release run records them. Reproducibility across machines is not claimed.

