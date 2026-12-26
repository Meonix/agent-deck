import type { ReactNode } from "react";
import type { MachineReading, MachineShare } from "../api/sessions";
import { labels } from "../labels";
import { CARD, CARD_BODY, CARD_NAME, CARD_ROW, UsageBar, warnRow } from "./cardParts";

/** GB as 2^30 bytes, one decimal. */
const BYTES_PER_GB = 2 ** 30;
const GB_DECIMALS = 1;
const FULL = 100;
const SKELETON = "h-2 rounded-full usage-bar";

const gb = (bytes: number) => (bytes / BYTES_PER_GB).toFixed(GB_DECIMALS);

function Temperature({ celsius }: { celsius: number | null }) {
  return celsius === null ? <span>{labels.machineUnknown}</span> : <span className="font-semibold">{labels.machineDegrees(celsius)}</span>;
}

function TextRow({ id, name, warn = false, muted = false, children }: { id: string; name: string; warn?: boolean; muted?: boolean; children: ReactNode }) {
  return (
    <div data-row={id} className={`${CARD_ROW} ${warnRow(warn)} ${muted && !warn ? "text-muted-foreground" : ""}`}>
      <span className={CARD_NAME}>{name}</span>
      {children}
    </div>
  );
}

function ShareRow({ id, name, share }: { id: string; name: string; share: MachineShare | null }) {
  if (share === null) {
    return (
      <TextRow id={id} name={name} muted>
        {labels.machineUnknown}
      </TextRow>
    );
  }
  const percent = share.totalBytes > 0 ? (share.usedBytes * FULL) / share.totalBytes : 0;
  return (
    <div data-row={id} className={`flex min-h-10 flex-col justify-center gap-1 rounded-tile ${warnRow(share.warn)}`}>
      <span className="flex">
        <span>{name}</span>
        <span className="ml-auto font-semibold">{labels.machineGb(gb(share.usedBytes), gb(share.totalBytes))}</span>
      </span>
      <UsageBar percent={percent} label={name} />
    </div>
  );
}

/** The "Máy này" card under the Account Card (SRS-FR-250 to SRS-FR-252); `reading` is null until the first answer. */
export function MachineCard({ reading }: { reading: MachineReading | null }) {
  return (
    <div
      role="group"
      aria-label={labels.machineTitle}
      aria-busy={reading === null}
      className={`${CARD} mt-2`}
    >
      <div className="flex min-h-10 items-center gap-2">
        <span className="font-semibold">{labels.machineTitle}</span>
        {reading?.host && <span className="ml-auto min-w-0 truncate text-muted-foreground">{reading.host}</span>}
      </div>
      <div className={CARD_BODY}>
        {reading === null ? (
          <div className="space-y-3 py-2">
            <div data-skeleton className={`${SKELETON} w-3/5`} />
            <div data-skeleton className={`${SKELETON} w-full`} />
            <div data-skeleton className={`${SKELETON} w-full`} />
          </div>
        ) : (
          <>
            <TextRow id="cpu" name={labels.machineCpu} warn={reading.cpu.hot}>
              <Temperature celsius={reading.cpu.tempC} />
              <span aria-hidden="true">·</span>
              <span>{reading.cpu.percent === null ? labels.machineNoLoad : `${reading.cpu.percent}%`}</span>
            </TextRow>
            <ShareRow id="memory" name={labels.machineMemory} share={reading.memory} />
            <ShareRow id="disk" name={labels.machineDisk(reading.drive)} share={reading.disk} />
            <TextRow id="ssd" name={labels.machineSsd} muted>
              <Temperature celsius={reading.ssdTempC} />
            </TextRow>
          </>
        )}
      </div>
    </div>
  );
}
