# Changelog

## Unreleased

### Added

- real sigmaos_scheduler CLI — task lifecycle + actual command execution (2026-12-08, `927fb43`)
- Add CONTRIBUTING.md (2026-12-02, `03ad650`)
- Add SECURITY.md (2026-12-02, `ef117a3`)
- Add docs directory (2026-12-02, `2ea81ce`)
- Add CHANGELOG.md (2026-12-02, `16adae7`)
- Add AGENTS.md and tools-sigmaos.sh per component standards (2026-12-01, `df800d5`)
- Add module(s) extracted from SigmaOS-system monolith (2026-11-21, `08d42a2`)
- Add module(s) extracted from SigmaOS-system monolith (2026-11-21, `50ae3e1`)
- Add .gitignore policy: *.md files moved to Wikis (2026-11-20, `535ad0b`)
- Add standard cargo test CI workflow (2026-11-16, `40fb318`)
- Add README and LICENSE (2026-11-16, `ebf590c`)
- create SigmaOS-scheduler - CPU scheduling implementation (2026-11-16, `0a5b854`)
- Implement CFS scheduler: task_struct states, vruntime runqueue, nice weights, block/wake/exit/reap (2026-11-06, `b4e8fda`)
- implement SigmaOS-scheduler (2026-11-03, `838ae43`)
- Extract scheduler (2026-10-26, `66d3823`)

### Fixed

- satisfy clippy needless_bool in check_preempt_curr (2026-12-15, `08ccafc`)
- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `6387c45`)
- Fix remaining clippy lints after removing warning suppression (2026-12-02, `a660c08`)
- resolve scheduler module conflict + compile errors; enable 8k-line scheduler (2026-11-17, `f49b002`)
- declare thiserror dep + minimal main entry for scaffold build (2026-11-17, `e0353d4`)

### Changed

- wire bore/bore_engine modules; fix unsafe lint so lib compiles (2026-12-09, `e43dd70`)
- remove simulated ebpf_scheduler module (2026-12-08, `747fadf`)
- energy_aware: real sysfs thermal reading via refresh_temperature() (2026-12-08, `7b6a50c`)
- report only implemented policies, validate set_policy (2026-12-08, `ce34ae4`)
- Normalize license to GPL-3.0-or-later (2026-12-02, `0d12f2f`)
- Remove blanket warning suppression, fix 13 warnings (2026-12-02, `3c8d57a`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `4a9f716`)
- Initial wiki content for SigmaOS-SigmaOS-scheduler component (2026-11-20, `4b2029e`)
- Initial wiki content for SigmaOS-SigmaOS-scheduler component (2026-11-20, `a97ee8c`)
