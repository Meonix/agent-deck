# composer Specification

## Purpose

The Composer of a pane: the input under the Chat view that sends prompts to the session only while Claude Code is waiting for one, stops a running turn, and recalls earlier prompts.
## Requirements
### Requirement: Send a prompt (SRS-FR-154)
When the user sends a prompt from the Composer while the session is Input Ready, the system SHALL deliver that prompt to the session as if it were typed and submitted in Term.

Traces: SRS-FR-154 ← BR-12 ← BO-05

Input Ready follows RULE-12 (design.md › Input Ready). Enter sends; Shift+Enter adds a line.

#### Scenario: Send between turns
- **GIVEN** a pane whose session is `Ready`, `Done` or `Background` and shows Claude Code's empty input box
- **WHEN** the user types "chạy lại test" in the Composer and presses Enter
- **THEN** the session receives "chạy lại test" as a submitted prompt, exactly as if typed in Term
- **AND** the session turns `Running` and the Composer is empty

#### Scenario: Multi-line Vietnamese prompt
- **GIVEN** the session is Input Ready
- **WHEN** the user types "sửa lỗi đăng nhập", presses Shift+Enter, types "rồi chạy test" and presses Enter
- **THEN** the session receives one prompt of two lines, "sửa lỗi đăng nhập" and "rồi chạy test"

#### Scenario: Long pasted prompt
- **GIVEN** the session is Input Ready
- **WHEN** the user pastes 60 KB of text into the Composer and presses Enter
- **THEN** the session receives the whole text as one submitted prompt

#### Scenario: Empty prompt is not sent
- **GIVEN** the session is Input Ready and the Composer holds only spaces
- **WHEN** the user presses Enter
- **THEN** nothing reaches the session

### Requirement: Lock the Composer (SRS-FR-155)
While the session of a pane is not Input Ready, the system SHALL disable sending from the Composer and show why.

Traces: SRS-FR-155 ← BR-12 ← BO-05

The user can still type in the Composer and in Term while it is locked. While the session is `Running`, `/btw` and `/usage` are the exception (SRS-FR-188).

#### Scenario: Waiting for approval
- **GIVEN** Claude Code shows its permission dialog in a pane
- **WHEN** the user looks at the Composer
- **THEN** the send button is disabled and the Composer reads "Claude Code đang chờ duyệt"

#### Scenario: Screen not recognised
- **GIVEN** the session's screen does not match Claude Code's known input box layout
- **WHEN** the user looks at the Composer
- **THEN** the send button is disabled and the Composer reads "Không nhận ra màn hình Claude Code — gõ ở Term"

#### Scenario: Text typed in Term
- **GIVEN** the user typed "hello" in Claude Code's input box in Term without submitting
- **WHEN** the user looks at the Composer
- **THEN** sending is disabled with "Không nhận ra màn hình Claude Code — gõ ở Term"

#### Scenario: Enter while locked
- **GIVEN** the Composer is locked and holds "chạy lại test"
- **WHEN** the user presses Enter
- **THEN** nothing reaches the session and the Composer still holds "chạy lại test"

#### Scenario: Session stopped
- **GIVEN** the session of a pane is on a Stopped Card
- **WHEN** the user looks at Chat
- **THEN** the card takes the place of the Composer, so nothing can be sent (SRS-FR-028)

#### Scenario: Running locks a normal prompt
- **GIVEN** the session is `Running` and Claude Code's input box is empty
- **WHEN** the user types "chạy lại test" in the Composer and presses Enter
- **THEN** nothing reaches the session and the Composer still holds "chạy lại test"

### Requirement: Never answer a dialog (SRS-FR-156)
If a Claude Code dialog is showing when a prompt is about to be delivered, then the system SHALL keep the prompt in the Composer and not deliver it.

Traces: SRS-FR-156 ← BR-12 ← BO-05

#### Scenario: Dialog appears just before delivery
- **GIVEN** the Composer shows the session as Input Ready and holds "1 thêm test"
- **AND** Claude Code shows its permission dialog before the screen check runs again
- **WHEN** the user presses Enter
- **THEN** no key reaches the session, the dialog is still waiting, and the Composer still holds "1 thêm test"

#### Scenario: Dialog appears between the text and Enter
- **GIVEN** the text of a prompt has reached Claude Code's input box
- **WHEN** a permission dialog shows before Enter is written
- **THEN** no Enter reaches the session and the Composer still holds the prompt

### Requirement: Stop a turn (SRS-FR-157)
While the session is `Running`, the system SHALL show a Stop button in the Composer that interrupts the current turn as Esc does in Term.

Traces: SRS-FR-157 ← BR-12 ← BO-05

#### Scenario: Stop a long command
- **GIVEN** the session is `Running` a long `npm test`
- **WHEN** the user presses Stop in the Composer
- **THEN** the session receives Esc and Claude Code interrupts the turn

#### Scenario: No Stop between turns
- **GIVEN** the session is `Done` or `Background`
- **WHEN** the user looks at the Composer
- **THEN** it shows the send button and no Stop button

#### Scenario: The stopped prompt comes back
- **GIVEN** the session is `Running` "sửa lỗi đăng nhập" and no output has come yet
- **WHEN** the user presses Stop and Claude Code puts the prompt back into its input box
- **THEN** the Composer holds "sửa lỗi đăng nhập", Claude Code's input box is empty and the session is no longer `Running`

#### Scenario: Esc typed in Term
- **GIVEN** the session is `Running` and no output has come yet
- **WHEN** the user presses Esc in Term and Claude Code shows its input box again
- **THEN** the session is no longer `Running`

### Requirement: Prompt history (SRS-FR-158)
When the user presses ↑ or ↓ in an empty Composer, the system SHALL step through the prompts of the session's conversation, newest first.

Traces: SRS-FR-158 ← BR-12 ← BO-05

The prompts are the user messages Chat shows for the session, read from its transcript, so they survive a relaunch. Blank prompts are left out and a prompt repeated right after itself counts once. ↑ starts at the newest; at the oldest it changes nothing. ↓ steps to the next newer one and past the newest empties the Composer. Any edit ends the walk. ↑ and ↓ walk only while no menu is open and the caret is on the first (↑) or last (↓) row.

#### Scenario: Recall after a relaunch
- **GIVEN** a session whose conversation has the prompts "một", "hai" and "ba", reopened after the app was relaunched, and an empty Composer
- **WHEN** the user presses ↑, ↑ and then ↓
- **THEN** the Composer holds "ba", then "hai", then "ba"

#### Scenario: Stop at the oldest
- **GIVEN** the same session
- **WHEN** the user presses ↑ four times
- **THEN** the Composer holds "một"

#### Scenario: Back past the newest
- **GIVEN** the Composer holds "ba" after one ↑
- **WHEN** the user presses ↓
- **THEN** the Composer is empty

#### Scenario: Repeated prompt kept once
- **GIVEN** a conversation whose prompts are "x", "x" and "y"
- **WHEN** the user presses ↑ twice in the empty Composer
- **THEN** the Composer holds "x", and a third ↑ leaves it at "x"

#### Scenario: Text in the Composer
- **GIVEN** the Composer holds "xin" the user typed
- **WHEN** the user presses ↑
- **THEN** the text is unchanged and the caret moves as it normally does

#### Scenario: Edit ends the walk
- **GIVEN** the Composer holds "hai" after two ↑
- **WHEN** the user types "!" and presses ↓ with the caret at the end
- **THEN** the Composer holds "hai!"

### Requirement: Command suggestions (SRS-FR-159)
When the user types "/" at the start of the Composer or of a word in it, the system SHALL suggest up to 8 commands whose name contains the typed text, names starting with it first, each with its description.

Traces: SRS-FR-159 ← BR-12 ← BO-05

The commands are the built-in commands, the user's and the workspace's commands and skills, and the commands of enabled plugins (the project's settings win). Matching ignores case; inside each group names are sorted. The menu opens on a "/" at the start of the text or after a space or a line break, and closes once a space or a line break follows the command.

#### Scenario: Name contains the text
- **GIVEN** commands `review` and `pr-review`
- **WHEN** the user types "/rev"
- **THEN** the menu shows `/review` first and `/pr-review` after it, each with its description

#### Scenario: No match
- **WHEN** the user types "/zzz"
- **THEN** no menu is shown

#### Scenario: At most 8
- **GIVEN** 20 commands whose name contains "dev"
- **WHEN** the user types "/dev"
- **THEN** the menu shows 8 rows

#### Scenario: Built-in command and user skill
- **GIVEN** a pane of `agent-deck` and a user skill `commit` in `~/.claude/skills`
- **WHEN** the user types "/com" in the empty Composer
- **THEN** a command menu shows `/commit` and `/compact`
- **AND** `/commit` is marked "skill"

#### Scenario: Command inside a sentence
- **GIVEN** a command `quick-explain`
- **WHEN** the user types "hãy giúp mình /quick-e"
- **THEN** the menu shows `/quick-explain`

#### Scenario: Slash inside a word
- **WHEN** the user types "sửa a/b"
- **THEN** no menu is shown

#### Scenario: Plugin command
- **GIVEN** the plugin `superpowers` is enabled and holds the skill `brainstorming`
- **WHEN** the user types "/brain"
- **THEN** the menu shows `/superpowers:brainstorming` marked "plugin"

#### Scenario: Disabled plugin
- **GIVEN** the plugin `superpowers` is installed but not enabled
- **WHEN** the user types "/brain"
- **THEN** the menu does not show `/superpowers:brainstorming`

#### Scenario: Workspace command
- **GIVEN** the workspace has `.claude/commands/opsx/apply.md`
- **WHEN** the user types "/opsx"
- **THEN** the menu shows `/opsx:apply` marked "lệnh"

#### Scenario: Choose a command
- **GIVEN** the command menu is open on "/comm" with `/commit` highlighted
- **WHEN** the user presses Enter
- **THEN** the Composer reads "/commit " and the menu closes
- **AND** nothing reaches the session

### Requirement: File suggestions (SRS-FR-160)
When the user types "@" in the Composer, the system SHALL suggest up to 8 files and folders of the session's workspace folder, excluding hidden and git-ignored files, filtered by the text typed after "@".

Traces: SRS-FR-160 ← BR-12 ← BO-05

"@" opens the menu at the start of the Composer or after a space or a line break. A path is hidden when any of its parts starts with ".". In a folder without git the folder is walked and only hidden files are left out. A chosen path that holds a space is written `@"path"`; a folder written that way closes the menu.

#### Scenario: File by name
- **GIVEN** a pane of `agent-deck`
- **WHEN** the user types "@App"
- **THEN** a file menu of at most 8 rows shows `src/App.tsx`

#### Scenario: Ignored and hidden files
- **GIVEN** a pane of `agent-deck`, where git ignores `node_modules` and `.env` is a hidden file
- **WHEN** the user types "@node_modules" or "@.env"
- **THEN** no row shows `node_modules` or `.env`

#### Scenario: Folder without git
- **GIVEN** a workspace folder that is not a git repository and holds `notes.md`, `docs/` and `.cache/`
- **WHEN** the user types "@"
- **THEN** the menu shows `notes.md` and `docs/` and no row under `.cache`

#### Scenario: Choose a file in a sentence
- **GIVEN** the Composer reads "Xem lại @src/comp" and the file menu highlights `src/components/PaneGrid.tsx`
- **WHEN** the user presses Tab
- **THEN** the Composer reads "Xem lại @src/components/PaneGrid.tsx " and the menu closes

#### Scenario: Choose a folder
- **GIVEN** the file menu highlights the folder `src/components/`
- **WHEN** the user presses Enter
- **THEN** the Composer reads "@src/components/" and the menu stays open on the files under it

#### Scenario: Path with a space
- **WHEN** the user chooses the file `docs/báo cáo.md`
- **THEN** the word becomes `@"docs/báo cáo.md" ` and the menu closes

#### Scenario: Folder with a space
- **WHEN** the user chooses the folder `docs/báo cáo/`
- **THEN** the word becomes `@"docs/báo cáo/" ` and the menu closes

#### Scenario: Close the menu
- **GIVEN** a menu is open
- **WHEN** the user presses Esc
- **THEN** the menu closes, the text is unchanged and nothing reaches the session
- **AND** ↑ and ↓ move the highlight only while a menu is open

### Requirement: Attach files (SRS-FR-161)
When the user chooses Đính kèm file, pastes or drops files into the Composer, the system SHALL store each file as a Prompt File and insert its absolute path into the prompt.

Traces: SRS-FR-161 ← BR-12 ← BO-05

A Prompt File is a copy in the app's data folder, outside every repository. Đính kèm file opens the system file picker for any type, several files allowed. Paths are inserted at the caret, one after another, each followed by a space. Each attached file shows as a chip with its name and size; the chip's × takes its path out of the prompt.

#### Scenario: Pick a file
- **GIVEN** an empty Composer
- **WHEN** the user chooses Đính kèm file and picks `log.txt`
- **THEN** a chip shows "log.txt" and the Composer holds the absolute path of its copy followed by a space

#### Scenario: Picker closed
- **WHEN** the user chooses Đính kèm file and closes the picker without a file
- **THEN** nothing is stored and the Composer is unchanged

#### Scenario: Paste a screenshot
- **GIVEN** an empty Composer
- **WHEN** the user pastes a screenshot `screenshot.png` of 214 KB
- **THEN** the image is stored as a Prompt File in the app's data folder
- **AND** the Composer reads the absolute path of that Prompt File followed by a space
- **AND** a chip shows "screenshot.png · 214 KB"

#### Scenario: Drop a file on a pane
- **GIVEN** two panes are open
- **WHEN** the user drops `log.txt` on pane 2's Composer
- **THEN** `log.txt` is copied as a Prompt File and its path is inserted in pane 2's Composer only
- **AND** the original `log.txt` is unchanged

#### Scenario: Claude Code reads the attached file
- **GIVEN** the Composer holds the path of a pasted image and the words "ảnh này có chữ gì?"
- **WHEN** the user sends the prompt while the session is Input Ready
- **THEN** Claude Code reads the image at that path and answers about it

#### Scenario: Insert at the caret
- **GIVEN** the Composer reads "xem lỗi trong " with the caret at the end
- **WHEN** the user pastes `a.png` and `b.png`
- **THEN** the Composer reads "xem lỗi trong <path of a.png> <path of b.png> "

#### Scenario: Remove an attachment
- **GIVEN** the Composer holds the path of `a.png` and the words "giải thích"
- **WHEN** the user presses × on the `a.png` chip
- **THEN** the path of `a.png` is no longer in the prompt and "giải thích" stays

#### Scenario: A dropped folder is skipped
- **GIVEN** an empty Composer
- **WHEN** the user drops the folder `docs/`
- **THEN** nothing is stored and the prompt is unchanged

### Requirement: Attachment size limit (SRS-FR-162)
If an attached file is larger than 50 MB, then the system SHALL reject that file and show "File lớn hơn 50 MB".

Traces: SRS-FR-162 ← BR-12 ← BO-05

50 MB is 50 × 1024 × 1024 bytes. The error chip stays until its × is pressed or the prompt is sent.

#### Scenario: Large file dropped with a small one
- **GIVEN** an empty Composer
- **WHEN** the user drops `demo.mov` of 120 MB together with `log.txt` of 2 KB
- **THEN** `demo.mov` is not stored and a chip reads "demo.mov · File lớn hơn 50 MB"
- **AND** `log.txt` is stored and its path is inserted in the prompt

#### Scenario: Large file pasted
- **GIVEN** an empty Composer
- **WHEN** the user pastes a 60 MB file
- **THEN** nothing is stored, the prompt is unchanged and a chip reads "<name> · File lớn hơn 50 MB"

### Requirement: Side commands while Running (SRS-FR-188)
While the session of a pane is `Running`, shows no Claude Code dialog and its input box is empty, the system SHALL let the user send a `/btw` or `/usage` command from the Composer.

Traces: SRS-FR-188 ← BR-12 ← BO-05

Enter sends as in SRS-FR-154; the Stop button stays (SRS-FR-157). `/btw` needs a question after it.

#### Scenario: Side question while a turn runs
- **GIVEN** the session is `Running` `npm test` and Claude Code's input box is empty
- **WHEN** the user types "/btw 2+2 bằng mấy" in the Composer and presses Enter
- **THEN** the session receives "/btw 2+2 bằng mấy" as a submitted line, exactly as if typed in Term
- **AND** the Composer is empty and the turn keeps running

#### Scenario: Usage while a turn runs
- **GIVEN** the session is `Running` and Claude Code's input box is empty
- **WHEN** the user types "/usage" and presses Enter
- **THEN** the session receives "/usage" as a submitted line

#### Scenario: Other commands stay locked
- **GIVEN** the session is `Running` and Claude Code's input box is empty
- **WHEN** the user types "/compact" or "/btw" with no question and presses Enter
- **THEN** nothing reaches the session and the Composer still holds the text

#### Scenario: Dialog while a turn runs
- **GIVEN** the session is `Running` and Claude Code shows its permission dialog
- **WHEN** the user types "/usage" and presses Enter
- **THEN** no key reaches the session and the Composer still holds "/usage"

#### Scenario: Text typed in Term while a turn runs
- **GIVEN** the session is `Running` and the user typed "hello" in Claude Code's input box in Term
- **WHEN** the user types "/usage" in the Composer and presses Enter
- **THEN** nothing reaches the session

### Requirement: Backend prompt gate (SRS-FR-203)
If a prompt reaches a session that is not Input Ready, then the system SHALL refuse it without writing it to the session.

Traces: SRS-FR-203 ← BR-12 ← BO-05

The backend reads the session's screen and hooks itself, under the same lock as the write; `/btw` and `/usage` while `Running` follow SRS-FR-188.

#### Scenario: Dialog open
- **GIVEN** Claude Code shows a permission dialog
- **WHEN** a prompt reaches the backend, from the Composer or any other caller
- **THEN** no character is written to the session and the Composer keeps the text

#### Scenario: Dialog announced but not drawn yet
- **GIVEN** a PermissionRequest hook arrived 1 second ago and the screen still shows the empty input box
- **WHEN** a prompt reaches the backend
- **THEN** it is refused and nothing is written

#### Scenario: Idle notification
- **GIVEN** a Notification hook of type `idle_prompt` arrived and the input box is empty
- **WHEN** "chạy lại test" is sent
- **THEN** the session receives it

#### Scenario: Text typed in Term
- **GIVEN** Claude Code's input box holds "hello" typed in Term
- **WHEN** a prompt reaches the backend
- **THEN** it is refused and "hello" stays in Claude Code's box

### Requirement: Prompt size and characters (SRS-FR-204)
If a prompt is longer than 65536 bytes or contains control characters other than line breaks and tabs, then the system SHALL refuse it and say why.

Traces: SRS-FR-204 ← BR-12 ← BO-05

#### Scenario: Too long
- **GIVEN** the session is Input Ready
- **WHEN** the user pastes 70 KB into the Composer and presses Enter
- **THEN** nothing reaches the session, the Composer keeps the text and reads "Prompt quá 64 KB"

#### Scenario: Control character
- **GIVEN** the session is Input Ready
- **WHEN** the user sends a prompt that holds an Esc character
- **THEN** nothing reaches the session, the Composer keeps the text and reads "Prompt có ký tự điều khiển — xoá đi rồi gửi lại"

#### Scenario: Lines and tabs
- **GIVEN** the session is Input Ready
- **WHEN** the user sends a prompt of 3 lines holding tabs
- **THEN** the session receives it as written

### Requirement: One interrupt at a time (SRS-FR-205)
While an interrupt of a session is in progress, the system SHALL refuse another interrupt of that session.

Traces: SRS-FR-205 ← BR-12 ← BO-05

#### Scenario: Stop pressed twice
- **GIVEN** the session is `Running`
- **WHEN** the user presses Stop twice quickly
- **THEN** the session receives one Esc

#### Scenario: Prompt during an interrupt
- **GIVEN** an interrupt of the session is in progress
- **WHEN** "/btw 2+2" is sent
- **THEN** nothing reaches the session and the Composer keeps it

### Requirement: Context ring (SRS-FR-220)
The system SHALL show the share of context used as a ring with its percentage in the Composer.

Traces: SRS-FR-220 ← BR-11 ← BO-05

A 16px ring with "N%" sits just before Stop and Send. The share comes from Claude Code's status line input. The ring is green under 50%, amber from 50% and red from 80%. It is hidden until Claude Code has reported a share, and after `/clear` until it reports again.

#### Scenario: Forty-two percent
- **GIVEN** Claude Code reported 42% of the context used
- **WHEN** the user looks at the Composer
- **THEN** a ring reads "42%" next to Send

#### Scenario: Nearly full
- **WHEN** Claude Code reports 85%
- **THEN** the ring reads "85%" in red

#### Scenario: Not reported yet
- **GIVEN** a new session before Claude Code reported any share
- **WHEN** the user looks at the Composer
- **THEN** no ring is shown

### Requirement: Take Claude's suggestion (SRS-FR-210)
When the user presses Tab in an empty Composer while Claude Code shows a prompt suggestion, the system SHALL put that suggestion in the Composer.

Traces: SRS-FR-210 ← BR-12 ← BO-05

The suggestion is the dim text after `❯` in Claude Code's otherwise empty one-row input box, read by the backend off its screen of the pane and sent on the pane channel when it changes. The `Try "…"` placeholder and dim text that starts with a number and a dot are no suggestion. While the Composer is empty it shows the suggestion as its placeholder with a Tab button; pressing the button or the Tab key fills the Composer, keeps the focus there and sends nothing. Typing hides it.

#### Scenario: Tab takes the suggestion
- **GIVEN** Claude Code shows the dim suggestion "run the tests" in its empty input box
- **WHEN** the user presses Tab in the empty Composer
- **THEN** the Composer holds "run the tests", the focus stays in it and nothing reaches the session

#### Scenario: Placeholder is no suggestion
- **GIVEN** Claude Code's empty input box shows the dim `Try "fix lint errors"`
- **WHEN** the user presses Tab in the empty Composer
- **THEN** the Composer stays empty and shows no Tab button

#### Scenario: Typed text is no suggestion
- **GIVEN** Claude Code's input box holds "hello" typed in Term
- **WHEN** the user looks at the Composer
- **THEN** no suggestion and no Tab button are shown

#### Scenario: Typing hides the suggestion
- **GIVEN** the empty Composer shows the suggestion "run the tests"
- **WHEN** the user types "a"
- **THEN** the Composer holds "a" and shows no Tab button

### Requirement: Quote a selection (SRS-FR-211)
When the user selects text in a Chat answer and chooses Trích, the system SHALL add the selection as a quote to the Composer without sending.

Traces: SRS-FR-211 ← BR-12 ← BO-05

The button "Trích vào prompt" shows above the Composer while the selection starts and ends inside one text block of Claude. Each selected line gets `> ` before it and an empty line follows; the quote goes after any text already in the Composer, on its own line, with the caret at the end.

#### Scenario: Quote into an empty Composer
- **GIVEN** "dùng junction" selected in an answer of Claude
- **WHEN** the user chooses Trích vào prompt
- **THEN** the Composer holds "> dùng junction" and an empty line with the caret on it, and nothing reaches the session

#### Scenario: Quote after typed text
- **GIVEN** the Composer holds "xem lại" and two lines of an answer are selected
- **WHEN** the user chooses Trích vào prompt
- **THEN** "xem lại" stays first and each selected line follows on its own line starting "> "

#### Scenario: Selection outside one answer
- **WHEN** text of a user prompt is selected, or a selection runs from one message into another
- **THEN** no Trích vào prompt button shows

### Requirement: Clear the Composer (SRS-FR-212)
When the user chooses Xoá prompt, the system SHALL empty the Composer and drop its attached files.

Traces: SRS-FR-212 ← BR-12 ← BO-05

The button Xoá prompt (✕) sits inside the field while the Composer holds text or a chip. Attaches still running are stopped. The focus stays in the Composer.

#### Scenario: Clear text and attachments
- **GIVEN** the Composer holds text and 2 attached files
- **WHEN** the user chooses Xoá prompt
- **THEN** the Composer is empty, no chip shows and the focus is in the Composer

#### Scenario: Empty Composer
- **GIVEN** an empty Composer with no chip
- **WHEN** the user looks at it
- **THEN** no Xoá prompt button shows

### Requirement: Highlight a known command (SRS-FR-213)
While the Composer text starts with a known /command, the system SHALL highlight that command.

Traces: SRS-FR-213 ← BR-12 ← BO-05

Known commands are those of "Command suggestions". The command counts when `/name` is followed by a space, a line break or the end of the text. Only that `/name` is highlighted.

#### Scenario: Known command
- **GIVEN** a session with the command `review`
- **WHEN** the user types "/review abc"
- **THEN** "/review" is highlighted and "abc" is not

#### Scenario: Unknown command
- **WHEN** the user types "/khongco"
- **THEN** nothing is highlighted

### Requirement: Attach progress (SRS-FR-214)
While a file is being attached, the system SHALL show its progress with Huỷ that stops it.

Traces: SRS-FR-214 ← BR-12 ← BO-05

The file's chip shows its name and the percent stored so far, with Huỷ. A stopped attach leaves no copy and inserts no path. The path goes into the prompt only once the whole file is stored.

#### Scenario: Progress shown
- **GIVEN** the user drops a 40 MB file
- **WHEN** 40% of it is stored
- **THEN** its chip reads the file name and "40%" with Huỷ

#### Scenario: Cancel
- **GIVEN** a 40 MB file being attached
- **WHEN** the user presses Huỷ on its chip
- **THEN** the chip is gone, no path was inserted and no copy is left in the app's data folder

### Requirement: Image names by content (SRS-FR-215)
When the user attaches an image, the system SHALL store it under a generated name with the extension of its actual image type.

Traces: SRS-FR-215 ← BR-12 ← BO-05

The type comes from the first bytes only: the PNG signature, `FF D8 FF` (jpg), `GIF87a` or `GIF89a` (gif), `RIFF` + 4 bytes + `WEBP` (webp). The name is 32 lowercase hex digits. Any other file keeps its own name. The chip shows the name the file came with.

#### Scenario: PNG named jpg
- **WHEN** the user pastes a PNG image named "a.jpg"
- **THEN** it is stored as `<32 hex digits>.png` and its chip reads "a.jpg"

#### Scenario: Not an image
- **WHEN** the user attaches a text file named "notes.png"
- **THEN** it is stored as `notes.png`

### Requirement: Expire Prompt Files (SRS-FR-253)
The system SHALL delete a Prompt File 7 days after it was saved unless an open pane still uses it.

Traces: SRS-FR-253 ← BR-12 ← BO-05

The check runs at launch and then every hour. A Prompt File counts as used while the pane whose Composer attached it is open. A file that cannot be deleted is left for the next check.

#### Scenario: Old file, no pane
- **GIVEN** a Prompt File saved 8 days ago that no open pane uses
- **WHEN** the app is launched
- **THEN** the Prompt File is deleted

#### Scenario: Old file of an open pane
- **GIVEN** a Prompt File saved 8 days ago by a pane that is still open
- **WHEN** the hourly check runs
- **THEN** the Prompt File is kept

#### Scenario: Young file
- **GIVEN** a Prompt File saved 6 days ago
- **WHEN** the app is launched
- **THEN** the Prompt File is kept

### Requirement: Keep drafts (SRS-FR-206)
The system SHALL keep the unsent Composer text of each session across closing its pane and relaunching the app, until it is sent or emptied.

Traces: SRS-FR-206 ← BR-12 ← BO-05

The draft is keyed by the session's conversation id. A prompt the backend refuses stays as the draft. At launch, a draft whose session is in neither the Session Book nor its workspace's history is deleted; a workspace whose history cannot be read, or holds a transcript that cannot be read, keeps its drafts.

#### Scenario: Draft survives a relaunch
- **GIVEN** the user typed "gõ dở" in a session's Composer without sending
- **WHEN** the app is relaunched and the session's pane opens again
- **THEN** the Composer holds "gõ dở"

#### Scenario: Draft survives closing the pane
- **GIVEN** the user typed "gõ dở" in a session's Composer without sending
- **WHEN** the pane is closed and the session is opened again from the history
- **THEN** the Composer holds "gõ dở"

#### Scenario: Refused prompt stays
- **GIVEN** the Composer holds a prompt
- **WHEN** the user sends it and the backend refuses it
- **THEN** the Composer still holds the prompt and it is still kept for the session

#### Scenario: Sent prompt is not kept
- **GIVEN** the Composer holds "chạy test"
- **WHEN** the prompt reaches the session
- **THEN** the Composer is empty and no draft is kept for the session

#### Scenario: Emptied draft is not kept
- **GIVEN** a session with a kept draft
- **WHEN** the user deletes all its text
- **THEN** no draft is kept for the session

#### Scenario: Draft of a gone session
- **GIVEN** a kept draft of a session that is not in the Session Book and not in its workspace's history
- **WHEN** the app launches
- **THEN** the draft is deleted

#### Scenario: History cannot be read
- **GIVEN** a kept draft of a session whose workspace's history cannot be read at launch
- **WHEN** the app launches
- **THEN** the draft is kept

### Requirement: Quick Prompt chips (SRS-FR-207)
While a pane shows Chat, the system SHALL show the Quick Prompts as chips above the Composer that fill the Composer without sending when chosen.

Traces: SRS-FR-207 ← BR-12 ← BO-05

The chips sit in one row that scrolls sideways, in the saved order. A chosen chip's text goes in the Composer as a step does (SRS-FR-209): alone in an empty Composer, else on a new line after the draft; the Composer keeps the focus with the caret at the end. With no Quick Prompts the row is not shown.

#### Scenario: Chip fills the Composer
- **GIVEN** a pane showing Chat with an empty Composer and the Quick Prompt "Chạy test"
- **WHEN** the user presses the chip "Chạy test"
- **THEN** the Composer holds "Chạy test" and nothing is sent

#### Scenario: Chip after a draft
- **GIVEN** the Composer holds "xem"
- **WHEN** the user presses the chip "Chạy test"
- **THEN** the Composer holds "xem" and "Chạy test" on the next line

#### Scenario: No Quick Prompts
- **GIVEN** no Quick Prompt is saved
- **WHEN** a pane shows Chat
- **THEN** no chip row is shown

