# Release workflow

- A tag push publishes only if the tag is exactly vMAJOR.MINOR.PATCH and equals the checked-out Cargo package version; its peeled commit must be the checkout SHA.
- Manual dispatch is dry-run by default. Set publish explicitly to create a release; a missing version tag is created at the verified dispatch commit, never moved. Existing tags must resolve to that same commit. A competing tag creation is rejected.
- Existing releases (draft or published) are always rejected, even for identical retries. No asset replacement or automatic deletion is performed. An interrupted publication requires explicit operator inspection.
- PR verification is read-only, limited to same-repository PRs affecting release inputs; it builds, packages, extracts and smoke-tests four native CLI archives, validates both Wasm profiles, checks the exact six-file set, and generates/verifies SHA256SUMS.txt. It does not create tags or releases.
- The policy negative controls also run on the repository's existing self-hosted Parser tests job. Only the publication job has contents: write. All checkouts disable credential persistence and all builds use the verified SHA.
- The tag is checked immediately before publication; GitHub does not offer an atomic tag-SHA condition on release creation. Protect version tags against concurrent external mutation. Hosted-runner availability and cross-platform CI must be verified before enabling production publication.

## Runner contract

The existing dedicated Linux/WSL runner (`self-hosted, Linux, X64, lojban-peg-ci`) performs verification, the x86_64 Linux package, and final assembly. Python 3.11+ (including tomllib and tar extraction filters), Git, Node, Rust and the native Linux linker must be available; the GitHub CLI is required for tag verification on publishing events. Only trusted same-repository PRs and repository push/dispatch events may reach this runner. All other platform packages still run on native GitHub-hosted Windows, Apple Silicon macOS and Intel macOS runners; they remain mandatory, with no cross-compile or fixture substitution. Publication remains on a separate GitHub-hosted runner with the only write token. No failure is ignored or treated as a successful release. A runner allocation failure must be resolved in GitHub/runner settings; moving Linux work does not establish hosted availability.
