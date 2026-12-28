# The stranger cadence

The release's whole claim is that a stranger, given this repository and nothing else, can build
the crate and run its proofs from the README alone. A real agent runs that check on a
cadence, and the weekly `stranger cadence` job fails when the
last run is past 28 days.

What a run is:

1. Clone the repository fresh.
2. Follow the README and nothing else: build, test, and run the proofs.
   The README must name the build and test commands (with any feature a test target needs), the
   bare-metal build with `rustup target add`, the Kani install before the first `cargo kani`, how
   long the proofs take and how to run one harness, what a passing run prints that looks alarming,
   how to run and revert one falsification patch, and how to check the minimum Rust version.
   Each one it lacks is a finding.
3. Note every place the README lied, omitted, or assumed. Those are findings against the README,
   not against the stranger.
4. Commit the agent's report unchanged as `docs/stranger-test-runs/YYYY-MM-DD.md`, record its date
   on the line below, and add a paragraph after that line that begins `Result of that run:`, states
   the outcome in a sentence and links the report. Each finding becomes an issue, linked from that
   paragraph. The report sits in its own folder because the prose gates read `docs/*.md` only, and
   a report kept unchanged is not written to pass them.

Last run: 2026-12-28

Result of that run: the stranger built the crate at `de32650`, passed the tests, the three
bare-metal builds, the minimum Rust version, the example, all 65 Kani proofs in 79 minutes 20
seconds at a 14.5 gigabyte peak, and one falsification patch; the "Using it" section failed because
crates.io serves 0.1.1, whose interface lacks the documented `Device`, `DEVICES` and `Registers`
items. The run found 15 findings. The full record is [the run
report](stranger-test-runs/2026-12-28.md). Findings 1 to 4 are
[#88](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/88),
[#89](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/89),
[#90](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/90) and
[#91](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/91); finding 5 is
[#87](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/87); findings 6 to 14 are
[#92](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/92),
[#93](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/93),
[#94](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/94),
[#95](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/95),
[#96](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/96),
[#97](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/97),
[#98](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/98),
[#99](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/99) and
[#100](https://github.com/partsfoundry/jh7110_clock_and_reset/issues/100); finding 15 is corrected
by this pull request.
