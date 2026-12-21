# Commander UI, first integration

APC, ARC and POT use Ratatui for their terminal interfaces. This first
integration shares presentation code without moving package management,
authorization, repository operations, subprocesses or application state.

The canonical source for this revision is APC's `src/commander_ui.rs`.
ARC and POT carry byte-identical, reviewed vendor copies. This keeps
existing standalone PKGBUILDs and locked dependencies working during
qualification. Ratatui 0.28 (APC and ARC) and 0.29 (POT) both use the same
source. No RediWM or graphical toolkit dependence is introduced.

Source SHA-256: `e88fd09fa7508d287737545bc43d779d804c89312d52adeedd8a7d437b68721e`.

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
