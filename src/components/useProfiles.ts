import { useCallback, useEffect, useRef, useState } from "react";
import { DEFAULT_PROFILE, type Profile, type ProfileListing, type SessionsClient } from "../api/sessions";
import { labels } from "../labels";

/** How often the list is read again while a profile is not ready and the dialog is open (SRS-FR-236). */
export const PENDING_RECHECK_MS = 5_000;

export function profileName(profile: Pick<Profile, "id">): string {
  return profile.id === DEFAULT_PROFILE ? labels.defaultProfile : profile.id;
}

export type ProfilesState = ReturnType<typeof useProfiles>;

/** The profiles the Account Card and the dialog share; `null` until the first read answers. */
export function useProfiles(client: SessionsClient) {
  const [listing, setListing] = useState<ProfileListing | null>(null);
  const alive = useRef(true);
  const refresh = useCallback(async () => {
    try {
      const next = await client.listProfiles();
      if (alive.current) setListing(next);
    } catch {
      // A failed read keeps what was shown.
    }
  }, [client]);
  useEffect(() => {
    alive.current = true;
    void refresh();
    return () => void (alive.current = false);
  }, [refresh]);
  return { listing, refresh };
}
