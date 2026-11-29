## 1. Upper limit 150% (text-zoom SRS-FR-068, SC-1, SC-2)

- [x] 1.1 Delete the 200% assertions in `src/components/textZoom.test.ts` ("stops at 200%", "lands exactly on 200% after ten steps", `storedTextSize("2")` kept) and the App test "stops at 200%"; test 150%: stops at 150%, five steps from 100% land exactly on 150%, `storedTextSize("1.5")` kept, `"1.6"` and `"2"` fall back to 100%, App stops at 150% and keeps the key from the pane — RED
- [x] 1.2 `src/components/textZoom.ts`: `MAX` 2 → 1.5 — GREEN
- [x] 1.3 Grep `src/` for any other 200% / `2` Text Size limit; run the full test suite and `tsc`
