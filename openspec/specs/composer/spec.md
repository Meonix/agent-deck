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
When the user presses ↑ in an empty Composer, the system SHALL fill it with the previous prompt sent from that pane.

Traces: SRS-FR-158 ← BR-12 ← BO-05

#### Scenario: Recall the last prompt
- **GIVEN** "chạy lại test" was sent from pane 1 and pane 1's Composer is empty
- **WHEN** the user presses ↑ in pane 1's Composer
- **THEN** pane 1's Composer holds "chạy lại test"

#### Scenario: Other panes keep their own history
- **GIVEN** "chạy lại test" was sent from pane 2 only
- **WHEN** the user presses ↑ in pane 1's empty Composer
- **THEN** pane 1's Composer does not hold "chạy lại test"

#### Scenario: Older prompts
- **GIVEN** pane 1 sent "một" and then "hai"
- **WHEN** the user presses ↑ twice in its empty Composer
- **THEN** the Composer holds "một"

### Requirement: Command suggestions (SRS-FR-159)
When the user types "/" at the start of the Composer, the system SHALL suggest the built-in commands, the user's and the workspace's commands and skills, and the commands of enabled plugins, filtered by the text typed after "/".

Traces: SRS-FR-159 ← BR-12 ← BO-05

A command matches when its name, or the part of it after ":", starts with the typed text, ignoring case. The menu closes once the text holds a space or a line break after the command.

#### Scenario: Built-in command and user skill
- **GIVEN** a pane of `agent-deck` and a user skill `commit` in `~/.claude/skills`
- **WHEN** the user types "/com" in the empty Composer
- **THEN** a command menu shows `/compact` and `/commit`
- **AND** `/commit` is marked "skill"

#### Scenario: "/" not at the start
- **GIVEN** an empty Composer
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

"@" opens the menu at the start of the Composer or after a space or a line break. A path is hidden when any of its parts starts with ".". In a folder without git the folder is walked and only hidden files are left out.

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

#### Scenario: Close the menu
- **GIVEN** a menu is open
- **WHEN** the user presses Esc
- **THEN** the menu closes, the text is unchanged and nothing reaches the session
- **AND** ↑ and ↓ move the highlight only while a menu is open

### Requirement: Attach files (SRS-FR-161)
When the user pastes or drops files into the Composer, the system SHALL store each file as a Prompt File and insert its absolute path into the prompt.

Traces: SRS-FR-161 ← BR-12 ← BO-05

A Prompt File is a copy in the app's data folder, outside every repository. Paths are inserted at the caret, one after another, each followed by a space. Each attached file shows as a chip with its name and size; the chip's × takes its path out of the prompt.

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

