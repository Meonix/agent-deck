import { Children, isValidElement, type ReactNode } from "react";
import Markdown, { type Components } from "react-markdown";
import remarkGfm from "remark-gfm";
import { labels } from "../labels";
import { thinkingLabel } from "./chatTurns";
import { ICON_SM } from "./icon";
import { Thinking } from "./icons";
import { CLAUDE_TEXT_ATTRIBUTE } from "./QuoteButton";
import { useCopy } from "./useCopy";

function plainText(node: ReactNode): string {
  return Children.toArray(node)
    .map((child) => (typeof child === "string" ? child : isValidElement<{ children?: ReactNode }>(child) ? plainText(child.props.children) : ""))
    .join("");
}

function CopyCode({ text }: { text: string }) {
  const { label, copy } = useCopy(text);
  return (
    <button type="button" onClick={copy} className="code-copy px-2 hover:text-foreground">
      {label ?? labels.chat.copyCode}
    </button>
  );
}

function CodeBlock({ children }: { children?: ReactNode }) {
  const code = isValidElement<{ className?: string; children?: ReactNode }>(children) ? children.props : {};
  const text = plainText(code.children).replace(/\n$/, "");
  const language = /language-(\S+)/.exec(code.className ?? "")?.[1];
  return (
    <div className="code-block my-2 min-w-0 max-w-full">
      <div className="code-head sub flex items-center justify-between pl-3 text-[11px]">
        <span>{language}</span>
        <CopyCode text={text} />
      </div>
      <pre className="overflow-x-auto px-3 py-2 font-mono text-[12px] leading-5 whitespace-pre">{text}</pre>
    </div>
  );
}

// Without rehype-raw and with skipHtml, raw HTML never reaches the page.
const MARKDOWN: Components = {
  pre: CodeBlock,
  code: ({ children }) => <code className="code-inline font-mono text-[12px]">{children}</code>,
  // The webview has no opener and a click must not navigate the app (proposal › Non-Goals).
  a: ({ href, children }) => (
    <span title={href} className="underline">
      {children}
    </span>
  ),
  // An <img> would fetch from a host the model's output chose (design D3).
  img: ({ alt }) => <span>{labels.chat.markdownImage(alt ?? "")}</span>,
  p: ({ children }) => <p className="my-1 whitespace-pre-wrap">{children}</p>,
  ul: ({ children }) => <ul className="my-1 list-disc pl-5">{children}</ul>,
  ol: ({ children }) => <ol className="my-1 list-decimal pl-6">{children}</ol>,
  h1: ({ children }) => <h1 className="mt-3 mb-1 text-[15px] font-semibold">{children}</h1>,
  h2: ({ children }) => <h2 className="mt-3 mb-1 text-[14px] font-semibold">{children}</h2>,
  h3: ({ children }) => <h3 className="mt-2 mb-1 font-semibold">{children}</h3>,
  blockquote: ({ children }) => <blockquote className="md-quote my-1 pl-3">{children}</blockquote>,
  table: ({ children }) => (
    <div className="md-table my-2 max-w-full overflow-x-auto">
      <table>{children}</table>
    </div>
  ),
  input: ({ type, checked }) => <input type={type} checked={checked} disabled readOnly className="mr-1 align-middle" />,
};

const REMARK = [remarkGfm];

/** A text of Claude Code as GitHub-flavoured markdown (SRS-FR-149). */
export function ReplyView({ text, quotable = false }: { text: string; quotable?: boolean }) {
  return (
    <div {...(quotable && { [CLAUDE_TEXT_ATTRIBUTE]: "" })} className="md-body min-w-0 max-w-[85%] leading-relaxed break-words">
      <Markdown components={MARKDOWN} remarkPlugins={REMARK} skipHtml>
        {text}
      </Markdown>
    </div>
  );
}

const COMMAND = /^\/[A-Za-z0-9_:-]+(?=\s|$)/;

/** A prompt stays plain text; a leading /command shows as a chip (SRS-FR-149). */
export function PromptView({ text }: { text: string }) {
  const command = COMMAND.exec(text)?.[0];
  return (
    <div className="bubble ml-auto w-fit max-w-[70%] px-3 py-2 whitespace-pre-wrap break-words">
      {command ? (
        <>
          <span className="cmd-chip">{command}</span>
          {text.slice(command.length)}
        </>
      ) : (
        text
      )}
    </div>
  );
}

/** "Đã nghĩ N giây" in place of the thinking itself (SRS-FR-149). */
export function ThinkingLine({ durationMs }: { durationMs?: number }) {
  return (
    <div className="sub flex items-center gap-2 py-1 text-[12px]">
      <Thinking {...ICON_SM} className="shrink-0" />
      <span>{thinkingLabel(durationMs)}</span>
    </div>
  );
}
