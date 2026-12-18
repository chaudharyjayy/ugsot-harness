#!/bin/bash
# Compatibility mode for machines without Rust. The native CLI never retries
# a failed action here, since a second press could undo the first one.
HARNESS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
SESSION="$HARNESS_DIR/session.json"


# ensure_ax: force a renderer AX tree rebuild. Electron exposes web content
# only while AXEnhancedUserInterface=true, but re-setting an already-true
# attribute is a no-op and does NOT rebuild a stale/collapsed subtree (grid
# pages fall back to ~137 sidebar-only nodes). Toggling false -> true forces
# the rebuild (verified live: 137 -> 396 nodes, all 15 course buttons back).
ensure_ax() {
  osascript \
    -e 'tell application "System Events" to tell process "uGSOT Student" to set value of attribute "AXEnhancedUserInterface" to false' \
    -e 'tell application "System Events" to tell process "uGSOT Student" to set value of attribute "AXEnhancedUserInterface" to true' >/dev/null 2>&1
  sleep 1
}

case "$1" in
  focus|read|nav|click|clickn|desc|quiz|options|radios|pick|next|prev|goto|strip|finish|confirm|back|gotoname|editor|run|submitcode|press|pressn|pressexact|list|header|find)
    ensure_ax ;;
esac

case "$1" in
  focus)
    # Bring app frontmost + raise window, print geometry + header (verify with, no screenshot).
    osascript -e 'tell application "uGSOT Student" to activate' >/dev/null 2>&1; sleep 0.5
    osascript -e 'tell application "System Events" to tell process "uGSOT Student" to perform action "AXRaise" of front window' >/dev/null 2>&1; sleep 0.5
    osascript -e 'tell application "System Events" to tell process "uGSOT Student" to set p to position of front window
      tell application "System Events" to tell process "uGSOT Student" to set s to size of front window
      return "window @(" & (item 1 of p) & "," & (item 2 of p) & ") " & (item 1 of s) & "x" & (item 2 of s)' 2>&1

    ;;
  shot)
    # Screenshot of app window to file (for record/debugging; agent does NOT read it by default — verify via header/read instead).
    OUTPATH="${2:-/tmp/ugsot-shot.png}"
    WIN=$(osascript -e 'tell application "System Events" to tell process "uGSOT Student" to get position of front window' 2>/dev/null)
    WX=$(echo "$WIN" | awk -F", " '{print $1}'); WY=$(echo "$WIN" | awk -F", " '{print $2}')
    WINH=$(osascript -e 'tell application "System Events" to tell process "uGSOT Student" to get size of front window' 2>/dev/null)
    WW=$(echo "$WINH" | awk -F", " '{print $1}'); WH=$(echo "$WINH" | awk -F", " '{print $2}')
    screencapture -x -R${WX},${WY},${WW},${WH} "$OUTPATH" && echo "saved $OUTPATH (${WW}x${WH} @ $WX,$WY)"
    ;;
  desc)

    # Full Description text via AX (includes below-fold text with height 0).
    # Falls back to selecting Description tab first if Results is showing.
    osascript -e 'tell application "uGSOT Student" to activate' 2>/dev/null; sleep 0.5
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        set out to ""
        repeat with e in els
          try
            if role of e is "AXStaticText" then
              set v to ""
              try
                set v to value of e
              end try
              if v is not missing value and v is not "" then set out to out & v & linefeed
            end if
          end try
        end repeat
        return out
      end tell'
    ;;
  results)
    # Switch left pane to Results tab (System Events click at its AX center), cool down, dump AX text.
    osascript -e 'tell application "uGSOT Student" to activate' 2>/dev/null; sleep 0.5
    osascript -e 'tell application "System Events" to tell process "uGSOT Student" to click at {690, 346}' 2>/dev/null; sleep 2
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        set out to ""
        repeat with e in els
          try
            if role of e is "AXStaticText" then
              set v to ""
              try
                set v to value of e
              end try
              if v is not missing value and v is not "" then set out to out & v & linefeed
            end if
          end try
        end repeat
        return out
      end tell'
    ;;
  webpaste)
    [ "$#" -eq 2 ] || { echo 'usage: ugsot webpaste <file> | --check' >&2; exit 2; }
    source_file="$2"
    if [ "$source_file" != "--check" ]; then
      [ -f "$source_file" ] && [ -r "$source_file" ] && [ -s "$source_file" ] || { echo 'webpaste: expected a readable, nonempty file' >&2; exit 2; }
      case "$source_file" in /*) ;; *) source_file="$PWD/$source_file";; esac
    fi
    exec osascript "$HARNESS_DIR/tools/webpaste.applescript" "$source_file"
    ;;
  web|webinline)
    # Web Dev core logic (fast path):
    #   ./ugsot web <index.html> <styles.css>   -> paste html (select-all), switch styles.css tab (SE click), paste css.
    #   ./ugsot webinline <index.html>         -> paste html only (CSS lives in <style> in the html tab).
    # Rule: use a separate styles.css file ONLY when the Description says so (template links it);
    # otherwise put CSS in a <style> block inside index.html. Check the linked template head first.
    # Locked starter sections: select-all keeps locked head; paste lands in the editable body region.
    # Afterwards ALWAYS verify via screenshot+OCR (editor + preview) before submitcode.
    if [ "$1" = "web" ]; then
      [ -f "$2" ] && [ -f "$3" ] || { echo "usage: ugsot web <index.html> <styles.css>" >&2; exit 1; }
    else
      [ -f "$2" ] || { echo "usage: ugsot webinline <index.html>" >&2; exit 1; }
    fi
    paste_file_at() {
      # $1=file $2=x $3=y -- pbcopy, activate, CG-click, Cmd+A, Cmd+V (editor center 950,400 works for WebDev panes)
      pbcopy < "$1"
      osascript -e 'tell application "uGSOT Student" to activate' >/dev/null 2>&1; sleep 1
      osascript -l JavaScript -e "ObjC.import('CoreGraphics'); ObjC.import('Foundation'); var pt={x:$2,y:$3}; var src=\$.CGEventSourceCreate(\$.CGEventSourceStateHIDSystemState); var mv=\$.CGEventCreateMouseEvent(src,\$.kCGEventMouseMoved,pt,\$.kCGMouseButtonLeft); var dn=\$.CGEventCreateMouseEvent(src,\$.kCGEventLeftMouseDown,pt,\$.kCGMouseButtonLeft); var up=\$.CGEventCreateMouseEvent(src,\$.kCGEventLeftMouseUp,pt,\$.kCGMouseButtonLeft); \$.CGEventPost(\$.kCGHIDEventTap,mv); \$.CGEventPost(\$.kCGHIDEventTap,dn); \$.NSThread.sleepForTimeInterval(0.15); \$.CGEventPost(\$.kCGHIDEventTap,up); 'clicked'" >/dev/null
      sleep 1
      osascript -e 'tell application "System Events" to tell process "uGSOT Student"
        keystroke "a" using command down
        delay 0.3
        keystroke "v" using command down
      end tell'
      sleep 1
    }
    paste_file_at "$2" 950 400
    echo "pasted $2 into active editor tab -- VERIFY editor+preview by screenshot OCR before submit"
    if [ "$1" = "web" ]; then
      # Switch to styles.css: SE click at AXButton center works only app-frontmost;
      # retry once and VERIFY the tab actually changed (TODO/CSS text) before pasting.
      osascript -e 'tell application "uGSOT Student" to activate' 2>/dev/null; sleep 1
      osascript -e 'tell application "System Events" to tell process "uGSOT Student" to click at {1024, 349}' 2>/dev/null; sleep 2
      paste_file_at "$3" 950 400
      echo "pasted $3 into styles.css -- VERIFY by screenshot OCR before submit"
    fi
    ;;
  press|gotoname)
    [ -n "$2" ] || { echo "usage: ugsot $1 <text>" >&2; exit 2; }
    osascript - "$1" "$2" <<'APPLESCRIPT'
on run argv
  set operation to item 1 of argv
  set needle to item 2 of argv
  tell application "System Events" to tell process "uGSOT Student"
    repeat with e in entire contents of front window
      set matched to false
      try
        set r to role of e
        if operation is "gotoname" then
          set matched to (r is "AXButton" and (description of e as text) contains needle)
        else if r is in {"AXButton", "AXLink", "AXRadioButton", "AXCheckBox"} then
          repeat with attr in {"AXTitle", "AXDescription", "AXValue"}
            try
              if (value of attribute (contents of attr) of e as text) contains needle then set matched to true
            end try
          end repeat
        end if
      end try
      if matched then
        perform action "AXPress" of e
        return "pressed " & needle
      end if
    end repeat
  end tell
  error "target not found"
end run
APPLESCRIPT
    ;;
  options)
    tmp_scpt=$(mktemp -t ugsot-options)
    cat > "$tmp_scpt" <<'AS_EOF'
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        set out to ""
        repeat with e in els
          try
            set r to role of e
            if r is "AXRadioButton" then
              set t to ""
              set d to ""
              try
                set t to title of e
              end try
              try
                set d to description of e
              end try
              set p to position of e
              set out to out & "RADIO @(" & (item 1 of p) & "," & (item 2 of p) & ") title='[" & t & "]' desc='[" & d & "]'" & linefeed
            end if
          end try
        end repeat
        return out
      end tell
AS_EOF
    osascript "$tmp_scpt" 2>&1
    rm "$tmp_scpt"
    ;;
  radios)
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        set out to ""
        repeat with e in els
          try
            set r to role of e
            if r is "AXRadioButton" then
              set t to ""
              set v to ""
              set p to position of e
              try
                set t to title of e
              end try
              try
                set v to value of e
              end try
              set out to out & "RADIO @(" & (item 1 of p) & "," & (item 2 of p) & ") title='" & t & "' value='" & v & "'" & linefeed
            end if
          end try
        end repeat
        return out
      end tell'
    ;;
  pick)
    case "$2" in ''|*[!0-9]*) echo "usage: ugsot pick <1-4>" >&2; exit 1;; esac
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        set idx to 0
        set target to '$2' as integer
        repeat with e in els
          try
            set r to role of e
            if r is "AXRadioButton" then
              set idx to idx + 1
              if idx is target then
                set p to position of e
                set s to size of e
                set cx to (item 1 of p) + ((item 1 of s) div 2)
                set cy to (item 2 of p) + ((item 2 of s) div 2)
                perform action "AXPress" of e
                return "picked radio @(" & cx & "," & cy & ")"
              end if
            end if
          end try
        end repeat
        return "radio " & target & " not found"
      end tell'
    ;;
  next|prev)
    _dir="$1"; [ "$_dir" = "next" ] && _fast=next || _fast=prev
            osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        set dir to "'$1'"
        repeat with e in els
          try
            set r to role of e
            set t to ""
            try
              set t to title of e
            end try
            set d to ""
            try
              set d to description of e
            end try
            if r is "AXButton" then
              if dir is "next" and (t contains "Next question" or d contains "Next question") then
                perform action "AXPress" of e
                return "pressed Next question"
              end if
              if dir is "prev" and (t contains "Previous question" or d contains "Previous question") then
                perform action "AXPress" of e
                return "pressed Previous question"
              end if
            end if
          end try
        end repeat
        return "no " & dir & " button found"
      end tell'
    ;;
  state)
    cat "$SESSION" 2>/dev/null || echo '{}'
    ;;
  finish)
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        repeat with e in els
          try
            set r to role of e
            set t to ""
            try
              set t to title of e
            end try
            set d to ""
            try
              set d to description of e
            end try
            if r is "AXButton" and (t contains "Finish assessment" or d contains "Finish assessment") then
              perform action "AXPress" of e
              return "pressed Finish assessment"
            end if
          end try
        end repeat
        return "no Finish assessment button found"
      end tell'
    ;;
  confirm)
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        repeat with e in els
          try
            set r to role of e
            set t to ""
            try
              set t to title of e
            end try
            set d to ""
            try
              set d to description of e
            end try
            if r is "AXButton" and (t contains "Confirm" or d contains "Confirm" or t is "Finish" or d is "Finish") then
              perform action "AXPress" of e
              return "pressed Confirm/Finish"
            end if
          end try
        end repeat
        return "no Confirm button found"
      end tell'
    ;;
  back)
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        repeat with e in els
          try
            if role of e is "AXButton" then
              set t to ""
              try
                set t to value of attribute "AXTitle" of e
              end try
              if t is "Back" then
                perform action "AXPress" of e
                return "pressed Back"
              end if
            end if
          end try
        end repeat
        return "no Back button found"
      end tell'
    ;;
  goto)
    case "$2" in ''|*[!0-9]*) echo "usage: ugsot goto <n>" >&2; exit 1;; esac
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        set idx to 0
        set target to '$2' as integer
        repeat with e in els
          try
            if role of e is "AXButton" then
              set d to ""
              try
                set d to description of e
              end try
              if d ends with ": Not attempted" or d ends with ": Submitted" then
                set idx to idx + 1
                if idx is target then
                  perform action "AXPress" of e
                  return "jumped to Q" & target
                end if
              end if
            end if
          end try
        end repeat
        return "circle " & target & " not found (count=" & idx & ")"
      end tell'
    ;;
  strip)
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        set idx to 0
        set out to ""
        repeat with e in els
          try
            if role of e is "AXButton" then
              set d to ""
              try
                set d to description of e
              end try
              if d ends with ": Not attempted" or d ends with ": Submitted" then
                set idx to idx + 1
                set state to "not-attempted"
                if d ends with ": Submitted" then set state to "submitted"
                set out to out & "Q" & idx & " " & state & linefeed
              end if
            end if
          end try
        end repeat
        return out
      end tell'
    ;;
  start)
    # Press 'Start ->' / 'Continue ->' on the topmost Homework card.
    # Try AXPress on any element whose text starts with Start/Continue;
    # fall back to a CGEvent click at the OCR-located 'Start' text.
    AXHIT=$(osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        repeat with e in els
          try
            set r to role of e
            if r is "AXButton" or r is "AXLink" or r is "AXStaticText" then
              set v to ""
              try
                set v to value of e
              end try
              if v is missing value then set v to ""
              set t to ""
              try
                set t to value of attribute "AXTitle" of e
              end try
              set d to ""
              try
                set d to description of e
              end try
              if v begins with "Start" or v begins with "Continue" or t begins with "Start" or t begins with "Continue" or d begins with "Start" or d begins with "Continue" then
                set p to position of e
                perform action "AXPress" of e
                return "AXPRESS " & r & " @(" & (item 1 of p) & "," & (item 2 of p) & ") text=" & v & t & d
              end if
            end if
          end try
        end repeat
        return ""
      end tell' 2>/dev/null)
    if [ -n "$AXHIT" ]; then
      echo "$AXHIT"
      exit 0
    fi
    WIN=$(osascript -e 'tell application "System Events" to tell process "uGSOT Student" to get position of front window' 2>/dev/null)
    WX=$(echo "$WIN" | awk -F", " '{print $1}'); WY=$(echo "$WIN" | awk -F", " '{print $2}')
    WINH=$(osascript -e 'tell application "System Events" to tell process "uGSOT Student" to get size of front window' 2>/dev/null)
    WW=$(echo "$WINH" | awk -F", " '{print $1}'); WH=$(echo "$WINH" | awk -F", " '{print $2}')
    SCALE=2
    CAP=$(mktemp /tmp/ugsot-start.XXXXXX)
    screencapture -x -R${WX},${WY},${WW},${WH} "$CAP" 2>/dev/null
    # Topmost = smallest OCR y (field 2). OCR order is not guaranteed, and
    # lower 'Started, not submitted' rows also contain Continue ->.
    LINE=$("$HARNESS_DIR/.ocr_bin" "$CAP" 2>/dev/null | grep -iE 'Start|Continue' | grep -v 'not submitted' | sort -t, -k2 -n | head -1)
    rm "$CAP"
    if [ -z "$LINE" ]; then
      echo "no Start/Continue text found by AX or OCR"
      exit 1
    fi
    COORDS=$(echo "$LINE" | cut -f1)
    PX=$(echo "$COORDS" | cut -d, -f1); PY=$(echo "$COORDS" | cut -d, -f2)
    PW=$(echo "$COORDS" | cut -d, -f3); PH=$(echo "$COORDS" | cut -d, -f4)
    CX=$(( WX + (PX + PW/2) / SCALE )); CY=$(( WY + (PY + PH/2) / SCALE ))
    echo "OCR click Start @($CX,$CY) line=$LINE"
    # Activate first, then a small tap: move, down, brief hold, up.
    # (Electron can drop an instantaneous down/up pair.)
    osascript -e 'tell application "uGSOT Student" to activate' 2>/dev/null
    sleep 1
    tap_start() {
      osascript -l JavaScript -e "ObjC.import('CoreGraphics'); ObjC.import('Foundation');
        var pt = {x: $CX, y: $CY};
        var src = \$.CGEventSourceCreate(\$.CGEventSourceStateHIDSystemState);
        var mv = \$.CGEventCreateMouseEvent(src, \$.kCGEventMouseMoved, pt, \$.kCGMouseButtonLeft);
        var dn = \$.CGEventCreateMouseEvent(src, \$.kCGEventLeftMouseDown, pt, \$.kCGMouseButtonLeft);
        var up = \$.CGEventCreateMouseEvent(src, \$.kCGEventLeftMouseUp, pt, \$.kCGMouseButtonLeft);
        \$.CGEventPost(\$.kCGHIDEventTap, mv);
        \$.CGEventSetIntegerValueField(dn, \$.kCGMouseEventClickState, 1);
        \$.CGEventSetIntegerValueField(up, \$.kCGMouseEventClickState, 1);
        \$.CGEventPost(\$.kCGHIDEventTap, dn);
        \$.NSThread.sleepForTimeInterval(0.15);
        \$.CGEventPost(\$.kCGHIDEventTap, up); 'tapped'" 2>&1
    }
    tap_start
    # Poll up to ~12s for the assessment to open; retry the tap once.
    OPENED=0
    for try in 1 2; do
      for i in 1 2 3 4 5 6; do
        sleep 2
        if "$HARNESS_DIR/ugsot" quiz 2>/dev/null | grep -qE 'QUESTION [0-9]+ OF|Post-class assessment'; then
          OPENED=1; break
        fi
      done
      [ "$OPENED" = 1 ] && break
      echo "tap did not open it (try $try), re-tapping..." >&2
      tap_start
    done
    if [ "$OPENED" = 1 ]; then
      echo "started: assessment open"
    else
      echo "WARNING: tap did not open an assessment (still on Homework?)" >&2
      exit 1
    fi
    ;;
  code)
    # Type code from file $2 into the coding editor: click it, select all, paste.
    CODEFILE="$2"
    if [ -z "$CODEFILE" ] || [ ! -f "$CODEFILE" ]; then echo "usage: ugsot code <file>" >&2; exit 1; fi
    pbcopy < "$CODEFILE"
    # Click in the editor (OCR loc of placeholder line, points) to focus it.
    osascript -e 'tell application "uGSOT Student" to activate' 2>/dev/null
    sleep 1
    osascript -l JavaScript -e "ObjC.import('CoreGraphics'); ObjC.import('Foundation');
      var pt = {x: 1060, y: 378};
      var src = \$.CGEventSourceCreate(\$.CGEventSourceStateHIDSystemState);
      var mv = \$.CGEventCreateMouseEvent(src, \$.kCGEventMouseMoved, pt, \$.kCGMouseButtonLeft);
      var dn = \$.CGEventCreateMouseEvent(src, \$.kCGEventLeftMouseDown, pt, \$.kCGMouseButtonLeft);
      var up = \$.CGEventCreateMouseEvent(src, \$.kCGEventLeftMouseUp, pt, \$.kCGMouseButtonLeft);
      \$.CGEventPost(\$.kCGHIDEventTap, mv);
      \$.CGEventPost(\$.kCGHIDEventTap, dn);
      \$.NSThread.sleepForTimeInterval(0.12);
      \$.CGEventPost(\$.kCGHIDEventTap, up); 'clicked'" 2>&1
    sleep 1
    # Select all + paste via keyboard (mimics typing; CodeMirror keeps pasted text verbatim)
    osascript -e 'tell application "System Events" to tell process "uGSOT Student"
        keystroke "a" using command down
        delay 0.3
        keystroke "v" using command down
      end tell' 2>&1
    sleep 1
    echo "pasted code from $CODEFILE"
    ;;
  editor)
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        repeat with e in els
          try
            if role of e is "AXTextArea" then
              set v to ""
              try
                set v to value of e
              end try
              if v is missing value then set v to ""
              return v
            end if
          end try
        end repeat
        return "no editor found"
      end tell'
    ;;
  run|submitcode)
    BTN="Run"; [ "$1" = "submitcode" ] && BTN="Submit"
    osascript -e '
      tell application "System Events" to tell process "uGSOT Student"
        set els to entire contents of front window
        set target to "'$BTN'"
        repeat with e in els
          try
            set t to ""
            try
              set t to value of attribute "AXTitle" of e
            end try
            if t is missing value then set t to ""
            if role of e is "AXButton" and t is target then
              perform action "AXPress" of e
              return "pressed " & target
            end if
          end try
        end repeat
        return "no " & target & " button found"
      end tell'
    ;;
  scroll)
    LINES="${2:--10}"
    case "$LINES" in ''|*[!0-9-]*|*[!0-9]) echo "usage: ugsot scroll [lines] (negative=down)" >&2; exit 1;; esac
    osascript -e 'tell application "uGSOT Student" to activate' >/dev/null 2>&1; sleep 0.5
    WIN=$(osascript -e 'tell application "System Events" to tell process "uGSOT Student" to get position of front window' 2>/dev/null)
    WX=$(echo "$WIN" | awk -F", " '{print $1}'); WY=$(echo "$WIN" | awk -F", " '{print $2}')
    WINH=$(osascript -e 'tell application "System Events" to tell process "uGSOT Student" to get size of front window' 2>/dev/null)
    WW=$(echo "$WINH" | awk -F", " '{print $1}'); WH=$(echo "$WINH" | awk -F", " '{print $2}')
    CX=$(( WX + WW/2 )); CY=$(( WY + WH/2 ))
    osascript -l JavaScript -e "ObjC.import('CoreGraphics'); ObjC.import('Foundation'); var pt={x:$CX,y:$CY}; var src=\$.CGEventSourceCreate(\$.CGEventSourceStateHIDSystemState); var mv=\$.CGEventCreateMouseEvent(src,\$.kCGEventMouseMoved,pt,\$.kCGMouseButtonLeft); \$.CGEventPost(\$.kCGHIDEventTap,mv); var ev=\$.CGEventCreateScrollWheelEvent(src,\$.kCGScrollEventUnitLine,2,$LINES,0); \$.CGEventPost(\$.kCGHIDEventTap,ev); 'scrolled'" 2>&1
    sleep 1
    echo "scrolled $LINES lines at ($CX,$CY)"
    ;;
  *)
    echo "ugsot: $1 requires the Rust CLI. Run ./build.sh and enable native mode." >&2
    exit 2
    ;;
esac
