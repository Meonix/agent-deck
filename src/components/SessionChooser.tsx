import { Trash, Close } from "./icons";
import { type FocusEvent as ReactFocusEvent, type KeyboardEvent, type RefObject, useId, useLayoutEffect, useRef, useState } from "react";
import { labels } from "../labels";
import { ICON, ICON_SM } from "./icon";
import { formatWhen, type ListedSession, mergeSessions, type OpenSession } from "./sessionList";
import { useModalFocus } from "./useModalFocus";
import type { SessionListState } from "./useSessionList";

const ROW = "li[data-session-row]";
const FIRST_ROWS = 4;

/** Focuses the resume button of the row at `index`; false when there is no such row. */
function focusRowAt(container: Element | null, index: number): boolean {
  const button = container?.querySelectorAll<HTMLElement>(ROW)[index]?.querySelector<HTMLElement>("button");
  button?.focus();
  return button != null;
}
const FOCUS = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring";

type RowAction = (workspaceId: string, row: { id: string; title: string }) => void;
type SelectionProps = {
  /** Session Selection: ids of the ticked rows (SRS-FR-073). */
  selected: string[];
  onSelect(ids: string[]): void;
  onDeleteSelected(workspaceId: string, ids: string[]): void;
  /** A Delete selected is still running (SRS-FR-078). */
  deletingSelection: boolean;
};

type Props = {
  workspaceName: string;
  sessions: SessionListState;
  openSessions: OpenSession[];
  now: number;
  /** A confirm dialog is stacked above: the chooser stands down, keys and focus included. */
  blocked: boolean;
  /** Gets focus once the chooser goes; null when a pane takes it instead. */
  returnFocusTo: RefObject<HTMLElement | null>;
  /** `name` is ready to use: 1 to 60 characters, trimmed. */
  onNewSession(name: string): void;
  onResume: RowAction;
  onDelete: RowAction;
  /** ×, Esc or a click outside: closed without opening a pane. */
  onClose(): void;
} & SelectionProps;

/** A workspace's sessions in a dialog over the workbench, opened from + on its row (SRS-FR-007, SRS-FR-054). */
export function SessionChooser({ workspaceName, blocked, returnFocusTo, onNewSession, onClose, ...list }: Props) {
  const dialog = useRef<HTMLDivElement>(null);
  const nameField = useRef<HTMLInputElement>(null);
  // Off while blocked: its listeners sit on the document, where a stacked confirm's stopPropagation cannot reach them.
  useModalFocus(dialog, nameField, onClose, { active: !blocked, returnTo: returnFocusTo });
  // The row last holding focus, so a delete that removes it can hand focus on instead of dropping it on body.
  const lastRow = useRef<{ row: HTMLElement; index: number } | null>(null);
  const rowsNow = () => [...(dialog.current?.querySelectorAll<HTMLElement>(ROW) ?? [])];
  const onFocusIn = (e: ReactFocusEvent) => {
    const row = (e.target as HTMLElement).closest<HTMLElement>(ROW);
    lastRow.current = row ? { row, index: rowsNow().indexOf(row) } : null;
  };
  // No deps: the render that removes the row is the one to act on.
  useLayoutEffect(() => {
    const last = lastRow.current;
    if (blocked || !last || last.row.isConnected || document.activeElement !== document.body) return;
    lastRow.current = null;
    // The row now at its place is the next one; past the end, the previous one.
    if (!focusRowAt(dialog.current, Math.min(last.index, rowsNow().length - 1))) nameField.current?.focus();
  });
  return (
    <div
      inert={blocked}
      className="scrim absolute inset-0 z-10 flex items-center justify-center"
      onMouseDown={(e) => e.target === e.currentTarget && onClose()}
    >
      <div
        ref={dialog}
        role="dialog"
        aria-modal="true"
        aria-labelledby="session-chooser-title"
        onFocus={onFocusIn}
        className="dlg flex max-h-[calc(100%-2rem)] w-[440px] max-w-[calc(100%-2rem)] flex-col gap-3 overflow-hidden"
      >
        <div className="flex shrink-0 items-center gap-2">
          <h2 id="session-chooser-title" className="min-w-0 flex-1 truncate text-[14px] font-semibold text-foreground">
            {workspaceName}
          </h2>
          <button
            aria-label={labels.close}
            onClick={onClose}
            className={`inline-flex size-7 shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground transition-colors ${FOCUS}`}
          >
            <Close {...ICON} />
          </button>
        </div>
        <NewSession fieldRef={nameField} onStart={onNewSession} />
        <div className="side-label shrink-0 px-1 text-[11px]">{labels.oldSessions}</div>
        <SessionList {...list} />
      </div>
    </div>
  );
}

const MAX_NAME = 60;

/** The name of a new session and the button that starts it; Enter in the field does the same (SRS-FR-018, SRS-FR-190). */
function NewSession({ fieldRef, onStart }: { fieldRef: RefObject<HTMLInputElement | null>; onStart(name: string): void }) {
  const id = useId();
  const [typed, setTyped] = useState("");
  const name = typed.replace(/\p{Cc}+/gu, " ").trim();
  // Counted as the backend counts: one character per code point.
  const tooLong = [...name].length > MAX_NAME;
  const ready = name !== "" && !tooLong;
  const start = () => ready && onStart(name);
  return (
    <div className="flex shrink-0 flex-col gap-1.5">
      <label htmlFor={id} className="side-label px-1 text-[11px]">
        {labels.sessionName}
      </label>
      <div className="flex gap-2">
        <input
          ref={fieldRef}
          id={id}
          type="text"
          autoComplete="off"
          spellCheck={false}
          value={typed}
          onChange={(e) => setTyped(e.target.value)}
          onKeyDown={onEnter(start)}
          aria-invalid={tooLong || undefined}
          aria-describedby={tooLong ? `${id}-error` : undefined}
          className={`h-11 min-w-0 flex-1 rounded-pill bg-canvas px-4 text-[13px] text-foreground ${FOCUS}`}
        />
        <button
          type="button"
          disabled={!ready}
          onClick={start}
          className="send rounded-pill! h-11 shrink-0 px-6 text-[13px] font-medium hover:opacity-90 transition-opacity"
        >
          {labels.openSession}
        </button>
      </div>
      {tooLong && (
        <div id={`${id}-error`} role="status" className="w-err px-1 text-[12px]">
          {labels.nameTooLong}
        </div>
      )}
    </div>
  );
}

type ListProps = Omit<Props, "workspaceName" | "blocked" | "returnFocusTo" | "onNewSession" | "onClose">;

function SessionList({ sessions: state, openSessions, now, onResume, onDelete, selected, onSelect, onDeleteSelected, deletingSelection }: ListProps) {
  // The rest of the rows behind Xem thêm, until the chooser closes (SRS-FR-230).
  const [expanded, setExpanded] = useState(false);
  const list = useRef<HTMLUListElement>(null);
  const focusRow = useRef<number | null>(null);
  useLayoutEffect(() => {
    if (focusRow.current === null) return;
    focusRowAt(list.current, focusRow.current);
    focusRow.current = null;
  });
  switch (state.kind) {
    case "none":
      return null;
    case "missing":
      return <div className="px-4 py-2 text-[13px] text-muted-foreground">{labels.folderGone}</div>;
    case "failed":
      return <Notice text={labels.sessionsFailed} />;
    case "loading":
      return (
        <ul aria-label={labels.loadingSessions} className="rounded-group bg-canvas">
          {Array.from({ length: FIRST_ROWS }, (_, i) => (
            <li key={i} className="flex h-10 items-center gap-2 px-4">
              <span className="skel size-4 rounded-sm animate-pulse" />
              <span className="skel h-3 flex-1 rounded animate-pulse" />
              <span className="skel h-3 w-12 rounded animate-pulse" />
            </li>
          ))}
        </ul>
      );
    case "ready": {
      const rows = mergeSessions(state.listing.sessions, openSessions, state.workspaceId);
      const { unreadable } = state.listing;
      // Only listed rows count: an id whose session went away since it was ticked is not deleted again.
      const ticked = rows.filter((r) => selected.includes(r.id)).map((r) => r.id);
      const workspaceId = state.workspaceId;
      const shown = expanded ? rows : rows.slice(0, FIRST_ROWS);
      const hidden = rows.length - shown.length;
      return (
        <>
          {unreadable > 0 && <Notice text={labels.unreadable(unreadable)} />}
          {rows.length === 0 ? (
            <div className="px-4 py-6 text-center text-[13px] text-muted-foreground">{labels.noSessions}</div>
          ) : (
            <SessionRows
              listRef={list}
              workspaceId={workspaceId}
              rows={shown}
              now={now}
              onResume={onResume}
              onDelete={onDelete}
              ticked={ticked}
              onTick={(id, on) => onSelect(on ? [...ticked, id] : ticked.filter((t) => t !== id))}
            />
          )}
          {hidden > 0 && (
            <button
              onClick={() => {
                focusRow.current = shown.length;
                setExpanded(true);
              }}
              className={`h-10 shrink-0 rounded-md px-4 text-left text-[13px] font-medium text-foreground hover:bg-muted transition-colors ${FOCUS}`}
            >
              {labels.showMore(hidden)}
            </button>
          )}
          {ticked.length > 0 && (
            // Below the scrolling rows, so it stays in view and moves no row.
            <div className="dlg-actions shrink-0">
              <button
                onClick={() => {
                  onSelect(rows.map((r) => r.id));
                  // A ticked row stays in sight before Xoá đã chọn (SRS-FR-075).
                  setExpanded(true);
                }}
                className="hover:opacity-80 transition-opacity"
              >
                {labels.selectAll}
              </button>
              <button
                disabled={deletingSelection}
                onClick={() => onDeleteSelected(workspaceId, ticked)}
                className="btn-danger hover:opacity-80 transition-opacity"
              >
                {labels.deleteSelected(ticked.length)}
              </button>
            </div>
          )}
        </>
      );
    }
  }
}

function SessionRows({ listRef, workspaceId, rows, now, onResume, onDelete, ticked, onTick }: {
  listRef: RefObject<HTMLUListElement | null>;
  workspaceId: string;
  rows: ListedSession[];
  now: number;
  onResume: RowAction;
  onDelete: RowAction;
  ticked: string[];
  onTick(id: string, on: boolean): void;
}) {
  return (
    <ul ref={listRef} aria-label={labels.oldSessions} className="min-h-0 overflow-auto rounded-group bg-canvas">
      {rows.map((row) => (
        <li key={row.id} data-session-row className="group flex h-10 items-center gap-2 px-4 hover:bg-surface transition-colors">
          <input
            type="checkbox"
            aria-label={labels.select(labels.title(row.title))}
            checked={ticked.includes(row.id)}
            onChange={(e) => onTick(row.id, e.target.checked)}
            className="size-4 shrink-0 accent-primary"
          />
          <button
            onClick={() => onResume(workspaceId, { id: row.id, title: row.title })}
            onKeyDown={onEnter(() => onResume(workspaceId, { id: row.id, title: row.title }))}
            className={`flex h-full min-w-0 flex-1 items-center gap-2 rounded text-left text-[13px] text-foreground ${FOCUS}`}
          >
            <span className="min-w-0 flex-1 truncate">{labels.title(row.title)}</span>
            {row.live ? (
              <span className="chip chip-idle shrink-0">{labels.live}</span>
            ) : (
              <span className="shrink-0 text-[11px] text-muted-foreground">{formatWhen(row.lastActivity, now)}</span>
            )}
          </button>
          <button
            aria-label={labels.deleteSession(labels.title(row.title))}
            onClick={() => onDelete(workspaceId, { id: row.id, title: row.title })}
            className="inline-flex size-6 shrink-0 items-center justify-center rounded text-muted-foreground opacity-0 hover:text-error-foreground group-hover:opacity-100 group-focus-within:opacity-100 focus-visible:opacity-100"
          >
            <Trash {...ICON_SM} />
          </button>
        </li>
      ))}
    </ul>
  );
}

// Acting on keydown, with the default stopped, keeps the rest of that Enter out of the terminal the pane focuses.
// An Enter that ends a composition belongs to the input method.
function onEnter(act: () => void) {
  return (e: KeyboardEvent) => {
    if (e.key !== "Enter" || e.nativeEvent.isComposing) return;
    e.preventDefault();
    act();
  };
}

function Notice({ text }: { text: string }) {
  return (
    <div role="status" className="callout-err mx-4 my-2 shrink-0 px-3 py-2 text-xs">
      {text}
    </div>
  );
}
