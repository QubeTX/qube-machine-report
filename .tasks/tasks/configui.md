# Interactive terminal settings

## Status

The settings screen is available in [PR 55](https://github.com/QubeTX/qube-machine-report/pull/55). PowerShell and short-window navigation checks passed locally.

## Verification

- [ ] Check navigation, settings persistence, terminal restoration and uninstall cancellation.
- [ ] Exercise the screen from Windows PowerShell and PowerShell 7 and check Unix terminal behavior.
- [ ] Publish the release, deploy the guides and verify the installed settings screen.

## Activity

- 2026-12-01: Confirmed that 5.1.0 uses numbered line prompts for settings. Started the keyboard-driven replacement.
- 2026-12-01: Verified the navigation, safe uninstall default and restored shell screen in Windows PowerShell and PowerShell 7. Added a plain-menu fallback for Windows terminal pipes and removed a cursor-position query exposed by the Linux PTY test.
