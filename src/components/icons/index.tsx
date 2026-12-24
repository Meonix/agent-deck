import type { ReactElement } from "react";
import { HugeiconsIcon, type HugeiconsProps, type IconSvgElement } from "@hugeicons/react";
import {
  Add01Icon,
  Alert02Icon,
  ArchiveIcon,
  ArrowDown01Icon,
  ArrowDown02Icon,
  ArrowExpand01Icon,
  ArrowLeft01Icon,
  ArrowRight01Icon,
  ArrowShrink01Icon,
  ArrowUp02Icon,
  Attachment01Icon,
  BrainIcon,
  Cancel01Icon,
  ComputerTerminal01Icon,
  Copy01Icon,
  Delete02Icon,
  File01Icon,
  File02Icon,
  FileAddIcon,
  Folder01Icon,
  FolderAddIcon,
  FolderRemoveIcon,
  HelpCircleIcon,
  Image01Icon,
  Loading03Icon,
  Message01Icon,
  MoreHorizontalIcon,
  PencilEdit01Icon,
  PlayIcon,
  PowerIcon,
  Refresh01Icon,
  Search01Icon,
  SentIcon,
  Settings01Icon,
  Shield01Icon,
  SparklesIcon,
  StopIcon,
  Tick02Icon,
  Wrench01Icon,
  ZoomInAreaIcon,
  ZoomOutAreaIcon,
} from "@hugeicons/core-free-icons";

// App names over Hugeicons free (MIT, hugeicons.com); the icon-<slug> class lets tests and CSS find an icon by meaning.
export type IconProps = Omit<HugeiconsProps, "icon" | "altIcon" | "showAlt" | "ref">;
export type IconComponent = (props: IconProps) => ReactElement;

function icon(slug: string, svg: IconSvgElement): IconComponent {
  const Icon = ({ className, ...rest }: IconProps) => (
    <HugeiconsIcon icon={svg} className={["icon", `icon-${slug}`, className].filter(Boolean).join(" ")} {...rest} />
  );
  Icon.displayName = slug;
  return Icon;
}

// Session states
export const Approval = icon("approval", Shield01Icon);
export const Running = icon("running", PlayIcon);
export const Alert = icon("alert", Alert02Icon);
export const Check = icon("check", Tick02Icon);
export const Unknown = icon("unknown", HelpCircleIcon);
export const History = icon("history", Message01Icon);
export const Stash = icon("stash", ArchiveIcon);
export const Ended = icon("ended", PowerIcon);

// Chat tool calls
export const Agent = icon("agent", SparklesIcon);
export const Terminal = icon("terminal", ComputerTerminal01Icon);
export const Tool = icon("tool", Wrench01Icon);
export const Search = icon("search", Search01Icon);
export const Edit = icon("edit", PencilEdit01Icon);
export const File = icon("file", File01Icon);
export const FileText = icon("file-text", File02Icon);
export const FilePlus = icon("file-plus", FileAddIcon);
export const Image = icon("image", Image01Icon);
export const Thinking = icon("thinking", BrainIcon);
export const Spinner = icon("spinner", Loading03Icon);

// Chat list and image viewer
export const ArrowUp = icon("arrow-up", ArrowUp02Icon);
export const ArrowDown = icon("arrow-down", ArrowDown02Icon);
export const ZoomIn = icon("zoom-in", ZoomInAreaIcon);
export const ZoomOut = icon("zoom-out", ZoomOutAreaIcon);

// Composer
export const Send = icon("send", SentIcon);
export const Attach = icon("attach", Attachment01Icon);
export const Stop = icon("stop", StopIcon);

// Folders and sidebar
export const Folder = icon("folder", Folder01Icon);
export const FolderPlus = icon("folder-plus", FolderAddIcon);
export const FolderMinus = icon("folder-minus", FolderRemoveIcon);
export const Settings = icon("settings", Settings01Icon);
export const Plus = icon("plus", Add01Icon);
export const Trash = icon("trash", Delete02Icon);
export const Copy = icon("copy", Copy01Icon);
export const More = icon("more", MoreHorizontalIcon);

// Navigation and panes
export const ChevronLeft = icon("chevron-left", ArrowLeft01Icon);
export const ChevronRight = icon("chevron-right", ArrowRight01Icon);
export const ChevronDown = icon("chevron-down", ArrowDown01Icon);
export const Maximize = icon("maximize", ArrowExpand01Icon);
export const Minimize = icon("minimize", ArrowShrink01Icon);
export const Close = icon("close", Cancel01Icon);
export const Reopen = icon("reopen", Refresh01Icon);
