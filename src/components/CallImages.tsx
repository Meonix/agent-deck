import { useEffect, useState } from "react";
import type { ChatImage } from "../api/sessions";
import { labels } from "../labels";
import type { Call } from "./chatTurns";

/** Where a result's images are read, and who shows one full screen; the viewer lives above the rows, which come and go. */
export type ImageSource = {
  load: (toolUseId: string, index: number) => Promise<ChatImage>;
  view: (url: string, name: string) => void;
};

const IMAGE_FILE = /\.(png|jpe?g|gif|webp)$/i;

function nameOf(call: Call, n: number): string {
  const last = call.arg?.split(/[/\\]/).pop() ?? "";
  return IMAGE_FILE.test(last) ? last : labels.chat.imageNumber(n + 1);
}

const REFUSAL = { too_large: labels.chat.imageTooLarge, not_found: labels.chat.imageGone, failed: labels.chat.imageFailed } as const;

function CallImage({ call, n, source }: { call: Call; n: number; source: ImageSource }) {
  const [image, setImage] = useState<ChatImage | null>(null);
  const [undecodable, setUndecodable] = useState(false);
  const { load } = source;
  useEffect(() => {
    let live = true;
    load(call.id, n).then(
      (got) => live && setImage(got),
      () => live && setImage({ ok: false, reason: "failed" }),
    );
    return () => void (live = false);
  }, [load, call.id, n]);
  const name = nameOf(call, n);
  if (image === null) return <div className="sub py-1 text-[12px]">{labels.chat.imageLoading}</div>;
  if (!image.ok || undecodable) return <div className="sub py-1 text-[12px]">{image.ok ? labels.chat.imageFailed : REFUSAL[image.reason]}</div>;
  return (
    <button
      type="button"
      aria-label={labels.chat.viewImage(name)}
      title={labels.chat.viewImage(name)}
      onClick={() => source.view(image.url, name)}
      className="block max-w-full overflow-hidden rounded-row focus-visible:outline-2 focus-visible:outline-[var(--ring)]"
    >
      <img src={image.url} alt={name} onError={() => setUndecodable(true)} className="block max-h-80 max-w-full" />
    </button>
  );
}

/** The images of an opened call's result, read only while it is open (SRS-FR-222). */
export function CallImages({ call, source }: { call: Call; source: ImageSource }) {
  const count = call.result?.images ?? 0;
  if (count === 0) return null;
  return (
    <div className="flex min-w-0 flex-col gap-2 pt-1">
      {Array.from({ length: count }, (_, n) => (
        <CallImage key={n} call={call} n={n} source={source} />
      ))}
    </div>
  );
}
