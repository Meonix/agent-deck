# chat-view Specification

## Purpose

The Chat view of a pane: the session's conversation read from its transcript and shown as messages, kept up to date, and the Activity Bar of what a running session is doing.
## Requirements
### Requirement: Chat messages (SRS-FR-149)
While a pane shows Chat, the system SHALL show the conversation of its session as messages: user prompts, Claude Code replies rendered as GitHub-flavoured markdown, thinking with its duration, and tool calls grouped per SRS-FR-216.

Traces: SRS-FR-149 ← BR-11 ← BO-05

The conversation is read from the session's transcript and never written (SRS-NFR-005). Markdown follows GitHub: tables, lists, code blocks with their language; raw HTML is dropped, a markdown image shows as "[ảnh: <alt>]" and nothing is loaded from outside, and a link is text with its address on hover. A code block has a "Copy" button that puts the code on the clipboard and reads "Đã chép" for 2 seconds, or "Không chép được". A prompt that starts with /<command> shows that command as a chip, then the rest of the prompt. Thinking shows as "Đã nghĩ N giây" (at least 1), or "Đã nghĩ" when the transcript gives no duration. Only the rows in view are drawn, so a long conversation stays fast.

#### Scenario: Markdown table and code
- **GIVEN** a reply holding a markdown table and a `ts` code block
- **WHEN** the pane shows Chat
- **THEN** the table is shown as a table and the code block shows its code with a "Copy" button
- **AND** choosing "Copy" puts the code on the clipboard and the button reads "Đã chép"

#### Scenario: Plain text stays plain
- **WHEN** a reply is plain text with line breaks
- **THEN** Chat shows it with its line breaks and no added formatting

#### Scenario: Command chip
- **WHEN** the user sent "/review src/login.ts"
- **THEN** the prompt shows a chip "/review" followed by "src/login.ts"

#### Scenario: Thinking with its duration
- **GIVEN** a thinking block that took 2.4 seconds before a reply
- **WHEN** the pane shows Chat
- **THEN** Chat shows "Đã nghĩ 2 giây" before the reply and not the thinking text

#### Scenario: Meta records are not shown
- **GIVEN** the transcript holds a meta user record next to the prompt and the reply
- **WHEN** the pane shows Chat
- **THEN** only the prompt and the reply are shown

#### Scenario: Loading
- **GIVEN** a session with a long transcript
- **WHEN** the user chooses Chat before the transcript has been read
- **THEN** Chat shows the skeleton bars of `design.html` › `#loading` and no "Đang tải" text

#### Scenario: Subagent records are not shown
- **GIVEN** a subagent of the session wrote its own prompts and replies
- **WHEN** the pane shows Chat
- **THEN** Chat shows the call that started the subagent and none of the subagent's own messages

#### Scenario: New session without a conversation
- **GIVEN** a pane opened a new session and no prompt has been sent
- **WHEN** the user chooses Chat
- **THEN** the Chat body is empty and shows no error

#### Scenario: Chat does not stop the session
- **GIVEN** a pane whose session is `Running`
- **WHEN** the user switches the pane to Chat
- **THEN** the session is still `Running` and its process has not been stopped or restarted

### Requirement: Chat update latency (SRS-FR-150)
When the session writes a new conversation entry, the system SHALL show it in Chat within 1 second.

Traces: SRS-FR-150 ← BR-11 ← BO-05

#### Scenario: Reply shows within a second
- **GIVEN** a pane shows Chat
- **WHEN** Claude Code appends a reply to the transcript at 14:02:00
- **THEN** Chat shows the reply before 14:02:01

#### Scenario: Twenty entries in a row
- **GIVEN** a pane shows Chat
- **WHEN** 20 entries are appended to the transcript one after another
- **THEN** each entry is shown in Chat no later than 1 second after it was written

#### Scenario: Entries written while Chat is hidden
- **GIVEN** a pane shows Term and its session writes three new entries
- **WHEN** the user chooses Chat
- **THEN** Chat shows the three entries at once

### Requirement: Follow a cleared conversation (SRS-FR-151)
When the session of a pane moves to a new conversation, the system SHALL show the new conversation in Chat.

Traces: SRS-FR-151 ← BR-11 ← BO-05

#### Scenario: After /clear
- **GIVEN** a pane shows Chat with an earlier conversation
- **WHEN** the user runs `/clear` in Term and then sends "viết test cho login"
- **THEN** Chat shows only the new conversation, starting with "viết test cho login"

#### Scenario: Old conversation is not shown again
- **GIVEN** the pane's session moved to a new conversation
- **WHEN** the old conversation's transcript is written again
- **THEN** Chat still shows only the new conversation

### Requirement: Activity Bar (SRS-FR-152)
While a session is `Running`, the system SHALL show in the Activity Bar the oldest running tool with its elapsed seconds and the number of other running tools, one row per running subagent, and the number of background shells, monitors and workflows.

Traces: SRS-FR-152 ← BR-11 ← BO-05

The strip at the bottom of the Chat view. The tool line reads "<tool> <argument> · <seconds>s · +<others>"; the seconds count up while it runs, and "+<others>" is left out when it runs alone. A subagent row reads "<type> <description> · <time>" with the time as in SRS-FR-217; the description comes from the main thread's Agent call of that type, and is left out when there is none. A count of 0 is left out. The share of context is in the Context Ring (SRS-FR-220), not here. Counting rules for background tasks are in design.md › Activity state.

#### Scenario: Oldest tool with others running
- **GIVEN** a `Running` session runs Bash `npm test` started 12 seconds ago and two Read calls started later
- **WHEN** the user looks at the Activity Bar
- **THEN** its tool line reads "Bash npm test · 12s · +2"

#### Scenario: One tool and background work
- **GIVEN** a `Running` session runs Read `src/login.ts` started 3 seconds ago, with 1 background shell, 1 monitor and 1 workflow
- **WHEN** the user looks at the Activity Bar
- **THEN** it reads "Read src/login.ts · 3s" and "1 shell · 1 monitor · 1 workflow"
- **AND** it shows no share of context

#### Scenario: No tool running
- **GIVEN** a `Running` session with no tool running
- **WHEN** the user looks at the Activity Bar
- **THEN** it shows no tool line and no seconds

#### Scenario: Subagent rows
- **GIVEN** a `Running` session whose main thread called Agent with type "Explore" and description "Tìm chỗ gọi login", and that subagent started 1 minute 5 seconds ago
- **WHEN** the user looks at the Activity Bar
- **THEN** it shows a row "Explore Tìm chỗ gọi login · 1m 5s"
- **AND** the row goes when the subagent stops

#### Scenario: A background shell is stopped
- **GIVEN** the Activity Bar shows "1 shell" for the background shell `npm run dev`
- **WHEN** Claude Code stops that shell with a tool call, or reports it no longer running when its turn ends
- **THEN** the Activity Bar shows no shell count

#### Scenario: Not Running
- **GIVEN** a pane shows Chat and its session is `Ready` or `Done`
- **WHEN** the user looks at the bottom of the Chat view
- **THEN** no Activity Bar is shown

#### Scenario: A monitor ends
- **GIVEN** the Activity Bar shows "1 monitor"
- **WHEN** Claude Code reports the monitor no longer running when its turn ends
- **THEN** the Activity Bar shows no monitor count

### Requirement: Unreadable conversation (SRS-FR-153)
If the conversation of a session cannot be read, then the system SHALL show "Không đọc được hội thoại, xem ở Term" in Chat.

Traces: SRS-FR-153 ← BR-11 ← BO-05

The conversation cannot be read when its transcript file exists but cannot be opened or read, or when it holds user or assistant records and none of them has a shape the app recognizes (Claude Code changed its format). A single damaged line among readable ones is skipped.

#### Scenario: Unrecognized format
- **GIVEN** a session whose transcript holds only user and assistant records in a shape the app does not recognize
- **WHEN** the user chooses Chat in its pane
- **THEN** Chat shows "Không đọc được hội thoại, xem ở Term"
- **AND** choosing Term shows the session terminal, which still takes input

#### Scenario: File cannot be read
- **GIVEN** the session's transcript file exists but reading it fails
- **WHEN** the pane shows Chat
- **THEN** Chat shows "Không đọc được hội thoại, xem ở Term"

#### Scenario: One damaged line
- **GIVEN** a transcript with a prompt, a line that is not valid JSON, and a reply
- **WHEN** the pane shows Chat
- **THEN** Chat shows the prompt and the reply and no error

### Requirement: Activity Bar while Background (SRS-FR-189)
While a session is `Background`, the system SHALL show the Activity Bar with the counts of background shells, subagents, monitors and workflows.

Traces: SRS-FR-189 ← BR-11 ← BO-05

No tool line and no subagent rows are shown, only the counts, and the dot is the busy dot. A task that ends by itself starts a new turn, so the counts refresh when that turn ends (SRS A-17).

#### Scenario: A background shell outlives the turn
- **GIVEN** a pane shows Chat and `npm run dev` runs as a background shell
- **WHEN** the turn ends with the shell still running
- **THEN** the Activity Bar reads "1 shell" with no tool line

#### Scenario: Only a monitor is left
- **GIVEN** a `Running` session whose only background task is one monitor
- **WHEN** the turn ends
- **THEN** the Activity Bar reads "1 monitor"

#### Scenario: The last background task ends
- **GIVEN** a session is `Background` and the Activity Bar shows "1 shell"
- **WHEN** Claude Code reports no background task running when its next turn ends
- **THEN** no Activity Bar is shown

#### Scenario: Waiting for approval, interrupted or ended
- **GIVEN** a background shell is still running
- **WHEN** the session is `Needs Approval`, `Interrupted` or `Ended`
- **THEN** no Activity Bar is shown

### Requirement: Group the steps of a reply (SRS-FR-216)
The system SHALL show the consecutive tool calls, results and thinking between two texts of Claude as one closed group that counts the calls by kind.

Traces: SRS-FR-216 ← BR-11 ← BO-05

Kinds, in the order first used, joined by ", " with the first letter capitalised: Bash "chạy N lệnh"; Read "đọc N file" (distinct files); Edit, MultiEdit, Write, NotebookEdit "sửa N file" (distinct files); Grep, Glob "tìm N lần"; WebSearch, WebFetch "tra web N lần"; Agent, Task "gọi N agent"; any other tool "dùng N công cụ". A group with failed calls adds "N lỗi". A group with one call shows that call's own line instead. Opening a call shows its result ("Không có chữ nào" when empty); a call still running shows a spinner.

#### Scenario: Three commands and two files
- **GIVEN** between two texts Claude ran Bash three times, then Read `a.ts`, `b.ts` and `a.ts`
- **WHEN** the pane shows Chat
- **THEN** one closed line reads "Chạy 3 lệnh, đọc 2 file"
- **AND** opening it lists the six calls, each of which opens to its result

#### Scenario: A single call
- **GIVEN** between two texts Claude ran only Read `src/login.ts`
- **WHEN** the pane shows Chat
- **THEN** Chat shows the line "Read src/login.ts" and no group line

#### Scenario: A failed call
- **GIVEN** a group of 2 Bash calls, one of which failed
- **WHEN** the pane shows Chat
- **THEN** the group line reads "Chạy 2 lệnh" and "1 lỗi"

### Requirement: Fold a finished turn (SRS-FR-217)
When a turn finishes, the system SHALL fold its steps into one line "Làm trong <thời gian>" above its final answer.

Traces: SRS-FR-217 ← BR-11 ← BO-05

A turn starts at a prompt and finishes when Claude Code records its end or the next prompt arrives. The final answer is the text after the turn's last step. The time is the duration Claude Code recorded, else the time from the prompt to the answer; it reads "<s>s" under a minute and "<m>m <s>s" from a minute on. A turn with no tool call, no answer, or no known time is not folded. A turn that finishes while the user is scrolled up stays open until they are back at the end. Opening the line shows the steps.

#### Scenario: Two minutes ten
- **GIVEN** a turn that read two files and answered, and Claude Code recorded it took 130 seconds
- **WHEN** the turn finishes
- **THEN** Chat shows the prompt, the line "Làm trong 2m 10s" and then the answer
- **AND** opening the line shows the steps

#### Scenario: Still running
- **GIVEN** a turn whose steps are still running
- **WHEN** the pane shows Chat
- **THEN** its steps are shown and not folded

### Requirement: Answer tools (SRS-FR-218)
The system SHALL show on each final answer a copy button, its time and a button that scrolls to the start of that turn.

Traces: SRS-FR-218 ← BR-11 ← BO-05

Under the answer of a finished turn: "Chép câu trả lời" copies the answer as markdown (its texts joined by a blank line), then shows "Đã chép" or "Không chép được"; the time is the answer's local time "HH:MM"; "Về đầu lượt" scrolls the list so the turn's prompt is at the top.

#### Scenario: Copy an answer
- **GIVEN** a finished turn whose answer is "**Xong.** Đã sửa `login.ts`."
- **WHEN** the user chooses "Chép câu trả lời"
- **THEN** the clipboard holds "**Xong.** Đã sửa `login.ts`."

#### Scenario: Back to the start of the turn
- **GIVEN** a long finished turn whose prompt is out of view
- **WHEN** the user chooses "Về đầu lượt" under its answer
- **THEN** the prompt of that turn is at the top of the list

### Requirement: Back to the newest message (SRS-FR-219)
While the Chat list is not scrolled to its end, the system SHALL show a button that scrolls to the newest message.

Traces: SRS-FR-219 ← BR-11 ← BO-05

"Về tin mới nhất" sits at the bottom right of the list. The list counts as at its end within 24px. At the end it follows new entries; scrolled up it stays where it is.

#### Scenario: Scrolled up
- **GIVEN** a pane shows Chat scrolled up from the end
- **WHEN** the user chooses "Về tin mới nhất"
- **THEN** the newest message is in view and the button is gone

#### Scenario: At the end
- **WHEN** the Chat list is at its end
- **THEN** no "Về tin mới nhất" button is shown

### Requirement: Session images (SRS-FR-222)
When the user opens a tool call whose result has images, the system SHALL show those images from the transcript with full-screen zoom.

Traces: SRS-FR-222 ← BR-11 ← BO-05

Images load only when the call is opened, from the session's transcript. While loading the place shows "Đang tải ảnh". An image over 10 MB shows "Ảnh quá 10 MB"; one no longer in the transcript shows "Không còn ảnh này"; one that cannot be shown says "Không mở được ảnh". Choosing an image ("Xem ảnh <name>") opens it full screen with "Đóng", "Thu nhỏ" and "Phóng to"; the wheel zooms, dragging moves a zoomed image, and Esc closes.

#### Scenario: Read a PNG
- **GIVEN** Claude Code read `shot.png` and its result holds the image
- **WHEN** the user opens that Read call
- **THEN** the image is shown
- **AND** choosing it shows it full screen, and Esc closes the full-screen view

#### Scenario: Too large
- **GIVEN** a result image of 12 MB
- **WHEN** the user opens that call
- **THEN** its place shows "Ảnh quá 10 MB"

### Requirement: Command panels in Chat (SRS-FR-221)
While Claude Code shows a command panel with an "Esc to …" hint, the system SHALL show that panel in Chat with the keys ↑ ↓ ← → Space Enter and Đóng.

Traces: SRS-FR-221 ← BR-12 ← BO-05

A command panel is drawn over or in place of the input bar, every row indented at least two spaces, its last rows holding "Esc to " in any case. A permission, question or plan box is not a panel. The panel shows also while a turn runs. Only the keys the panel takes are shown: ↑ ↓ for a list or a hint naming them, ← → for tabs or a hint naming them, Space and Enter when the hint or a list offers them; Đóng always. Each key is checked against the screen before it is written; Enter and Space carry the panel text the user saw.

#### Scenario: Pick a model
- **GIVEN** the user typed `/model` in Term and Claude Code shows its model list
- **WHEN** the user opens Chat
- **THEN** the list shows with ↑, ↓, Enter and Đóng
- **WHEN** the user presses ↓ then Enter
- **THEN** the session receives `ESC [ B` then `\r` and the panel leaves Chat when it leaves the screen

#### Scenario: Panel while a turn runs
- **GIVEN** the session is `Running` and the user sent `/btw 2+2 bằng mấy`
- **WHEN** Claude Code draws the answer panel above the live input bar
- **THEN** Chat shows the panel
- **WHEN** the user presses Đóng
- **THEN** the session receives one Esc and the turn goes on

#### Scenario: The panel changed
- **GIVEN** Chat shows panel A
- **WHEN** the screen shows panel B and the user presses Enter on A
- **THEN** nothing is written and "Bảng vừa đổi, bấm lại." shows

#### Scenario: Double Enter
- **WHEN** the user presses Enter twice on the same panel before the first one changes the screen
- **THEN** one `\r` is written and the second press shows "Bảng vừa đổi, bấm lại."

#### Scenario: No panel any more
- **WHEN** the user presses a key after the panel left the screen
- **THEN** nothing is written and the card goes

#### Scenario: A dialog is not a panel
- **GIVEN** Claude Code shows a permission box ending in "Esc to cancel"
- **THEN** Chat shows no panel card

#### Scenario: Key while a request waits
- **GIVEN** a panel shows and a permission request waits on the Approval Strip
- **WHEN** the user presses Enter on the panel
- **THEN** nothing is written and "Bảng vừa đổi, bấm lại." shows

#### Scenario: Scroll a long panel
- **GIVEN** a panel taller than the card that takes no ↑ ↓
- **WHEN** the user presses ↓
- **THEN** the card scrolls and nothing is written

### Requirement: Next-step buttons (SRS-FR-209)
When the final answer of the last finished turn lists steps marked ★ or ○ under a "Recommend" or "Tiếp theo" label and no request is open, the system SHALL show one button per step under that turn.

Traces: SRS-FR-209 ← BR-12 ← BO-05

The label is "Recommend" or "Tiếp theo", plain or in bold, followed by at least two spaces; the steps are the ★/○ lines on it and indented below it, a following deeper-indented line joining the step above. When the answer has several such labels, the last one holding steps counts. A step starting with "Dừng —" gets no button. The buttons show under the newest turn only while it is finished, the session is not Running and no approval, question or plan request is open. Pressing a button adds the step to the Composer on a new line (alone when the Composer is empty), without sending, and gives the Composer the focus.

#### Scenario: Buttons for the steps
- **GIVEN** the newest finished answer ends with "Recommend   ★ /dev-update add-chat-view" and the line "○ /commit" indented under it
- **WHEN** Chat shows the turn
- **THEN** two buttons "/dev-update add-chat-view" and "/commit" show under it, the first marked ★

#### Scenario: Step goes into the Composer
- **GIVEN** those buttons and the Composer holds "xem"
- **WHEN** the user presses "/dev-update add-chat-view"
- **THEN** the Composer holds "xem" and "/dev-update add-chat-view" on the next line, and nothing is sent

#### Scenario: Stop step
- **GIVEN** the newest finished answer has "Tiếp theo   ★ Dừng — chờ duyệt"
- **WHEN** Chat shows the turn
- **THEN** no step button is shown

#### Scenario: Request open
- **GIVEN** the newest finished answer lists steps and an approval request is open
- **WHEN** Chat shows the turn
- **THEN** no step button is shown

#### Scenario: Older turn
- **GIVEN** an older turn's answer lists steps and a newer turn is running
- **WHEN** Chat shows the conversation
- **THEN** no step button is shown

