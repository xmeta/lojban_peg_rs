# Release workflow

- A tag push publishes only if the tag is exactly vMAJOR.MINOR.PATCH and equals the checked-out Cargo package version; its peeled commit must be the checkout SHA.
- Manual dispatch is dry-run by default. Set publish explicitly to create a release; a missing version tag is created at the verified dispatch commit, never moved. Existing tags must resolve to that same commit. A competing tag creation is rejected.
- Existing releases (draft or published) are always rejected, even for identical retries. No asset replacement or automatic deletion is performed. An interrupted publication requires explicit operator inspection.
- PR verification is read-only, limited to same-repository PRs affecting release inputs; it builds, packages, extracts and smoke-tests four native CLI archives, validates both Wasm profiles, checks the exact six-file set, and generates/verifies SHA256SUMS.txt. It does not create tags or releases.
- The policy negative controls also run on the repository's existing self-hosted Parser tests job. Only the publication job has contents: write. All checkouts disable credential persistence and all builds use the verified SHA.
- The tag is checked immediately before publication; GitHub does not offer an atomic tag-SHA condition on release creation. Protect version tags against concurrent external mutation. Hosted-runner availability and cross-platform CI must be verified before enabling production publication.
