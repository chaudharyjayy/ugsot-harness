-- The file tab is selected by the caller. Only a focused web code editor
-- in the foreground student app may receive Select All and Paste.
on isEditor(editorElement, allowCode)
    tell application "System Events"
        try
            if role of editorElement is not "AXTextArea" then return false
            if allowCode then return true
            return (description of editorElement as text) starts with "Editor content"
        on error
            return false
        end try
    end tell
end isEditor

on requireFocusedEditor(allowCode)
    tell application "System Events" to tell process "uGSOT Student"
        if not frontmost then error "Bring the uGSOT editor to the front first."
        set focusedElement to value of attribute "AXFocusedUIElement"
    end tell
    if not my isEditor(focusedElement, allowCode) then error "Click inside the selected file's code editor first."
end requireFocusedEditor

on run argv
    set allowCode to false
    if (count of argv) is 2 then set allowCode to (item 2 of argv is "--code")
    my requireFocusedEditor(allowCode)
    if item 1 of argv is "--check" then return "Web editor focused"
    set sourceText to read (POSIX file (item 1 of argv)) as «class utf8»
    if sourceText is "" then error "Source file is empty."
    set the clipboard to sourceText
    my requireFocusedEditor(allowCode)
    tell application "System Events" to tell process "uGSOT Student" to keystroke "a" using command down
    delay 0.08
    my requireFocusedEditor(allowCode)
    tell application "System Events" to tell process "uGSOT Student" to keystroke "v" using command down
    return "Paste sent to the focused editor. Verify the active file and preview."
end run
