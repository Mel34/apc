# Commander UI, first integration

APC, ARC and POT use Ratatui for their terminal interfaces. This first
integration shares presentation code without moving package management,
authorization, repository operations, subprocesses or application state.

The canonical source for this revision is APC's `src/commander_ui.rs`.
ARC and POT carry byte-identical, reviewed vendor copies. This keeps
existing standalone PKGBUILDs and locked dependencies working during
qualification. Ratatui 0.28 (APC and ARC) and 0.29 (POT) both use the same
source. No RediWM or graphical toolkit dependence is introduced.

Source SHA-256: `103e1ed527e4b81072f724d92ccd9df27ecfa1e7de7c61c34d489f3854b4a762`.

When changing the shared source, make the change once in APC, synchronize
the exact file into ARC and POT, check the SHA-256 hashes, then run
`cargo test --locked` and `cargo build --locked` for each application.
Do not edit the three copies independently. After qualification, move the
canonical source into a standalone versioned toolkit package.

## Interface contract

* Keep the shared Norton Commander palette, dialog shell, notices,
  function-key bar and progress styling.
* APC and ARC use the same full-screen upgrade review and progress
  renderer. Selection and confirmation remain in the host.
* APC displays installed and target versions, new dependencies and
  known download sizes. Its prepared-plan checks remain unchanged.
* ARC displays repository and upstream AUR versions. It cannot know
  source download sizes or dependencies before building; do not invent
  them. Its batch progress distinguishes build and install failures.
* POT adopts the common palette, dialog shell, notice and shortcut bar;
  its recipe and patch workflow stays unchanged.

The shared renderer is tested with Ratatui's in-memory TestBackend,
including narrow terminals, scrolling, selection, progress and failures.
No test performs a real package transaction to verify the shared UI.


## Shared function keys

| Key | APC | ARC | POT |
| --- | --- | --- | --- |
| F1 | Help | Help | Help |
| F2 | Reinstall / install | Rebuild / build | Cook / verify all |
| F3 | Info | PKGBUILD | Log / patches |
| F4 | Lock / unlock | Lock / unlock | Unused |
| F5 | System upgrade review | AUR update review | Unused |
| F6 | Sync databases | Check AUR updates | Refresh / check updates |
| F7 | Installed scope | Clean cache | Unused |
| F8 | Remove (Shift: cascade) | Delete repo package | Abort |
| F9 | Downgrade | Unused | Reset prepared sources |
| F10 | Quit | Quit | Quit |

F5 and F6 work from either pane in APC and ARC. POT's refresh is
also global. Existing Enter and letter shortcuts keep their meanings.
App-specific commands remain app-specific; unused keys do not trigger
unrelated operations. The key definitions and labels live in the
shared toolkit; handlers, help and footer use these definitions.
