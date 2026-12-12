

def cmd_nextq(args):
    """Press the AXNext button ('Next question' on the quiz strip)."""
    script = f'tell application "System Events" to tell process "{APP}" to perform action "AXPress" of button "Next question" of window 1'
    print(osascript(script))


def cmd_back(args):
    """Click the header back arrow at (446,128) — refuses if a window control sits within ±20px."""
    bx, by = 446, 128
    script = f"""
tell application "System Events" to tell process "{APP}"
  set wx to (position of front window)
  set els to entire contents of front window
  repeat with e in els
    try
      if role of e is "AXButton" then
        set p to position of e
        set px to item 1 of p
        set py to item 2 of p
        if px is ({bx} - 15) or py is ({by} - 15) or py is ({by} + 15) or px is ({bx} + 15) then
          return "REFUSED: window control at ({px},{py}) too close to back arrow ({bx},{by})"
        end if
      end if
    end try
  end repeat
  perform action "AXPress" of button {bx} of window 1
  return "clicked back @({bx},{by})"
end tell
"""
    print(osascript(script))


def cmd_finish(args):
    """Press the Finish assessment button (right of Next question on the quiz strip)."""
    script = f'tell application "System Events" to tell process "{APP}" to perform action "AXPress" of button "Finish assessment" of window 1'
    print(osascript(script))
