# Task #configui

Imported from Completed

- [x] **Publish interactive settings in TR-300 5.2.0** - verified the production guides and installed PowerShell interface after the Global MSI upgrade (owner codex) (done 2026-12-01) #configui

# Interactive terminal settings

## Status

Complete. See the [5.2.0 publication record](../../docs/agents/handoff/2026-12-01-v5.2.0-interactive-settings.md).

## Verification

- [x] Check navigation, settings persistence, terminal restoration and uninstall cancellation.
- [x] Exercise the screen from Windows PowerShell and PowerShell 7 and check Unix terminal behavior.
- [x] Publish the release, deploy the guides and verify the installed settings screen.

## Activity

- 2026-12-01: Confirmed that 5.1.0 uses numbered line prompts for settings. Started the keyboard-driven replacement.
- 2026-12-01: Verified the navigation, safe uninstall default and restored shell screen in Windows PowerShell and PowerShell 7. Added a plain-menu fallback for Windows terminal pipes and removed a cursor-position query exposed by the Linux PTY test.
- 2026-12-01: Published 5.2.0, deployed the matching guide, and verified navigation, uninstall cancellation and terminal restoration through both installed commands.
