# Command reference

Run `./ugsot --help` for the command list. Each command operates on the current
Student screen unless its description specifies a file or a different app.

| Inspection | Output |
| --- | --- |
| `focus` | Activate Student, print window geometry and the header |
| `header` | Page markers, question totals, radio count and node count |
| `read`, `quiz`, `desc` | Static text in document order |
| `question [--json]` | Read the current practice question, choice labels, selection states and diagram descriptions from foreground Student. Requires the Rust build. |
| `brief [--json] [--problem]` | Text, items, controls and radio states from one snapshot. Problem mode trims a recognized web description only when both boundaries are present. |
| `options`, `radios`, `strip` | Answer controls with labels or selected values, or item status in strip order |
| `list [text]`, `find <text>`, `dump [limit]` | Indexed pressable matches, all matching nodes, or the raw tree |
| `editor`, `state` | First accessible text area, or the local session file with an empty object as default |
| `shot [path]` | Capture the foreground Student window bounds to an image |
| `exam status [--json]` | Report whether upGrad SOT Exam is closed, foreground, background or unavailable. The check reads application status only. |

## Question output

The reader recognizes a numbered question, a choice instruction with controls,
or a web problem with autosave and preview markers. It exits with a nonzero
status if the context is missing. The existing `brief` output is unchanged.

| JSON field | Meaning |
| --- | --- |
| `heading`, `instruction`, `stem` | Question heading, choice instruction when present and exposed text before the first answer control |
| `choices` | Ordered controls with `kind` (`radio` or `checkbox`), `label` and `selected`. The state is `true`, `false` or `null` for unknown or mixed. |
| `diagrams` | Text alternatives and captions in document order, up to 320 characters each. An exposed image without a useful label becomes `null`. |
| `review` | Checks for missing text, missing controls, incomplete labels and missing or shortened descriptions |

The reader preserves repeated labels. If Student exposes only flat text, the
text stays in the stem and `no_choice_controls` signals missing control data.
An empty `review` cannot guarantee completeness. Content absent from the
accessibility tree, including a diagram rendered only as pixels, may go
undetected. No screenshot or OCR fallback runs for this command.

## Student actions

| Action | Behavior |
| --- | --- |
| `nav <text>`, `back` | Navigate with a page-change check, or use Back |
| `open-todo "Course name"` | Check each exact target from My Courses through Assessments to the current To do badge. Stops on ambiguity or an open attempt. |
| `press <text>`, `click <text>` | Select the first substring match |
| `pressn <n> <text>`, `clickn <n> <text>` | Use a one-based position from the matching list |
| `pressexact <text>` | Match a complete label with nonbreaking spaces normalized |
| `scroll [lines]` | Scroll at the window center. Negative values scroll down. Default is -10. |
| `start` | Select the first Start or Continue control on Homework. OCR is available when the app exposes only pixels. |
| `goto <n>`, `gotoname <text>`, `next`, `prev` | Navigate within an attempt |
| `pick <n>` | Select a one-based radio option. The attempt tab is excluded. Check the selected value with `radios`. |
| `code <file>`, `webinline <html>`, `web <html> <css>` | Focus a Student editor and paste validated files. Check the intended editor and preview after pasting. |
| `webpaste --check`, `webpaste <file>` | Check the focused web editor or replace its editable contents via the clipboard |
| `run`, `submitcode`, `results` | Press Run or Submit for the current item, or open Results and read the changed pane |
| `finish`, `confirm` | Open the finish prompt, then confirm an identified dialog. Finishing can lock the attempt. |

For repeated labels, inspect `list` before selecting a target. A missing or
collapsed accessibility tree gives an incomplete view of the page. Restore the
Student window from the Dock and check `header` before continuing. A score
requires confirmation from the result screen.

`UGSOT_PID` can disambiguate Student instances. The executable must match the
Student application. The Exam status check is independent of this setting.
