# Security Policy

## Reporting a Vulnerability

If you discover a security or privacy issue — especially anything that could allow PII, account numbers, SSNs, EINs, or raw statement data to leave a user's machine — please report it privately via GitHub Security Advisories rather than opening a public issue.

## Core Security Principles

- **Zero secrets in source control:** Bring your own API keys via OS Keychain, environment variables, or local gitignored config files.
- **Zero telemetry:** Levi sends no usage analytics, tracking beacons, or crash dumps.
- **Exact arithmetic:** All monetary calculations use `rust_decimal::Decimal` in `core/` — never binary `f32`/`f64`.
- **Fail-closed privacy gate:** Outbound AI adapters accept only scrubbed, allowlisted payloads produced by `levi_core::privacy` (`core/src/privacy.rs`) and reject non-loopback or redirect-spoofed local AI endpoints.
- **Zero-`unsafe` Rust core:** Both `core/` and `src-tauri/` enforce `unsafe_code = "forbid"`, and unlocked vault keys/plaintexts are wiped from RAM via `zeroize` on lock or application exit.

## Cross-OS Local Process Isolation

Levi never opens a public or LAN network listener. Local boundaries use the strictest OS-native primitive available on each platform:

1. **Desktop GUI ↔ Rust Core (macOS, Linux, Windows):** In-process Tauri v2 `invoke()` bridge — zero listening TCP ports and zero socket files on disk.
2. **Standalone Local MCP (`levi_mcp`, default):** Anonymous parent-child `stdin`/`stdout` pipes — unreachable by any other process on the machine.
3. **Opt-in Shared Local Session & Local LLM Sockets (`core/src/local_ipc/`):**
   - **Linux & macOS (Unix):** `AF_UNIX` Unix Domain Sockets inside an owner-only `0700` directory with `0600` socket permissions, symlink rejection, `< 96`-byte hashed socket paths (macOS `sun_path` safe), and kernel peer-UID verification (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` / `xucred` on macOS and BSD).
   - **Windows:** Hardened Named Pipes (`\\.\pipe\levi-...`) created with `FILE_FLAG_FIRST_PIPE_INSTANCE` (blocks pipe squatting), `PIPE_REJECT_REMOTE_CLIENTS` (blocks SMB/network connections at the kernel layer), and a protected owner-only SDDL DACL (`D:P(A;;GA;;;OW)(A;;GA;;;SY)`).
