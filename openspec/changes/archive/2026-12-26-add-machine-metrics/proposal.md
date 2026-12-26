## Why

BR-20 (BO-06): the user sees the CPU load, memory, disk and temperatures of the machine running the app, as agent-deck-remote's "Máy chủ" card shows them for its server (CR-027). SRS-FR-250 to SRS-FR-252 ask for a "Máy này" card in the Sidebar, refreshed every 15 seconds, with "chưa có" for a value that needs administrator rights (A-20) and the warning colour from a threshold. Remote reads Linux `/proc` and `hwmon`; agent-deck runs on Windows and macOS, so the readings are new code.

## What Changes

- New Rust module `machine_metrics.rs` on the `sysinfo` crate (default features off; `system`, `disk`, `component` on): CPU load since the previous read, memory used and total, the system disk used and total, CPU and SSD temperatures, the host name.
- Windows reads no temperature (A-20): both show "chưa có"; macOS reads the temperature sensors `sysinfo` finds without administrator rights.
- New command `machine_reading`, run off the main thread; nothing reads the machine between two calls.
- The warning flags are decided in Rust: CPU temperature from 85 °C, memory or disk from 90% (SRS-FR-252).
- New `MachineCard` under the Account Card in the Sidebar foot (design `design/agent-deck/cr027`, bố cục A): host name, CPU temperature · load, RAM and disk bars with GB, SSD temperature; polled every 15 seconds while the Sidebar is shown and the window is visible.

## Non-Goals

- Running the app with administrator rights, or any helper that does, to read Windows temperatures.
- History, charts, per-core load, GPU, network, battery.
- Other disks than the system disk.
- A Linux build.

## Success Criteria

- SC-1: on Windows the card shows "CPU chưa có · 23%", "RAM 11.0 / 16.0 GB", "Ổ C 330.0 / 476.0 GB" and "SSD chưa có" for those readings.
- SC-2: a reading taken 15 seconds later replaces the numbers without any action; nothing is read while the Sidebar is hidden or the window is not visible.
- SC-3: memory at 90% of the total, or CPU at 85 °C, shows that row in the warning colour; memory at 89% does not.
- SC-4: the first reading after launch shows the CPU load as "—" and every other value it has.

## Capabilities

### New Capabilities

- `machine-card`: the "Máy này" card: what it reads, how often, and when a row warns (SRS-FR-250, SRS-FR-251, SRS-FR-252).

### Modified Capabilities

None.

## Impact

- `src-tauri/Cargo.toml`: adds `sysinfo` 0.40 (needs Rust 1.95; this machine has 1.100). On Windows it brings the `windows` crate features it lists; component reading (WMI) is not called on Windows.
- Rust: new `machine_metrics.rs`, command `machine_reading` registered in `lib.rs`.
- Window: `api/sessions.ts` and `test/fakes.ts` (`machineReading`), new `MachineCard.tsx` and `useMachine.ts`, `App.tsx` and `WorkspaceSidebar.tsx` (a `machineCard` slot after `accountCard`), `labels.ts`.
