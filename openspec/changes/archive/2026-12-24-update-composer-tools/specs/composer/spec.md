## MODIFIED Requirements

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

## ADDED Requirements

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
