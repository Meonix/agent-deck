## Context

agent-deck-remote's `server/src/machine_metrics.rs` reads Linux `/proc/stat`, `/proc/meminfo`, `statvfs` and `/sys/class/hwmon` on each `GET /api/system`, and `web/src/pages/MachineCard.tsx` polls it every 15 seconds while the page is visible. agent-deck runs on Windows and macOS, where none of those files exist. The design is settled in `design/agent-deck/cr027/design.html` (bố cục A: Account Card → Máy này → Terminal · Cài đặt; whole row `--approval-bg` from the threshold; bars fill `--ring`). The Account Card (`AccountCard.tsx`) is passed to `WorkspaceSidebar` as the `accountCard` slot. GATE 1 chose the `sysinfo` crate (approach A).

## Goals / Non-Goals

Goals: SRS-FR-250, SRS-FR-251, SRS-FR-252 on Windows and macOS; nothing read while nobody looks. Non-goals: see proposal.

## Decisions

- **D1 sysinfo 0.40, default features off; `system`, `disk`, `component` on.** `MachineMetrics` holds one `sysinfo::System` behind a mutex so CPU load is the busy share between two reads; the first read gives no load. A read sooner than sysinfo's `MINIMUM_CPU_UPDATE_INTERVAL` (200 ms) after the last sample keeps the last load, so React's double effect in dev or a quick hide/show does not show noise.
- **D2 Pure mapping seam.** `read()` gathers a plain `Raw` (CPU usage or none, memory total and available, each disk's mount point, total and available, each component's label and °C, host name); `summarize(raw, system_drive)` turns it into the `Reading` the window gets. Tests drive `summarize` only; the sysinfo calls are a thin wrapper.
- **D3 System disk.** Windows: the disk whose mount point is `%SystemDrive%\\` (letter sent as `drive: "C"`); macOS: the disk mounted at `/` (`drive: null`). Used = total − available.
- **D4 Temperatures.** Windows: components are not refreshed at all (A-20; WMI wants administrator rights), so both temperatures are `null`. macOS: CPU = the hottest component whose label contains "CPU", "PMU tdie" or "Tdie"; SSD = one whose label contains "NAND" or "SSD"; none → `null`. Rounded to whole °C.
- **D5 Warnings in Rust**, as the usage `warn` of SRS-FR-244: `HOT_CPU_C = 85`, `FULL_PERCENT = 90`; the reading carries `cpu.hot`, `memory.warn`, `disk.warn`.
- **D6 Answer shape** (camelCase like `usage`): `{ host: string | null, drive: string | null, cpu: { percent: number | null, tempC: number | null, hot: boolean }, memory: Share | null, disk: Share | null, ssdTempC: number | null }`, `Share = { usedBytes, totalBytes, warn }`. `drive` sits outside `disk` so the row keeps its name ("Ổ C") when the disk cannot be read.
- **D7 Command `machine_reading`** runs `read()` in `spawn_blocking`; no thread or timer in Rust.
- **D8 Window.** `useMachine(client, active)` calls at once and then every 15 s while `active` = Sidebar shown and `document.visibilityState === "visible"`; a failed call keeps the last reading. `MachineCard` renders the design's rows: header "Máy này" · host; "CPU" temp · load ("—" before a load); "RAM" and the disk with "used / total GB" and a bar; "SSD" temp. Before the first reading the card shows the design's loading bars. Rows reuse `usage-bar` / `usage-warn` of the Account Card.
- **D9 Labels outside the SRS** (PO confirms at GATE 2): "CPU", "RAM", "SSD", "Ổ <letter>" on Windows, "Ổ đĩa" on macOS, "—" for no load yet, "<n> / <n> GB".

## Test seams

- Rust `summarize`: system drive picked by letter / `/`; memory and disk used = total − available; temperatures `null` on the Windows path and chosen by label on the macOS path; 85 °C hot, 84 not; 90% warn, 89% not; a missing disk → `null`; no CPU usage → `percent: null`.
  bắt: wrong disk, wrong formula, wrong threshold, a guessed temperature on Windows. sót: real sysinfo values → the real-app run.
- Rust JSON shape of `Reading`. bắt: a key the window does not read.
- Rust `MachineMetrics::read` twice on this machine: first `percent` is `null`, second is a number 0..=100, memory total > 0. bắt: the first-read rule. sót: macOS.
- Window `sessions.test.ts`: `machineReading` invokes `machine_reading`.
- Window `MachineCard` / `useMachine` (vitest, fake timers): the rows and texts of SC-1; "chưa có"; "—"; warning rows; a new reading after 15 s; no call while the Sidebar is hidden or the document hidden; the loading bars before the first answer.
- Real app on Windows: the card shows real numbers and "chưa có" temperatures.

## Risks / Trade-offs

- [macOS sensor labels differ by chip] → the label lists in D4 come from no Mac run; a missing match shows "chưa có", never a wrong number. Checked on the Mac run of BO-06.
- [sysinfo on Windows pulls the `windows` crate and adds build time] → accepted at GATE 1.
- [The disk on macOS] → `/` is the sealed system volume; its available space is the APFS container's, so used = total − available is the container's use.
