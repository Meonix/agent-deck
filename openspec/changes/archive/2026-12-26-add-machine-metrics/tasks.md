## 1. Backend

- [x] 1.1 Add `sysinfo` 0.40 with `system`, `disk`, `component` only
- [x] 1.2 `machine_metrics.rs`: `Raw`, `summarize` with the system disk, temperatures per platform and warning flags; `MachineMetrics::read` (SRS-FR-250, SRS-FR-251, SRS-FR-252)
- [x] 1.3 Command `machine_reading` off the main thread, registered in `lib.rs` (SRS-FR-250)

## 2. Window

- [x] 2.1 `machineReading` on `SessionsClient` and fakes
- [x] 2.2 `useMachine`: read at once and every 15 s while the Sidebar is shown and the window visible (SRS-FR-250)
- [x] 2.3 `MachineCard` under the Account Card: rows, "chưa có", "—", warning rows, loading bars (SRS-FR-250, SRS-FR-251, SRS-FR-252)

## 3. Verify

- [x] 3.1 Real app on Windows: the card shows this machine's numbers and "chưa có" temperatures
