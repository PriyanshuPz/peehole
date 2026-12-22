# Troubleshooting

## The window disappeared

Check the Windows notification area. Depending on settings, closing the window hides PeeHole instead of quitting it. Try the configured global shortcut.

## A shortcut does not work

Another app may already own the shortcut. Choose another in Settings. Check that the global shortcut is enabled.

## A file will not open

PeeHole stores references to original files. If a file was moved, renamed outside PeeHole or is on a disconnected drive, remove the old reference and add the file again.

## Drag and drop does not work

Try another destination application and a single local file. Windows may restrict drag and drop between processes running at different privilege levels. Avoid running either app as administrator unnecessarily.

## Update checks fail

Check your internet connection and the official GitHub releases page. GitHub API limits or temporary outages can affect checks. You can still update manually.

## Workspace or settings problems

Exit PeeHole before backing up or modifying application data. Search the Windows application data directories for PeeHole's `workspace.json` and `settings.json`. Do not delete these files without a backup. They may contain private paths and text.

If the issue persists, follow [SUPPORT.md](../SUPPORT.md).
