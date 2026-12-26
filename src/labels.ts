import type { CacheGroup, PanelKey, SessionState, UsageWindow } from "./api/sessions";
import type { CountTone, PillState } from "./components/statusHighlight";

/** RULE-01's title for a session with no prompt yet; a data value the backend also sends. */
export const UNTITLED_DATA = "(untitled)";

const APP_REASONS: Record<string, string> = {
  "Waiting for you": "Đang chờ bạn",
  Question: "Câu hỏi",
  Plan: "Kế hoạch",
  unknown: "không rõ",
};

const state: Record<SessionState, string> = {
  Running: "Đang chạy",
  Background: "Chạy nền",
  "Needs Approval": "Cần duyệt",
  Error: "Lỗi",
  Done: "Xong lượt",
  Ready: "Sẵn sàng",
  Interrupted: "Bị ngắt",
  Ended: "Đã kết thúc",
};

/** Every label and message the app shows, in Vietnamese (SRS-NFR-008, SRS section 7 › Bảng nhãn). */
export const labels = {
  state,
  /** A session title as shown; "(untitled)" stays the data value everywhere else. */
  title: (title: string) => (title === UNTITLED_DATA ? "(chưa có tên)" : title),
  /** The status reasons the backend makes up itself (signal.rs); tool names and Claude Code's text pass through. */
  reason: (reason: string) => APP_REASONS[reason] ?? reason,

  appTitle: "Agent Deck",
  sidebar: "Folder làm việc",
  showSidebar: "Hiện cột trái",
  hideSidebar: "Ẩn cột trái",
  addFolder: "Thêm folder",
  removeFolder: "Bỏ folder",
  missing: "Không còn",
  otherFolders: (n: number) => `Folder khác (${n})`,
  copyPath: "Chép đường dẫn",
  createSubfolder: "Tạo folder con",
  createFolderTitle: (parent: string) => `Tạo folder trong ${parent}`,
  folderName: "Tên folder",
  create: "Tạo",
  folderNameEmpty: "Nhập tên folder",
  folderNameTaken: "Đã có folder tên này",
  folderNameBadChar: 'Tên không được chứa / \\ : * ? " < > |',
  folderNameBadEnd: "Tên không được kết thúc bằng dấu chấm hay khoảng trắng",
  folderNameReserved: "Tên này Windows dành riêng",
  createFolderFailed: "Không tạo được folder",
  copyPathFailed: "Không chép được đường dẫn",
  folderMenu: (name: string) => `Tuỳ chọn folder ${name}`,
  openChooser: (name: string) => `Mở phiên của ${name}`,
  collapse: (name: string) => `Thu gọn ${name}`,
  expand: (name: string) => `Mở ${name}`,
  /** The count on a workspace row: sessions that need the user, else every open session (SRS-FR-040). */
  folderCount: (n: number, tone: CountTone) =>
    tone === "Error" ? `${n} phiên lỗi` : tone === "Needs Approval" ? `${n} phiên cần duyệt` : `${n} phiên đang mở`,
  statusPills: "Số phiên theo trạng thái",
  statusPill: (n: number, state: PillState) => `${n} ${labels.state[state].toLowerCase()}`,
  stashedSessions: "Để dành",
  stashedCount: (n: number) => `Để dành (${n})`,
  unstash: (title: string) => `Bỏ ${title} khỏi Để dành`,
  unstashTip: "Bỏ khỏi Để dành",

  noFolders: "Chưa có folder nào",
  noFoldersHint: "Thêm folder bạn hay làm việc với Claude Code để mở phiên.",
  noPanes: "Chưa mở phiên nào",
  noPanesHint: "Bấm + trên dòng folder để mở phiên mới hoặc mở lại phiên cũ.",
  sessionName: "Tên phiên",
  openSession: "Mở",
  nameTooLong: "Tên tối đa 60 ký tự",
  sessionLimit: "Đã đủ 10 phiên",

  loadingSessions: "Đang tải phiên",
  folderGone: "Folder này không còn trên máy.",
  sessionsFailed: "Không đọc được các phiên",
  unreadable: (n: number) => `${n} phiên không đọc được`,
  oldSessions: "Mở lại phiên cũ",
  noSessions: "Chưa có phiên nào",
  live: "Đang mở",
  deleteSession: (title: string) => `Xoá ${title}`,
  select: (title: string) => `Chọn ${title}`,
  selectAll: "Chọn tất cả",
  showMore: (n: number) => `Xem thêm ${n} phiên`,
  deleteSelected: (n: number) => `Xoá đã chọn (${n})`,

  justNow: "vừa xong",
  minutesAgo: (n: number) => `${n} phút trước`,
  hoursAgo: (n: number) => `${n} giờ trước`,
  yesterday: "hôm qua",
  daysAgo: (n: number) => `${n} ngày trước`,
  lastWeek: "tuần trước",
  date: (day: number, month: number) => `${day}/${month}`,
  dateWithYear: (day: number, month: number, year: number) => `${day}/${month}/${year}`,

  notStarted: "Chưa khởi động",
  statusUnavailable: "Không theo dõi được trạng thái",
  othersBadge: (n: number) => `${n} phiên cần bạn`,
  othersBadgeText: (n: number) => `${n} cần bạn`,
  stashSession: "Để dành phiên",
  maximizePane: "Phóng to ô",
  restorePane: "Thu về ô",
  closePane: "Đóng ô",
  closeSession: (title: string) => `Đóng phiên ${title}`,
  startFailed: "Không khởi động được Claude Code",
  /** SRS-FR-182: a Code Mode session resumed while Code Mode is off. */
  codeModeBlocked: "Bật Code Mode để mở lại",
  codeModeBlockedHint: "Phiên này từng chạy với Code Mode. Claude Code không mở lại phiên Code Mode khi Code Mode đang tắt.",
  startFailedHint: "Kiểm tra Claude Code đã được cài và có trong PATH.",

  /** The Stopped Card (SRS-FR-028, SRS-FR-194 to SRS-FR-196); `when` is a time of day, with the date when it was not today. */
  interrupted: (when: string | null) => (when ? `Bị ngắt · ${when}` : "Bị ngắt"),
  stoppedTitle: "Phiên này bị ngắt",
  stoppedReason: (when: string, code: number | null) =>
    `Claude Code thoát bất thường${code === null ? "" : ` (mã thoát ${code})`} lúc ${when}.`,
  conversationKept: "Nội dung phiên vẫn còn; mở lại để làm tiếp từ chỗ cũ.",
  reopen: "Mở lại",
  reopening: "Đang mở lại…",
  retry: "Thử lại",
  drop: "Bỏ",
  dropTitle: (title: string) => `Bỏ “${title}”?`,
  cannotReopen: "Không mở lại được",
  folderLost: "Không còn folder",
  conversationLost: "Không còn hội thoại",
  dropHint: "Bỏ phiên này để dọn danh sách.",

  viewSwitch: "Chế độ của ô",
  views: { chat: "Chat", term: "Term", shell: "Shell" },
  /** The Shell item of a hidden busy shell: the lead, then the command in the terminal font. */
  shellRunning: (command: string) => ["Shell ·", command] as const,
  shellFailed: "Không khởi động được shell",
  chatLog: "Hội thoại",
  chatUnreadable: "Không đọc được hội thoại, xem ở Term",
  toolRunning: "đang chạy…",
  /** The count parts of the Activity Bar (SRS-FR-152, SRS-FR-189). */
  activity: {
    shells: (n: number) => `${n} shell`,
    subagents: (n: number) => `${n} subagent`,
    monitors: (n: number) => `${n} monitor`,
    workflows: (n: number) => `${n} workflow`,
  },
  /** Chat turns, steps, answers and session images (SRS-FR-149, SRS-FR-216 to SRS-FR-219, SRS-FR-222). */
  chat: {
    /** The kinds of a group line, joined by ", " and capitalised by `groupSentence`. */
    groupKinds: {
      command: (n: number) => `chạy ${n} lệnh`,
      read: (n: number) => `đọc ${n} file`,
      edit: (n: number) => `sửa ${n} file`,
      search: (n: number) => `tìm ${n} lần`,
      web: (n: number) => `tra web ${n} lần`,
      agent: (n: number) => `gọi ${n} agent`,
      other: (n: number) => `dùng ${n} công cụ`,
    },
    errors: (n: number) => `${n} lỗi`,
    workedFor: (elapsed: string) => `Làm trong ${elapsed}`,
    thought: (seconds?: number) => (seconds === undefined ? "Đã nghĩ" : `Đã nghĩ ${seconds} giây`),
    emptyResult: "Không có chữ nào",
    markdownImage: (alt: string) => `[ảnh: ${alt}]`,
    copyCode: "Copy",
    copyAnswer: "Chép câu trả lời",
    copied: "Đã chép",
    copyFailed: "Không chép được",
    toTurnStart: "Về đầu lượt",
    toNewest: "Về tin mới nhất",
    imageLoading: "Đang tải ảnh",
    viewImage: (name: string) => `Xem ảnh ${name}`,
    /** The name of a result image whose call names no image file; `n` counts from 1. */
    imageNumber: (n: number) => `Ảnh ${n}`,
    imageTooLarge: "Ảnh quá 10 MB",
    imageGone: "Không còn ảnh này",
    imageFailed: "Không mở được ảnh",
    viewerClose: "Đóng",
    zoomOut: "Thu nhỏ",
    zoomIn: "Phóng to",
  },
  composerLabel: "Nhắn cho Claude",
  composerPlaceholder: "Nhắn cho Claude…",
  composerLockApproval: "Claude Code đang chờ duyệt",
  composerLockUnrecognized: "Không nhận ra màn hình Claude Code — gõ ở Term",
  composerLockEnded: "Phiên đã kết thúc",
  composerTooLong: "Prompt quá 64 KB",
  composerControlCharacter: "Prompt có ký tự điều khiển — xoá đi rồi gửi lại",
  attachments: "File đính kèm",
  attachTooLarge: (mb: number) => `File lớn hơn ${mb} MB`,
  removeAttachment: (name: string) => `Bỏ ${name}`,
  /** Opens the system file picker (SRS-FR-161). */
  attachFile: "Đính kèm file",
  /** Stops an attach in progress (SRS-FR-214). */
  cancelAttach: "Huỷ",
  cancelAttachOf: (name: string) => `Huỷ đính kèm ${name}`,
  /** Puts Claude Code's prompt suggestion in the Composer (SRS-FR-210). */
  takeSuggestion: "Lấy gợi ý (Tab)",
  /** Empties the Composer and drops its files (SRS-FR-212). */
  clearPrompt: "Xoá prompt",
  /** Adds the selected text of Claude's answer to the Composer as a quote (SRS-FR-211). */
  quoteSelection: "Trích vào prompt",
  quickPrompts: "Lệnh nhanh",
  nextSteps: "Bước tiếp theo",
  newQuickPrompt: "Lệnh nhanh mới",
  addQuickPrompt: "Thêm",
  editQuickPrompt: (text: string) => `Sửa ${text}`,
  removeQuickPrompt: (text: string) => `Xoá ${text}`,
  quickPromptField: "Sửa lệnh",
  saveQuickPrompt: "Lưu",
  edit: "Sửa",
  remove: "Xoá",
  noQuickPrompts: "Chưa có lệnh nhanh",
  quickPromptsSaveFailed: "Không lưu được lệnh nhanh",
  menuCommands: "Lệnh",
  menuFiles: (folder: string) => `File trong ${folder}`,
  tagSkill: "skill",
  tagCommand: "lệnh",
  tagPlugin: "plugin",
  send: "Gửi",
  stop: "Dừng",
  dismiss: "Đóng thông báo",
  allow: "Cho phép",
  deny: "Từ chối",
  permissionGroup: "Yêu cầu quyền",
  trustTitle: "Tin cậy folder này?",
  trustYes: "Tin cậy",
  trustNo: "Thoát",
  panelGroup: "Bảng của Claude Code",
  /** The command panel's keys and why one did not go (SRS-FR-221). */
  panelKeys: { up: "Cuộn lên", down: "Cuộn xuống", left: "Sang trái", right: "Sang phải", space: "Space", enter: "Enter", close: "Đóng" } satisfies Record<PanelKey, string>,
  panelChanged: "Bảng vừa đổi, bấm lại.",
  panelFailed: "Không gửi được phím.",
  requestChanged: "Yêu cầu đã đổi",
  /** The Approval Strip and the cards of a hook request (SRS-FR-163, SRS-FR-166, SRS-FR-167). */
  needsApproval: (n: number, tool: string) => `Cần duyệt #${n} · ${tool}`,
  questionNumber: (n: number) => `Câu hỏi #${n}`,
  skip: "Bỏ qua",
  approveAuto: "Duyệt · tự động",
  approveManual: "Duyệt · hỏi từng lần",
  feedback: "Góp ý",
  answerFailed: "Không gửi được câu trả lời, thử lại.",
  other: "Khác…",
  planFeedback: "Góp ý cho kế hoạch",
  planInTerm: "Xem kế hoạch ở Term",
  questionHeading: "Claude Code hỏi",
  planHeading: "Kế hoạch chờ duyệt",

  cancel: "Huỷ",
  close: "Đóng",
  stash: "Để dành",
  closeAndTrash: "Đóng và chuyển vào Thùng rác",
  closeAndMove: "Đóng và chuyển",
  moveToTrash: "Chuyển vào Thùng rác",
  closeTitle: (title: string) => `Đóng “${title}”?`,
  stashTitle: (title: string) => `Để dành “${title}”?`,
  trashTitle: (title: string) => `Chuyển “${title}” vào Thùng rác?`,
  closeAndTrashTitle: (title: string) => `Đóng “${title}” và chuyển vào Thùng rác?`,
  trashManyTitle: (n: number) => `Chuyển ${n} phiên vào Thùng rác?`,
  closeAndTrashManyTitle: (open: number, n: number) => `Đóng ${open} phiên đang mở và chuyển ${n} phiên vào Thùng rác?`,
  restoreHint: "Khôi phục được từ Thùng rác của hệ điều hành.",
  endsSession: "Phiên sẽ dừng và ô của nó sẽ đóng.",
  endsSessions: "Các phiên đó sẽ dừng và ô của chúng sẽ đóng.",
  sessionBusy: "Phiên vẫn đang chạy.",
  shellBusy: "Shell vẫn đang chạy một lệnh.",
  commandStops: "sẽ bị dừng.",
  shellCommandStops: "Lệnh trong shell sẽ bị dừng.",

  settings: "Cài đặt",
  /** The Sidebar toggle and the panel it shows (SRS-FR-225). */
  terminal: "Terminal",
  resizeTerminal: "Đổi chiều cao Terminal",
  settingsApplyLater: "Áp cho phiên mở sau khi đổi; ô đang mở giữ như cũ",
  permissionHeading: "Chế độ quyền",
  permissionModes: { default: "Thủ công", acceptEdits: "Tự sửa file", auto: "Auto" },
  permissionHints: {
    default: "Hỏi trước khi sửa file hay chạy lệnh · mặc định",
    acceptEdits: "Tự sửa file, vẫn hỏi trước khi chạy lệnh",
    auto: "Claude Code tự quyết",
  },
  codeMode: "Code Mode",
  codeModeHint: "Claude chạy nhiều công cụ trong một bước JavaScript",
  codeModeOffHint: "Tắt thì phiên từng chạy Code Mode không mở lại được",
  claudeCodeHeading: "Claude Code",
  claudeVersion: (version: string, pinned: boolean) => `Claude Code ${version} (${pinned ? "đã ghim" : "chưa test"})`,
  untestedVersion: (version: string) => `Claude Code ${version} chưa test`,
  cacheHeading: "Dọn bộ nhớ",
  cacheHint: "Xoá vĩnh viễn file tạm của app và Claude Code",
  clearCache: "Dọn",
  cacheGroups: {
    trash: "Thùng rác",
    prompt_files: "File đính kèm",
    claude_tmp: "Thư mục tạm",
    shell_snapshots: "Shell snapshot",
    todos: "Todo",
    file_history: "Lịch sử file",
  } satisfies Record<CacheGroup, string>,
  scanning: "Đang quét…",
  cacheWarning: "Xoá vĩnh viễn những mục đã chọn, không khôi phục được.",
  cacheItems: (n: number, size: string) => `${n} mục · ${size}`,
  cacheTotal: "Tổng",
  deleteForever: "Xoá vĩnh viễn",
  freed: (size: string) => `Đã giải phóng ${size}`,
  notCleared: (n: number) => `Không xoá được ${n} mục`,
  cacheFailed: "Chưa dọn được, thử lại.",
  cacheBusy: "Đang dọn, đợi một chút.",
  saveSettingFailed: "Không lưu được lựa chọn",
  loadSettingsFailed: "Không đọc được cài đặt",

  folderNotFound: "Không tìm thấy folder",
  closeOpenSessionsFirst: "Đóng các phiên đang mở của folder này trước",
  loadFoldersFailed: "Không tải được danh sách folder",
  addFolderFailed: "Không thêm được folder",
  removeFolderFailed: "Không bỏ được folder",
  openFailed: "Không mở được phiên",
  closeFailed: "Không đóng được phiên",
  deleteFailed: "Không xoá được phiên",
  deletedSome: (k: number, n: number) => `Đã xoá ${k}/${n} phiên`,

  accountCard: "Tài khoản Claude đang dùng",
  accountTitle: "Tài khoản Claude",
  usageTitle: "Hạn mức Claude",
  usageWindow: (window: UsageWindow) => (window === "five_hour" ? "5 giờ" : "Tuần"),
  usageNoData: "Chưa có số liệu",
  machineTitle: "Máy này",
  machineCpu: "CPU",
  machineMemory: "RAM",
  machineSsd: "SSD",
  /** The system disk: its drive letter on Windows. */
  machineDisk: (drive: string | null) => (drive ? `Ổ ${drive}` : "Ổ đĩa"),
  /** A value that cannot be read without administrator rights (SRS-FR-251). */
  machineUnknown: "chưa có",
  /** The load before a second reading gives one. */
  machineNoLoad: "—",
  machineDegrees: (celsius: number) => `${celsius}°C`,
  machineGb: (used: string, total: string) => `${used} / ${total} GB`,
  usageResetsAt: (when: string) => `Đặt lại lúc ${when}`,
  usageWarning: (window: UsageWindow, percent: number, when: string) =>
    `Đã dùng ${percent}% hạn mức ${labels.usageWindow(window).toLowerCase()} · đặt lại lúc ${when}`,
  defaultProfile: "Mặc định",
  profileLine: (name: string, ready: boolean) => `${name} · ${ready ? "sẵn sàng" : "chưa đăng nhập"}`,
  activeProfile: "Đang dùng",
  useProfile: (name: string) => `Dùng ${name}`,
  loginProfile: (name: string) => `Đăng nhập ${name}`,
  addProfile: "Thêm profile",
  addProfileFailed: (why: string) => `Không tạo được profile: ${why}`,
  chooseProfileFailed: (why: string) => `Không chọn được profile: ${why}`,
  loginFailed: (why: string) => `Không mở được đăng nhập: ${why}`,
  terminalBusy: (command: string | null) =>
    command ? `Terminal đang chạy ${command}, thoát ra rồi bấm lại` : "Terminal đang bận, thoát ra rồi bấm lại",
  profileShareFailed: (profile: string, why: string) => `Không mở được phiên trên ${profile}: chưa link được cấu hình (${why})`,
  profileShareFailedDetail: (profile: string, why: string) => `chưa link được cấu hình trên ${profile} (${why})`,
  copyExists: (profile: string) => `Không mở được: ${profile} đã có một bản khác của hội thoại này`,
  copyExistsDetail: (profile: string) => `${profile} đã có một bản khác của hội thoại này`,
  copyFailed: (profile: string, why: string) => `Không chép được hội thoại sang ${profile}: ${why}`,
};

/**
 * The text of a refusal from opening or reopening a session on a profile (SRS-FR-239, SRS-FR-240); null for any other
 * reason. "reopen" leaves out what the Stopped Card already says.
 */
export function profileRefusal(reason: unknown, form: "open" | "reopen" = "open"): string | null {
  if (typeof reason !== "string") return null;
  const [code, profile = "", ...rest] = reason.split(":");
  const why = rest.join(":");
  const open = form === "open";
  if (code === "profile_share_failed") return open ? labels.profileShareFailed(profile, why) : labels.profileShareFailedDetail(profile, why);
  if (code === "copy_exists") return open ? labels.copyExists(profile) : labels.copyExistsDetail(profile);
  if (code === "copy_failed") return labels.copyFailed(profile, why);
  return null;
}

/** A refusal from the profile commands or the login, as the words after the label. */
export function profileReason(reason: unknown): string {
  const text = typeof reason === "string" ? reason : reason instanceof Error ? reason.message : String(reason);
  if (text === "claude_missing") return labels.startFailedHint;
  if (text.startsWith("terminal_busy:")) return labels.terminalBusy(text.slice("terminal_busy:".length) || null);
  return text.startsWith("save_failed:") ? text.slice("save_failed:".length) : text;
}
