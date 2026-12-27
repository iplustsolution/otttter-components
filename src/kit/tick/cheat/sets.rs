use super::rows::{kbdrow, KbdRow};

type Set = (&'static str, &'static [(&'static str, &'static str, &'static str)]);

const SETS: [Set; 5] = [
    ("text", &[
        ("mod+c", "Copy", "Clipboard"),
        ("mod+x", "Cut", "Clipboard"),
        ("mod+v", "Paste", "Clipboard"),
        ("mod+shift+v", "Paste without formatting", "Clipboard"),
        ("mod+z", "Undo", "History"),
        ("mod+shift+z", "Redo", "History"),
        ("mod+b", "Bold", "Formatting"),
        ("mod+i", "Italic", "Formatting"),
        ("mod+u", "Underline", "Formatting"),
        ("mod+a", "Select all", "Selection"),
        ("shift+left / shift+right", "Select a letter", "Selection"),
    ]),
    ("browser", &[
        ("mod+t", "New tab", "Tabs"),
        ("mod+w", "Close the tab", "Tabs"),
        ("mod+shift+t", "Open the last closed tab", "Tabs"),
        ("ctrl+tab", "Next tab", "Tabs"),
        ("mod+l", "Go to the address bar", "Page"),
        ("mod+r", "Reload", "Page"),
        ("mod+f", "Find in the page", "Page"),
        ("mod+d", "Add a bookmark", "Page"),
        ("mod+plus", "Zoom in", "View"),
        ("mod+-", "Zoom out", "View"),
        ("mod+0", "Actual size", "View"),
    ]),
    ("vim", &[
        ("h", "Left", "Move"),
        ("j", "Down", "Move"),
        ("k", "Up", "Move"),
        ("l", "Right", "Move"),
        ("w", "Next word", "Move"),
        ("b", "Previous word", "Move"),
        ("g g", "First line", "Move"),
        ("shift+g", "Last line", "Move"),
        ("i", "Insert before the cursor", "Edit"),
        ("a", "Insert after the cursor", "Edit"),
        ("o", "New line below", "Edit"),
        ("d d", "Delete the line", "Edit"),
        ("y y", "Copy the line", "Edit"),
        ("p", "Paste", "Edit"),
        ("u", "Undo", "Edit"),
        ("ctrl+r", "Redo", "Edit"),
        ("/", "Search", "Find"),
        ("n", "Next match", "Find"),
        ("shift+n", "Previous match", "Find"),
    ]),
    ("vscode", &[
        ("mod+shift+p", "Command palette", "General"),
        ("mod+p", "Go to a file", "General"),
        ("mod+,", "Settings", "General"),
        ("mod+b", "Show or hide the sidebar", "General"),
        ("mod+d", "Select the next match", "Edit"),
        ("alt+up / alt+down", "Move the line", "Edit"),
        ("mod+/", "Comment the line", "Edit"),
        ("f2", "Rename", "Edit"),
        ("f12", "Go to the definition", "Code"),
        ("alt+f12", "Peek at the definition", "Code"),
        ("shift+f12", "Find all uses", "Code"),
        ("ctrl+`", "Terminal", "Code"),
    ]),
    ("reader", &[
        ("tab", "Next link or button", "Move"),
        ("shift+tab", "Previous link or button", "Move"),
        ("space", "One page down", "Move"),
        ("shift+space", "One page up", "Move"),
        ("home", "Top of the page", "Move"),
        ("end", "End of the page", "Move"),
        ("enter", "Open the link", "Use"),
        ("esc", "Close", "Use"),
    ]),
];

pub fn kbdset(name: &str) -> Vec<KbdRow> {
    let wanted = name.trim().to_lowercase().replace([' ', '-'], "");
    SETS.iter().find(|(known, _)| *known == wanted).map(|(_, rows)| rows.iter().map(|(keys, text, group)| kbdrow(keys, text).group(group)).collect()).unwrap_or_default()
}
