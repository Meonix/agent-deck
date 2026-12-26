import { useEffect, useState } from "react";
import type { MachineReading, SessionsClient } from "../api/sessions";

export const MACHINE_POLL_MS = 15_000;

const isVisible = () => document.visibilityState === "visible";

/** The latest machine reading, asked at once and every 15 s while `active` and the window is visible (SRS-FR-250). */
export function useMachine(client: SessionsClient, active: boolean): MachineReading | null {
  const [reading, setReading] = useState<MachineReading | null>(null);
  const [visible, setVisible] = useState(isVisible);

  useEffect(() => {
    const onChange = () => setVisible(isVisible());
    document.addEventListener("visibilitychange", onChange);
    return () => document.removeEventListener("visibilitychange", onChange);
  }, []);

  useEffect(() => {
    if (!active || !visible) return;
    let alive = true;
    // A failed read keeps the last reading.
    const read = () => void client.machineReading().then((next) => alive && setReading(next), () => {});
    read();
    const timer = setInterval(read, MACHINE_POLL_MS);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, [client, active, visible]);

  return reading;
}
