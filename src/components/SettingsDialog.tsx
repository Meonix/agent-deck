import { Close } from "./icons";
import { type ReactNode, useCallback, useEffect, useId, useRef, useState } from "react";
import type { PermissionMode, SessionsClient, Settings, UpdateResult, VersionInfo } from "../api/sessions";
import { labels } from "../labels";
import { formatSize } from "./attachments";
import { CHECKED_VERSION } from "./claudeScreenText";
import { ICON } from "./icon";
import { useModalFocus } from "./useModalFocus";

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
                  className={`flex size-5 shrink-0 items-center justify-center rounded-full border-2 ${checked ? "border-primary" : "border-muted-foreground"}`}
                >
                  {checked && <span className="size-2.5 rounded-full bg-primary" />}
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
            className={`flex h-6 w-11 shrink-0 items-center rounded-full px-0.5 disabled:opacity-50 ${codeMode === undefined ? "justify-center bg-muted" : codeMode ? "justify-end bg-primary" : "justify-start bg-muted-foreground"} focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2`}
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
