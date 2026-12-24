import { File as FileIcon, Image, Alert, Close, Spinner } from "./icons";
import { labels } from "../labels";
import { MAX_ATTACH_MB, formatSize } from "./attachments";
import { ICON_SM } from "./icon";

export type Chip =
  | { kind: "ok"; name: string; size: number; path: string }
  | { kind: "error"; name: string }
  /** Still being stored; `percent` of it is done (SRS-FR-214). */
  | { kind: "busy"; name: string; percent: number };

const IMAGE_NAME = /\.(png|jpe?g|gif|webp|heic)$/i;

type Props = {
  chips: Chip[];
  onRemove(index: number): void;
};

/** The files attached to the draft, above the Composer's field row (SRS-FR-161, SRS-FR-162, SRS-FR-214). */
export function AttachmentChips({ chips, onRemove }: Props) {
  if (chips.length === 0) return null;
  return (
    <div role="list" aria-label={labels.attachments} className="mb-2 flex flex-wrap gap-2">
      {chips.map((chip, i) => {
        const Icon = chip.kind === "error" ? Alert : chip.kind === "busy" ? Spinner : IMAGE_NAME.test(chip.name) ? Image : FileIcon;
        const text =
          chip.kind === "error"
            ? `${chip.name} · ${labels.attachTooLarge(MAX_ATTACH_MB)}`
            : chip.kind === "busy"
              ? `${chip.name} · ${chip.percent}%`
              : `${chip.name} · ${formatSize(chip.size)}`;
        return (
          <div
            key={chip.kind === "ok" ? chip.path : `${chip.kind}-${i}`}
            role="listitem"
            // .chip is an unlayered inline block, so it outranks Tailwind's flex utilities.
            className={`chip ${chip.kind === "error" ? "chip-err" : "chip-idle chip-file"} whitespace-nowrap`}
            style={{ display: "flex", alignItems: "center", gap: 4 }}
          >
            <Icon {...ICON_SM} />
            {text}
            {chip.kind === "busy" ? (
              <button type="button" aria-label={labels.cancelAttachOf(chip.name)} title={labels.cancelAttachOf(chip.name)} onClick={() => onRemove(i)} className="ml-1 underline">
                {labels.cancelAttach}
              </button>
            ) : (
              <button type="button" aria-label={labels.removeAttachment(chip.name)} title={labels.removeAttachment(chip.name)} onClick={() => onRemove(i)} className="flex items-center">
                <Close {...ICON_SM} />
              </button>
            )}
          </div>
        );
      })}
    </div>
  );
}
