import { useId, useRef, useState, type FormEvent } from "react";
import type { CreateFolderResult, Workspace } from "../api/workspaces";
import { labels } from "../labels";
import { useModalFocus } from "./useModalFocus";

const REASON = {
  empty_name: labels.folderNameEmpty,
  name_taken: labels.folderNameTaken,
  bad_char: labels.folderNameBadChar,
  bad_end: labels.folderNameBadEnd,
  reserved_name: labels.folderNameReserved,
} as const;

function reasonText(result: Extract<CreateFolderResult, { ok: false }>): string {
  if (result.reason !== "failed") return REASON[result.reason];
  return result.message ? `${labels.createFolderFailed}: ${result.message}` : labels.createFolderFailed;
}

type Props = {
  parent: Workspace;
  onCreate(parent: Workspace, name: string): Promise<CreateFolderResult>;
  onCreated(): void;
  onCancel(): void;
};

/** Tạo folder con: asks for a name and shows why one is refused (SRS-FR-228, SRS-FR-229). */
export function CreateFolderDialog({ parent, onCreate, onCreated, onCancel }: Props) {
  const dialog = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const [name, setName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const busy = useRef(false);
  const ids = { title: useId(), field: useId(), error: useId() };
  // Focus returns to what held it on open: ⋯ of the parent, where the Folder Menu put it.
  useModalFocus(dialog, field, onCancel);

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (busy.current) return;
    busy.current = true;
    try {
      const result = await onCreate(parent, name);
      if (result.ok) onCreated();
      else setError(reasonText(result));
    } catch (err) {
      setError(`${labels.createFolderFailed}: ${String(err)}`);
    } finally {
      busy.current = false;
    }
  };

  return (
    <div className="scrim fixed inset-0 z-30 flex items-center justify-center" onMouseDown={(e) => e.target === e.currentTarget && onCancel()}>
      <div ref={dialog} role="dialog" aria-modal="true" aria-labelledby={ids.title} className="dlg flex w-[400px] max-w-[calc(100%-2rem)] flex-col gap-3">
        <div id={ids.title} className="text-[14px] font-semibold text-foreground">
          {labels.createFolderTitle(parent.name)}
        </div>
        <form onSubmit={submit} className="flex flex-col gap-3">
          <div className="flex flex-col gap-1">
            <label htmlFor={ids.field} className="text-[12px] text-muted-foreground">
              {labels.folderName}
            </label>
            <input
              ref={field}
              id={ids.field}
              type="text"
              autoComplete="off"
              spellCheck={false}
              value={name}
              onChange={(e) => {
                setName(e.target.value);
                setError(null);
              }}
              aria-invalid={error !== null}
              aria-describedby={error === null ? undefined : ids.error}
              className="h-11 rounded-pill bg-canvas px-4 text-[13px] text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring"
            />
            {error !== null && (
              <div id={ids.error} className="w-err text-[12px]">
                {error}
              </div>
            )}
          </div>
          <div className="dlg-actions">
            <button type="button" onClick={onCancel} className="outline-btn hover:opacity-80 transition-opacity">
              {labels.cancel}
            </button>
            <button type="submit" className="allow hover:opacity-80 transition-opacity">
              {labels.create}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
