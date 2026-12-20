<!--
PR Title Convention (used directly as the heading in CHANGELOG.md):
  <type>(<scope>): <concise imperative summary>
  Examples:
    feat(wifi): add global hotkey listener for instant window toggle
    fix(server): handle missing WLAN profile error 1168 gracefully
    refactor(client): simplify whitelist card layout spacing

NOTE: Everything outside HTML comments (<!-- ... -->) is automatically published
into CHANGELOG.md when this PR is merged into `main`. Keep descriptions concise
and developer-focused!
-->

**Summary**
<!-- 1-3 sentences explaining what feature or fix this PR introduces and why. -->


**Changes Made**
<!-- Bullet list of concrete developer-facing changes across modules (src/client, src/server, src/config). -->
- 

**Verification**
<!-- Briefly state how you tested this on Windows (e.g., cargo build --release, manual Wi-Fi switch / failover test). -->
- 

**Screenshots / UI Preview** _(required for UI / frontend changes)_
<!-- Attach screenshot(s) (before & after when applicable) if this PR touches UI enhancements, styling, or anything in `src/client/`. Write "N/A" or remove this section for backend-only changes. -->
- N/A

**Technical / Breaking Notes** _(optional)_
<!-- Mention Win32 API caveats, whitelist.toml schema changes, or new Cargo dependencies. Keep "- None" or remove section if not applicable. -->
- None

<!--
Pre-Submit Checklist (stripped automatically from CHANGELOG.md):
- [ ] Base branch is set to `development` (do not target `main` directly unless promoting a release)
- [ ] PR title follows `<type>(<scope>): <summary>` (no trailing period)
- [ ] Attached screenshot(s) if the PR involves UI enhancements or frontend (`src/client/`) changes
- [ ] `cargo check` and `cargo build --release` pass cleanly on Windows
- [ ] No Wi-Fi credentials, secrets, or scratch files committed
-->
