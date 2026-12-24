import { Close } from "./icons";
import { type ReactNode, useCallback, useEffect, useId, useRef, useState } from "react";
import type { PermissionMode, SessionsClient, Settings, UpdateResult, VersionInfo } from "../api/sessions";
import { labels } from "../labels";
import { formatSize } from "./attachments";
import { CHECKED_VERSION } from "./claudeScreenText";
import { ICON } from "./icon";
import { useModalFocus } from "./useModalFocus";
import { MAX_QUICK_PROMPTS, quickPromptsOf, useQuickPrompts } from "./useQuickPrompts";

const MODES: readonly PermissionMode[] = ["default", "acceptEdits", "auto"];
const FOCUS = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const PILL = `inline-flex h-9 items-center whitespace-nowrap rounded-pill px-4 text-[13px] font-medium disabled:opacity-50 ${FOCUS}`;

type Props = { client: SessionsClient; onClose(): void };

/** The Settings Page (SRS-FR-145): every choice is saved as soon as it is made; there is no Save button. */
export function SettingsDialog({ client, onClose }: Props) {
  const dialog = useRef<HTMLDivElement>(null);
  const closeButton = useRef<HTMLButtonElement>(null);
  useModalFocus(dialog, closeButton, onClose);
  const titleId = useId();

  return (
    <div className="scrim absolute inset-0 z-10 flex overflow-auto px-4 py-6">
      <div
        ref={dialog}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        className="m-auto w-[560px] max-w-full rounded-dialog bg-canvas p-4 min-[960px]:w-[860px]"
      >
        <div className="flex items-start px-2 pb-2">
          <div className="flex-1">
            <h2 id={titleId} className="text-[22px] font-semibold text-foreground">
              {labels.settings}
            </h2>
            <p className="text-[13px] text-muted-foreground">{labels.settingsApplyLater}</p>
          </div>
          <button
            ref={closeButton}
            aria-label={labels.close}
            onClick={onClose}
            className={`inline-flex size-9 shrink-0 items-center justify-center rounded-md bg-muted text-foreground hover:opacity-80 ${FOCUS}`}
          >
            <Close {...ICON} />
          </button>
        </div>
        <div className="grid grid-cols-1 gap-4 min-[960px]:grid-cols-2">
          <div className="space-y-1">
            <SessionSettings client={client} />
            <QuickPromptsCard client={client} />
          </div>
          <div className="space-y-1">
            <ClaudeCodeCard client={client} />
            <PromptFilesCard client={client} />
          </div>
        </div>
      </div>
    </div>
  );
}

/** Late answers land after the dialog closed; they are dropped. */
function useAlive() {
  const alive = useRef(true);
  useEffect(() => {
    alive.current = true;
    return () => void (alive.current = false);
  }, []);
  return alive;
}

function Group({ heading, headingId, children }: { heading: string; headingId?: string; children: ReactNode }) {
  return (
    <>
      <h3 id={headingId} className="px-3 pt-1 pb-1 text-[length:var(--oneui-subheader-size)] font-normal text-muted-foreground">
        {heading}
      </h3>
      <div className="rounded-group bg-surface p-1">{children}</div>
    </>
  );
}

function SessionSettings({ client }: { client: SessionsClient }) {
  const alive = useAlive();
  const [settings, setSettings] = useState<Settings | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    client.getSettings().then(
      (s) => alive.current && setSettings(s),
      () => alive.current && setFailed(labels.loadSettingsFailed),
    );
  }, [client, alive]);

  const latestSave = useRef(0);
  /** Shows the choice at once and goes back to what was saved if saving fails. */
  const choose = (next: Partial<Settings>, save: Promise<void>) => {
    if (!settings) return;
    const before = settings;
    const ticket = ++latestSave.current;
    setSettings({ ...settings, ...next });
    setFailed(null);
    save.catch(() => {
      // An older save failing late must not undo a newer choice.
      if (!alive.current || ticket !== latestSave.current) return;
      setSettings(before);
      setFailed(labels.saveSettingFailed);
    });
  };

  const headingId = useId();
  const hintId = useId();
  const codeMode = settings?.codeMode;
  return (
    <>
      <Group heading={labels.permissionHeading} headingId={headingId}>
        <div role="radiogroup" aria-labelledby={headingId}>
          {MODES.map((mode) => {
            const checked = settings?.permissionMode === mode;
            return (
              <label
                key={mode}
                className={`flex min-h-[52px] cursor-pointer items-center gap-3 rounded-row px-3 has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-inset has-[:focus-visible]:ring-ring ${checked ? "bg-accent" : "hover:bg-muted"}`}
              >
                <input
                  type="radio"
                  name="permission-mode"
                  className="sr-only"
                  checked={checked}
                  disabled={!settings}
                  onChange={() => choose({ permissionMode: mode }, client.setPermissionMode(mode))}
                />
                <span
                  aria-hidden="true"
                  className={`flex size-5 shrink-0 items-center justify-center rounded-full border-2 ${checked ? "border-ring" : "border-muted-foreground"}`}
                >
                  {checked && <span className="size-2.5 rounded-full bg-ring" />}
                </span>
                <span>
                  <span className={`block text-[14px] ${checked ? "text-accent-foreground" : "text-foreground"}`}>
                    {labels.permissionModes[mode]}
                  </span>
                  <span className="block text-[12px] text-muted-foreground">{labels.permissionHints[mode]}</span>
                </span>
              </label>
            );
          })}
        </div>
      </Group>
      <Group heading={labels.codeMode}>
        <div className="flex items-start gap-3 px-3 py-3">
          <div id={hintId} className="flex-1">
            <div className="text-[14px] text-foreground">{labels.codeMode}</div>
            <div className="text-[12px] text-muted-foreground">{labels.codeModeHint}</div>
            <div className="mt-1 text-[12px] text-muted-foreground">{labels.codeModeOffHint}</div>
          </div>
          <button
            role="switch"
            aria-checked={codeMode}
            aria-busy={codeMode === undefined || undefined}
            aria-label={labels.codeMode}
            aria-describedby={hintId}
            disabled={!settings}
            onClick={() => choose({ codeMode: !codeMode }, client.setCodeMode(!codeMode))}
            className={`flex h-6 w-11 shrink-0 items-center rounded-full px-0.5 disabled:opacity-50 ${codeMode === undefined ? "justify-center bg-muted" : codeMode ? "justify-end bg-ring" : "justify-start bg-muted-foreground"} focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2`}
          >
            <span className="size-5 rounded-full bg-white" />
          </button>
        </div>
      </Group>
      {failed && (
        <p role="alert" className="px-3 text-[12px] text-error-foreground">
          {failed}
        </p>
      )}
    </>
  );
}

/** Lệnh nhanh (SRS-FR-208): each change saves the whole list, and the list changes only once it was saved. */
function QuickPromptsCard({ client }: { client: SessionsClient }) {
  const alive = useAlive();
  const prompts = useQuickPrompts(client);
  const [fresh, setFresh] = useState("");
  const [editing, setEditing] = useState<{ index: number; text: string } | null>(null);
  const [saving, setSaving] = useState(false);
  const [failed, setFailed] = useState(false);
  const headingId = useId();

  const save = async (next: string[]) => {
    setSaving(true);
    setFailed(false);
    try {
      await client.setQuickPrompts(next);
      quickPromptsOf(client).set(next);
      return true;
    } catch {
      if (alive.current) setFailed(true);
      return false;
    } finally {
      if (alive.current) setSaving(false);
    }
  };
  const list = prompts ?? [];
  const busy = prompts === null || saving;
  const add = async () => {
    if (await save([...list, fresh])) setFresh("");
  };
  const change = async (index: number, text: string) => {
    if (await save(list.map((item, at) => (at === index ? text : item)))) setEditing(null);
  };
  const remove = (index: number) => void save(list.filter((_, at) => at !== index));

  return (
    <div role="group" aria-labelledby={headingId}>
      <Group heading={labels.quickPrompts} headingId={headingId}>
        <div className="flex items-end gap-2 px-3 py-2">
          <textarea
            aria-label={labels.newQuickPrompt}
            placeholder={labels.newQuickPrompt}
            rows={1}
            value={fresh}
            readOnly={busy}
            onChange={(e) => setFresh(e.target.value)}
            className={`max-h-24 min-w-0 flex-1 resize-none rounded-md border border-border bg-canvas px-3 py-2 text-[13px] text-foreground ${FOCUS}`}
          />
          <button
            type="button"
            disabled={busy || editing !== null || fresh.trim() === "" || list.length >= MAX_QUICK_PROMPTS}
            onClick={() => void add()}
            className={`${PILL} bg-muted text-foreground`}
          >
            {labels.addQuickPrompt}
          </button>
        </div>
        {prompts !== null && list.length === 0 && <p className="px-3 pb-2 text-[12px] text-muted-foreground">{labels.noQuickPrompts}</p>}
        <ul>
          {list.map((text, index) => (
            <li key={`${index}:${text}`} className="px-3 py-1">
              {editing?.index === index ? (
                <div className="flex flex-col gap-2 py-1">
                  <textarea
                    aria-label={labels.quickPromptField}
                    rows={2}
                    value={editing.text}
                    readOnly={saving}
                    onChange={(e) => setEditing({ index, text: e.target.value })}
                    className={`resize-none rounded-md border border-border bg-canvas px-3 py-2 text-[13px] text-foreground ${FOCUS}`}
                  />
                  <div className="flex justify-end gap-2">
                    <button type="button" disabled={saving} onClick={() => setEditing(null)} className={`${PILL} text-foreground`}>
                      {labels.cancel}
                    </button>
                    <button
                      type="button"
                      disabled={saving || editing.text.trim() === ""}
                      onClick={() => void change(index, editing.text)}
                      className={`${PILL} bg-muted text-foreground`}
                    >
                      {labels.saveQuickPrompt}
                    </button>
                  </div>
                </div>
              ) : (
                <div className="flex items-center gap-2">
                  <span className="line-clamp-2 min-w-0 flex-1 whitespace-pre-wrap break-words text-[13px] text-foreground">{text}</span>
                  <button
                    type="button"
                    aria-label={labels.editQuickPrompt(text)}
                    disabled={busy || editing !== null}
                    onClick={() => setEditing({ index, text })}
                    className={`${PILL} px-3 text-foreground`}
                  >
                    {labels.edit}
                  </button>
                  <button
                    type="button"
                    aria-label={labels.removeQuickPrompt(text)}
                    disabled={busy || editing !== null}
                    onClick={() => remove(index)}
                    className={`${PILL} px-3 text-error-foreground`}
                  >
                    {labels.remove}
                  </button>
                </div>
              )}
            </li>
          ))}
        </ul>
        {failed && (
          <p role="alert" className="px-3 pb-2 text-[12px] text-error-foreground">
            {labels.quickPromptsSaveFailed}
          </p>
        )}
      </Group>
    </div>
  );
}

/** `running` survives the dialog closing (SRS-FR-184); `unseen` is a result that came while no dialog was open. */
type UpdateStore = { running: boolean; unseen: UpdateResult | null; listeners: Set<(result: UpdateResult | null) => void> };

const updates = new WeakMap<SessionsClient, UpdateStore>();

function updateStore(client: SessionsClient): UpdateStore {
  let store = updates.get(client);
  if (!store) {
    store = { running: false, unseen: null, listeners: new Set() };
    updates.set(client, store);
  }
  return store;
}

// Only the button's click ever starts an update (SRS-FR-186); a failure waits for the next click (SRS-FR-185).
async function startUpdate(client: SessionsClient) {
  const store = updateStore(client);
  if (store.running) return;
  store.running = true;
  store.unseen = null;
  store.listeners.forEach((cb) => cb(null));
  let result: UpdateResult;
  try {
    result = await client.updateClaudeCode();
  } catch (e) {
    result = { kind: "failed", reason: String(e) };
  }
  store.running = false;
  if (store.listeners.size === 0) store.unseen = result;
  store.listeners.forEach((cb) => cb(result));
}

/**
 * A result is shown once: by the dialog open when it comes, or by the next one opened. `live` marks a result that came
 * while this dialog was open, so it is newer than this dialog's version read.
 */
function useUpdate(client: SessionsClient) {
  const store = updateStore(client);
  const [running, setRunning] = useState(store.running);
  const [shown, setShown] = useState(() => (store.unseen ? { result: store.unseen, live: false } : null));
  useEffect(() => {
    const own = updateStore(client);
    // Claimed here rather than in the state initializer, which StrictMode runs twice.
    if (own.unseen === shown?.result) own.unseen = null;
    setRunning(own.running);
    const cb = (result: UpdateResult | null) => {
      setRunning(own.running);
      setShown(result ? { result, live: true } : null);
    };
    own.listeners.add(cb);
    return () => void own.listeners.delete(cb);
  }, [client]);
  return { running, shown };
}

function ClaudeCodeCard({ client }: { client: SessionsClient }) {
  const alive = useAlive();
  const [info, setInfo] = useState<VersionInfo | null>(null);
  const { running, shown } = useUpdate(client);
  useEffect(() => {
    client.claudeVersionInfo().then(
      (v) => alive.current && setInfo(v),
      (e) => alive.current && setInfo({ installed: null, installedError: String(e), latest: null, latestError: String(e) }),
    );
  }, [client, alive]);

  const update = shown?.result ?? null;
  const fresh = shown?.live && (update?.kind === "updated" || update?.kind === "alreadyLatest") ? update.version : null;
  const installed = fresh ?? info?.installed ?? null;
  const line = !info
    ? labels.versionLine("…")
    : installed
      ? labels.versionLine(installed, info.latest)
      : (info.installedError ?? "");
  const sub = running
    ? labels.updateRunning
    : !info
      ? labels.readingLatest
      : info.latest === null
        ? labels.latestFailed
        : update?.kind === "updated"
          ? labels.newPanesUseVersion
          : labels.openPanesKeepVersion;
  const upToDate = installed !== null && installed === info?.latest;

  return (
    <Group heading={labels.claudeCodeHeading}>
      <div className="space-y-3 px-3 py-3">
        <div>
          <div className="text-[14px] text-foreground">{line}</div>
          <div className="text-[12px] text-muted-foreground">{sub}</div>
          {update && !running && <UpdateNote result={update} />}
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={() => void startUpdate(client)}
            disabled={!info || running}
            className={`${PILL} ${upToDate ? "bg-muted text-foreground" : "bg-primary text-primary-foreground"} hover:opacity-80`}
          >
            {running ? labels.updating : labels.updateNow}
          </button>
          {installed !== null && installed !== CHECKED_VERSION && (
            <span className="chip chip-app">{labels.versionDiffers(CHECKED_VERSION)}</span>
          )}
        </div>
      </div>
    </Group>
  );
}

function UpdateNote({ result }: { result: UpdateResult }) {
  switch (result.kind) {
    case "updated":
      return <div className="mt-1 text-[12px] text-foreground">{labels.updatedTo(result.version)}</div>;
    case "alreadyLatest":
      return <div className="mt-1 text-[12px] text-foreground">{labels.alreadyLatest}</div>;
    case "failed":
      return (
        <div role="alert" className="mt-1 text-[12px] text-error-foreground">
          {labels.updateFailed(result.reason)}
        </div>
      );
    case "busy":
      return <div className="mt-1 text-[12px] text-muted-foreground">{labels.updateBusy}</div>;
  }
}

function PromptFilesCard({ client }: { client: SessionsClient }) {
  const alive = useAlive();
  const [summary, setSummary] = useState<{ count: number; bytes: number } | null>(null);
  const [clearing, setClearing] = useState(false);
  const [freed, setFreed] = useState<number | null>(null);
  const [clearFailed, setClearFailed] = useState(false);
  const [countFailed, setCountFailed] = useState(false);
  const count = useCallback(
    () =>
      client.promptFilesSummary().then(
        (s) => {
          if (!alive.current) return;
          setSummary(s);
          setCountFailed(false);
        },
        () => {
          if (!alive.current) return;
          setSummary(null);
          setCountFailed(true);
        },
      ),
    [client, alive],
  );
  useEffect(() => void count(), [count]);

  const clear = async () => {
    setClearing(true);
    setClearFailed(false);
    setFreed(null);
    try {
      const bytes = await client.clearPromptFiles();
      if (alive.current) setFreed(bytes);
    } catch {
      if (alive.current) setClearFailed(true);
    }
    await count();
    if (alive.current) setClearing(false);
  };

  const [title, hint] = !summary
    ? [labels.countingFiles, labels.filesToClearHint]
    : summary.count > 0
      ? [labels.filesToClear(summary.count, formatSize(summary.bytes)), labels.filesToClearHint]
      : freed !== null
        ? [labels.fileCount(0), labels.noFilesLeft]
        : [labels.nothingToClear, labels.nothingToClearHint];

  return (
    <Group heading={labels.clearFilesHeading}>
      <div className="space-y-2 px-3 py-3">
        <div className="flex items-center gap-3">
          {countFailed ? (
            <div role="alert" className="flex-1 text-[14px] text-error-foreground">
              {labels.countFilesFailed}
            </div>
          ) : (
            <div className="flex-1">
              <div className="text-[14px] text-foreground">{title}</div>
              <div className="text-[12px] text-muted-foreground">{hint}</div>
            </div>
          )}
          <button
            onClick={() => void clear()}
            disabled={!summary || summary.count === 0 || clearing}
            className={`${PILL} bg-muted text-foreground hover:opacity-80`}
          >
            {labels.clearFiles}
          </button>
        </div>
        {freed !== null && <div className="text-[12px] text-foreground">{labels.freed(formatSize(freed))}</div>}
        {clearFailed && (
          <div role="alert" className="text-[12px] text-error-foreground">
            {labels.clearFailed}
          </div>
        )}
      </div>
    </Group>
  );
}
