import { useEffect, useId, useRef, useState } from "react";
import type { CacheCleared, CacheGroup, CacheTotal, SessionsClient } from "../api/sessions";
import { labels } from "../labels";
import { formatSize } from "./attachments";
import { useModalFocus } from "./useModalFocus";

type Props = { client: SessionsClient; onCancel(): void; onCleared(done: CacheCleared[]): void };

/** Dọn bộ nhớ: each offered group with what it would free, every one checked; deletes only on Xoá vĩnh viễn (SRS-FR-179, SRS-FR-180). */
export function CacheDialog({ client, onCancel, onCleared }: Props) {
  const dialog = useRef<HTMLDivElement>(null);
  const cancel = useRef<HTMLButtonElement>(null);
  const [clearing, setClearing] = useState(false);
  // A clear already sent goes on; closing now would hide its result.
  useModalFocus(dialog, cancel, () => !clearing && onCancel());
  const titleId = useId();
  const [groups, setGroups] = useState<CacheTotal[] | null>(null);
  const [unchecked, setUnchecked] = useState<Set<CacheGroup>>(new Set());
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let alive = true;
    client.cacheScan().then(
      (found) => alive && setGroups(found),
      () => alive && setError(labels.cacheFailed),
    );
    return () => void (alive = false);
  }, [client]);

  const checked = (groups ?? []).filter((g) => !unchecked.has(g.group));
  const items = checked.reduce((n, g) => n + g.items, 0);
  const bytes = checked.reduce((n, g) => n + g.bytes, 0);

  const toggle = (group: CacheGroup) =>
    setUnchecked((was) => {
      const next = new Set(was);
      if (!next.delete(group)) next.add(group);
      return next;
    });

  const clear = async () => {
    setClearing(true);
    setError(null);
    try {
      onCleared(await client.cacheClear(checked.map((g) => g.group)));
    } catch (e) {
      setError(e === "clearing" ? labels.cacheBusy : labels.cacheFailed);
      setClearing(false);
    }
  };

  return (
    <div className="scrim absolute inset-0 z-20 flex items-center justify-center">
      <div
        ref={dialog}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        className="dlg flex w-[420px] max-w-[calc(100%-2rem)] flex-col gap-3"
      >
        <div id={titleId} className="text-[14px] font-semibold text-foreground">
          {labels.cacheHeading}
        </div>
        <div className="text-[12px] text-muted-foreground">{labels.cacheWarning}</div>
        {!groups && !error && <div className="text-[13px] text-muted-foreground">{labels.scanning}</div>}
        {groups && (
          <div className="flex flex-col">
            {groups.map((g) => (
              <label key={g.group} className="flex items-center gap-3 py-1.5 text-[13px] text-foreground">
                <input type="checkbox" checked={!unchecked.has(g.group)} onChange={() => toggle(g.group)} disabled={clearing} />
                <span className="flex-1">{labels.cacheGroups[g.group]}</span>
                <span className="text-muted-foreground">{labels.cacheItems(g.items, formatSize(g.bytes))}</span>
              </label>
            ))}
            <div className="flex items-center gap-3 border-t border-border pt-1.5 text-[13px] font-medium text-foreground">
              <span className="flex-1">{labels.cacheTotal}</span>
              <span>{formatSize(bytes)}</span>
            </div>
          </div>
        )}
        {error && (
          <div role="alert" className="text-[12px] text-error-foreground">
            {error}
          </div>
        )}
        <div className="dlg-actions">
          <button
            ref={cancel}
            onClick={onCancel}
            disabled={clearing}
            className="outline-btn hover:opacity-80 transition-opacity disabled:opacity-50"
          >
            {labels.cancel}
          </button>
          <button
            onClick={() => void clear()}
            disabled={items === 0 || clearing}
            className="btn-danger hover:opacity-80 transition-opacity disabled:opacity-50"
          >
            {labels.deleteForever}
          </button>
        </div>
      </div>
    </div>
  );
}
