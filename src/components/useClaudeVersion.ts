import { useEffect, useState } from "react";
import type { SessionsClient, VersionInfo } from "../api/sessions";

/** The Claude Code the sessions run, read once per mount; a failed read counts as unreadable. */
export function useClaudeVersion(client: SessionsClient): VersionInfo | null {
  const [info, setInfo] = useState<VersionInfo | null>(null);
  useEffect(() => {
    let alive = true;
    client.claudeVersionInfo().then(
      (v) => alive && setInfo(v),
      (e) => alive && setInfo({ installed: null, installedError: String(e), tested: "", pinned: false }),
    );
    return () => {
      alive = false;
    };
  }, [client]);
  return info;
}
