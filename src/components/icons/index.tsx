import type { ReactElement } from "react";
import {
  Archive as PhArchive,
  ArrowsIn,
  ArrowsOut,
  CaretDown,
  CaretLeft,
  CaretRight,
  ChatCircle,
  Check as PhCheck,
  Copy as PhCopy,
  DotsThree,
  File as PhFile,
  FilePlus as PhFilePlus,
  FileText as PhFileText,
  Folder as PhFolder,
  FolderMinus as PhFolderMinus,
  FolderOpen as PhFolderOpen,
  FolderPlus as PhFolderPlus,
  GearSix,
  Hand,
  Image as PhImage,
  MagnifyingGlass,
  PaperPlaneTilt,
  Power,
  PencilSimple,
  Play,
  Plus as PhPlus,
  Question,
  Sparkle,
  Stop as PhStop,
  TerminalWindow,
  Trash as PhTrash,
  Warning,
  Wrench,
  X,
  type Icon as PhosphorIcon,
  type IconProps as PhosphorProps,
} from "@phosphor-icons/react";

// App names over Phosphor (MIT, phosphoricons.com); the icon-<slug> class lets tests and CSS find an icon by meaning.
export type IconProps = PhosphorProps;
export type IconComponent = (props: IconProps) => ReactElement;

function icon(slug: string, Ph: PhosphorIcon): IconComponent {
  const Icon = ({ className, ...rest }: IconProps) => (
    <Ph className={["icon", `icon-${slug}`, className].filter(Boolean).join(" ")} {...rest} />
  );
  Icon.displayName = slug;
  return Icon;
}

// Session states
export const Approval = icon("approval", Hand);
export const Running = icon("running", Play);
export const Alert = icon("alert", Warning);
export const Check = icon("check", PhCheck);
export const Unknown = icon("unknown", Question);
export const History = icon("history", ChatCircle);
export const Stash = icon("stash", PhArchive);
export const Ended = icon("ended", Power);

// Chat tool calls
export const Agent = icon("agent", Sparkle);
export const Terminal = icon("terminal", TerminalWindow);
export const Tool = icon("tool", Wrench);
export const Search = icon("search", MagnifyingGlass);
export const Edit = icon("edit", PencilSimple);
export const File = icon("file", PhFile);
export const FileText = icon("file-text", PhFileText);
export const FilePlus = icon("file-plus", PhFilePlus);
export const Image = icon("image", PhImage);

// Composer
export const Send = icon("send", PaperPlaneTilt);
export const Stop = icon("stop", PhStop);

// Folders and sidebar
export const Folder = icon("folder", PhFolder);
export const FolderOpen = icon("folder-open", PhFolderOpen);
export const FolderPlus = icon("folder-plus", PhFolderPlus);
export const FolderMinus = icon("folder-minus", PhFolderMinus);
export const Settings = icon("settings", GearSix);
export const Plus = icon("plus", PhPlus);
export const Trash = icon("trash", PhTrash);
export const Copy = icon("copy", PhCopy);
export const More = icon("more", DotsThree);

// Navigation and panes
export const ChevronLeft = icon("chevron-left", CaretLeft);
export const ChevronRight = icon("chevron-right", CaretRight);
export const ChevronDown = icon("chevron-down", CaretDown);
export const Maximize = icon("maximize", ArrowsOut);
export const Minimize = icon("minimize", ArrowsIn);
export const Close = icon("close", X);
