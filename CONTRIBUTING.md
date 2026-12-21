# Contributing to Net-Latch

Thank you for your interest in contributing to **Net-Latch**! Because `main` is branch-protected and contributions pass through `development` before production releases (with merged Pull Requests automatically generating entries in `CHANGELOG.md`), please follow this guide when preparing and submitting a contribution.

---

## 1. Prerequisites & Local Setup

* **OS:** Windows 10 or Windows 11 (required for native Win32 `wlanapi.dll` bindings)
* **Rust Toolchain:** Rust `1.85+` (`edition = "2024"`, `x86_64-pc-windows-msvc`)
* **Windows Location Permission:** Enable **Settings → Privacy & security → Location → Let desktop apps access your location** so Windows permits `wlanapi.dll` to list nearby Wi-Fi SSIDs during testing.

Clone the organization repository (or your fork) and verify it builds cleanly:

```powershell
git clone https://github.com/KikoPR-Open-Foundation/net-latch.git
cd net-latch
cargo check
cargo run
```

---

## 2. Project Structure & Guardrails

Keep changes scoped to the appropriate module:

| Path | Responsibility |
| :--- | :--- |
| `src/main.rs` | Application entry point, `wgpu` backend setup, and background worker startup |
| `src/client/` | `egui` / `eframe` UI views (`route.rs`, `homepage.rs`, `wifipage.rs`) |
| `src/server/` | Win32 WLAN FFI calls, background `WlanScan` cache warmer (`home.rs`), TCP heartbeat & auto-failover watchdog (`wifi.rs`) |
| `src/config/` | TOML whitelist persistence (`whitelist.rs`), font registration (`font.rs`), and popup menus (`options.rs`) |

**Key Engineering Rules:**
1. **Never store Wi-Fi passwords:** Always connect via existing encrypted Windows WLAN profiles (`WlanConnect` with `wlan_connection_mode_profile` and `dot11_BSS_type_infrastructure`).
2. **Keep the UI thread non-blocking:** Run network probes, sleeps, and `WlanScan` calls on background threads and synchronize state safely (`Arc<Mutex<...>>` / `Arc<AtomicBool>`).
3. **Preserve `Backends::PRIMARY` in `wgpu`:** Do not re-enable the legacy OpenGL (`Backends::GL`) backend, as probing WGL crashes certain Windows AMD display drivers.

---

## 3. Branching Workflow (`feature/*` → `development` → `main`)

Direct pushes to `main` are blocked by repository rules. We use a two-stage branch pipeline:
* **`development`** — Integration & testing branch. **All contributor Pull Requests must target `development`** so changes can be merged and tested together in dev mode first.
* **`main`** — Stable production branch. Maintainers periodically promote tested batches from `development` into `main` for tagged binary releases.

Always create your topic branch from the latest `development` branch:

```powershell
git checkout development
git pull origin development
git checkout -b <type>/<short-description>
```

**Recommended branch prefixes:**
* `feat/...` — New user-facing or system feature (e.g., `feat/global-hotkey-toggle`)
* `fix/...` — Bug fix (e.g., `fix/dead-wifi-detection`)
* `refactor/...` — Internal code restructuring without behavior changes
* `perf/...` — Performance or memory optimization
* `docs/...` — Documentation updates
* `chore/...` — Tooling, dependencies, or CI configuration

Before pushing, verify there are no compiler errors or broken builds:

```powershell
cargo check
cargo test
cargo build --release
```

Push your branch and open a Pull Request targeting **`development`**:

```powershell
git push -u origin <type>/<short-description>
```

---

## 4. Pull Request Title Format (Required)

When a PR is merged into `main`, our automated workflow writes your **PR Title** and **PR Description** directly into `CHANGELOG.md`.

Format your PR title using Conventional Commits style (no trailing period):

```text
<type>(<scope>): <concise imperative summary>
```

* **Allowed `<type>`:** `feat`, `fix`, `refactor`, `perf`, `docs`, `chore`, `test`
* **Common `<scope>`:** `wifi`, `client`, `server`, `config`, `ui`, `ci`, `docs`

**Good Examples:**
* `feat(wifi): add Alt+W global shortcut to toggle resident window`
* `fix(server): preserve last attempted SSID during failover cooldown check`
* `refactor(client): extract Wi-Fi signal bar painter into reusable helper`

---

## 5. Pull Request Description Template

GitHub will automatically pre-fill this template from `.github/pull_request_template.md` when you open a PR, or you can copy and paste it manually below:

```markdown
<!--
PR Title Convention (used as the heading in CHANGELOG.md):
  <type>(<scope>): <concise imperative summary>
  Examples:
    feat(wifi): add global hotkey listener for instant window toggle
    fix(server): handle missing WLAN profile error 1168 gracefully
    refactor(client): simplify whitelist card layout spacing
-->

**Summary**
<!-- 1-3 sentences explaining what feature/fix this PR introduces and why. -->

**Changes Made**
<!-- Bullet list of concrete developer-facing changes across modules (e.g., client, server, config). -->
- 

**Verification**
<!-- Briefly describe how you tested this change on Windows (e.g., manual failover test, cargo build --release). -->
- 

**Screenshots / UI Preview** _(required for UI / frontend changes)_
<!-- Attach screenshot(s) (before & after when applicable) if this PR modifies UI layout, styling, or anything in `src/client/`. Remove or write "N/A" for backend-only changes. -->
- N/A

**Technical / Breaking Notes** _(optional)_
<!-- Mention Win32 API caveats, TOML config schema changes, or new Cargo crates added. Write "None" or remove if not applicable. -->
- None
```

### Example Filled-In PR Description

```markdown
**Summary**
Fixes inaccurate SSID reporting in the dead-link warning banner when an active Wi-Fi connection drops packets before cascading to the next whitelisted network.

**Changes Made**
- Updated `src/server/wifi.rs` to inspect the currently connected SSID first (falling back to `last_attempted.clone()` instead of `.take()`) so cooldown tracking remains intact for `#2 -> #3` failover cascades.
- Updated version badge in `src/client/route.rs` and `Cargo.toml`.

**Verification**
- Simulated upstream packet loss on `#1 Primary` and verified `#2` cooldown handoff to `#3` in the Failover Activity Logs modal.
- Verified clean build with `cargo build --release`.

**Screenshots / UI Preview** _(required for UI / frontend changes)_
- N/A (backend failover logic + version bump only)

**Technical / Breaking Notes** _(optional)_
- None
```

---

## 6. Pre-Submission Checklist

Before requesting a review from maintainers, double-check that:
- [ ] PR targets **`development`** (not `main` directly) from a topic branch (`feat/...`, `fix/...`, etc.).
- [ ] PR title follows `<type>(<scope>): <summary>` without a trailing period.
- [ ] PR description follows the template sections cleanly (remember: everything outside `<!-- ... -->` comments is published into `CHANGELOG.md` upon merge).
- [ ] **UI / Frontend changes (`src/client/`):** Attached clear screenshot(s) (or before/after comparison) showing the visual changes.
- [ ] `cargo check` and `cargo build --release` succeed on Windows without new warnings.
- [ ] No personal data, hardcoded tokens, or untracked scratch files are included in the diff.
