import { Close } from "./icons";
import { useEffect, useId, useRef, useState } from "react";
import type { Profile, SessionsClient } from "../api/sessions";
import { labels, profileReason } from "../labels";
import { ICON } from "./icon";
import { useModalFocus } from "./useModalFocus";
import { PENDING_RECHECK_MS, profileName, type ProfilesState } from "./useProfiles";

const FOCUS = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const PILL = `inline-flex h-9 items-center whitespace-nowrap rounded-pill px-4 text-[13px] font-medium disabled:opacity-50 ${FOCUS}`;
const CHIP = "ml-2 inline-flex h-5 items-center rounded-pill bg-accent px-2 align-middle text-[11px] font-semibold text-accent-foreground";

/** A refusal already worded for the error line. */
class Failure {
  constructor(readonly text: string) {}
}

const failWith = (label: (why: string) => string) => (e: unknown): never => {
  throw new Failure(label(profileReason(e)));
};

type Props = {
  client: SessionsClient;
  profiles: ProfilesState;
  /** Runs a line in the Home Terminal, shown; rejects with "terminal_busy:<command>" while it runs a program. */
  onLogin(line: string): Promise<void>;
  onClose(): void;
};

/** "Tài khoản Claude": the profiles, Dùng on a ready one, Đăng nhập on one that is not, Thêm profile. Never switches by itself. */
export function ProfileDialog({ client, profiles, onLogin, onClose }: Props) {
  const dialog = useRef<HTMLDivElement>(null);
  const closeButton = useRef<HTMLButtonElement>(null);
  useModalFocus(dialog, closeButton, onClose);
  const titleId = useId();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const { listing, refresh } = profiles;
  const anyPending = listing?.profiles.some((p) => !p.ready) ?? false;

  useEffect(() => {
    void refresh();
  }, [refresh]);

  // The next read waits for the last one: a probe can take seconds per profile.
  useEffect(() => {
    if (!anyPending) return;
    let stopped = false;
    let timer: ReturnType<typeof setTimeout>;
    const next = () => {
      timer = setTimeout(async () => {
        await refresh();
        if (!stopped) next();
      }, PENDING_RECHECK_MS);
    };
    next();
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  }, [anyPending, refresh]);

  async function act(work: () => Promise<void>) {
    if (busy) return;
    setBusy(true);
    setError(null);
    try {
      await work();
    } catch (e) {
      setError(e instanceof Failure ? e.text : profileReason(e));
    }
    await refresh();
    setBusy(false);
  }

  const runLogin = (line: string | null) =>
    (line === null ? Promise.reject("claude_missing") : onLogin(line)).catch(failWith(labels.loginFailed));
  const add = () =>
    act(async () => {
      const added = await client.addProfile().catch(failWith(labels.addProfileFailed));
      await runLogin(added.loginCommand);
    });
  const login = (profile: Profile) =>
    act(async () => runLogin(await client.profileLoginCommand(profile.id).catch(failWith(labels.loginFailed))));
  const choose = (profile: Profile) => act(() => client.chooseProfile(profile.id).catch(failWith(labels.chooseProfileFailed)));

  return (
    <div className="scrim absolute inset-0 z-10 flex overflow-auto px-4 py-6">
      <div ref={dialog} role="dialog" aria-modal="true" aria-labelledby={titleId} className="m-auto w-[560px] max-w-full rounded-dialog bg-canvas p-4">
        <div className="flex items-start px-2 pb-2">
          <h2 id={titleId} className="flex-1 text-[22px] font-semibold text-foreground">
            {labels.accountTitle}
          </h2>
          <button
            ref={closeButton}
            aria-label={labels.close}
            onClick={onClose}
            className={`inline-flex size-9 shrink-0 items-center justify-center rounded-md bg-muted text-foreground hover:opacity-80 ${FOCUS}`}
          >
            <Close {...ICON} />
          </button>
        </div>
        {error && (
          <p role="alert" className="mx-2 mb-2 rounded-tile bg-error-bg px-3 py-2 text-[13px] text-error-foreground">
            {error}
          </p>
        )}
        <ul className="m-0 list-none rounded-group bg-surface p-1">
          {listing?.profiles.map((profile) => {
            const name = profileName(profile);
            const active = listing.active === profile.id;
            return (
              <li key={profile.id} aria-label={name} className="flex min-h-12 items-center gap-2 px-3 py-1 text-[15px] text-foreground">
                <span className="min-w-0 flex-1 break-words">
                  {labels.profileLine(name, profile.ready)}
                  {active && <span className={CHIP}>{labels.activeProfile}</span>}
                </span>
                {profile.ready && !active && (
                  <button aria-label={labels.useProfile(name)} disabled={busy} onClick={() => void choose(profile)} className={`${PILL} bg-muted text-foreground`}>
                    Dùng
                  </button>
                )}
                {!profile.ready && (
                  <button aria-label={labels.loginProfile(name)} disabled={busy} onClick={() => void login(profile)} className={`${PILL} bg-muted text-foreground`}>
                    Đăng nhập
                  </button>
                )}
              </li>
            );
          })}
        </ul>
        <div className="flex justify-end px-1 pt-3">
          <button disabled={busy} onClick={() => void add()} className={`${PILL} bg-primary text-primary-foreground`}>
            {labels.addProfile}
          </button>
        </div>
      </div>
    </div>
  );
}
