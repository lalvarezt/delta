# Delta 0.23.0 upstream integration

The task-start and pre-merge fork are both `da8d0f2`. The working tree was
clean. The upstream revision is `a684dab` and the merge base is `561d321`.

## Fork customizations

| Customization | Integration result |
| --- | --- |
| Compact alignment and deterministic tie-breaking | Retains a one-byte operation per cell and a rolling cost row. Exact alignment borrows token slices, so the common path avoids a second copy. The upstream budget bounds the table and marks the middle as changed when it cannot align that middle within the budget. |
| Direct style composition and scope-stack caching | Keeps the fork's style-range composition and per-highlighter cache. No-newline markers preserve within-line pairing. |
| Native lazygit adapter and Git configuration | Keeps the adapter and worktree lookup. New color-mode features enter through the existing option pipeline. |
| OSC 1717 and OSC 8 | Keeps protocol negotiation, wrapped-row identity, and editor links. Combined diffs gain records based on the working-tree line and the relevant parent line. |
| Release and dependency settings | Keeps thin LTO, one codegen unit, and the locked security updates. Moves the released TUI dependency to `delta-gitu 0.1.28`. |
| Fork workflow | Keeps local checks, hosted CI settings, and the comparison runner. Upstream's new PyPI publishing job runs on release tags. |

The settings list in `delta tui -h` and `--help` is deferred by agreement.
The upstream parser helper first appears in unpublished gitu commit
`e4ddd3f`. The released crate provides `delta tui --show-config` and supports
the experimental agent-instructions flag.

## Correctness

`just check` passes with 605 tests, eight ignored, and no Clippy warnings.
The renderer-only build passes 580 tests with eight ignored. The default tests
also pass in a PTY with `OSC1717=V1`. Both TUI builds display the same patch
from a disposable repository with packed objects. The patch text matches
after normalizing terminal whitespace.

Executable probes cover selection of light and dark features, quoted pager
arguments, the format-patch signature, pairing across no-newline markers,
combined diff records, and ripgrep JSON offsets inside a multibyte character.
The released TUI crate's experimental config gate is tested through both
entry points. The package file list includes the PyPI metadata and lockfile.

Of 66 rendering cases, 58 match byte for byte. All eight differences come
from one minified HTML hunk in Go history. The candidate pairs the changed
lines across Git's no-newline marker. Both releases render the isolated
hunk identically when the markers are absent. The lazygit consumer extracts
the expected actionable identities in the two-column and per-hunk layouts.

The deprecated-option and isolated pager-history tests pass. The raw-history
test omits the same 21 binary-file notices on both builds. Its diff bodies
match after removing the timestamp headers. RustSec reports zero
vulnerabilities, two soundness warnings, and five unmaintained packages for
both lockfiles.

## Performance

The release builds use Rust 1.99.1, thin LTO, and one codegen unit. Each
sample includes process startup, input transfer, and rendering to discarded
stdout. The frozen fixtures and Catppuccin configuration are shared by both
builds. Runs alternate on Linux CPU 2 under the host's frequency governor.

| Complete renderer case | Before | After | Peak RSS before | Peak RSS after |
| --- | ---: | ---: | ---: | ---: |
| About 3,000 tokens per line, exact alignment | 46.14 ms | 46.98 ms | 21.5 MiB | 21.6 MiB |
| About 4,000 tokens per line, small changed middle | 79.12 ms | 7.93 ms | 28.3 MiB | 12.9 MiB |
| About 9,000 tokens per line, oversized middle | 365.28 ms | 8.89 ms | 90.5 MiB | 13.1 MiB |
| 1,000 combined conflicts with OSC 1717 | 38.80 ms | 40.00 ms | 13.3 MiB | 13.6 MiB |

Timings use 15 alternating pairs per case, with nine pairs for the oversized
middle. Peak RSS is the median of three high-water readings sampled every
millisecond. The fallback changes emphasis for the oversized middle and
preserves the visible code.

Eight of the 66 cases were over 4% and 0.35 ms slower in the first pass.
In 15-pair rechecks, the median change within each adjacent pair ranged
from 0.5% faster to 1.6% slower. Changing host load widened the spread
between runs. In isolated Rust history, for example, the independent
medians differed by 22%, while the median within-pair change was 0.3%
faster. The configured Rust and Go history rechecks still show about 1.5%
slower unified Rust rendering and 1.6% slower Go rendering without syntax.

The installed lazygit wrapper matches bytes in five of six cases. The
remaining case contains the verified Go-history hunk. Wrapper completion
medians range from 2.2% faster to 4.3% slower. The largest relative change
is the Unicode fixture, which takes 0.65 ms longer in the matrix and
0.10 ms longer in a 31-pair recheck. The wrapper propagates status 42 from
the renderer stub.

The direct renderer reaches the first diff body at 13 to 14 ms with a
200 ms producer delay. The native adapter still waits for EOF and reaches
the first body at about 207 ms. Cancellation and closed-output behavior
match across both builds. Color-only runs preserve bytes in six cases and
change only the verified no-newline hunk in the other two.

With equivalent features, mode-specific activation renders the same bytes
and takes about 11.2 ms in both builds. The lazygit parser's median ingestion
and identity extraction time rises from 34.47 to 34.82 ms on the 1,000-line case
and falls from 429.13 to 405.01 ms on the 12,000-line case.

The release binary grows by 1,320,904 bytes, or 11.6%. Sampled peak RSS rises
by 192 to 256 KiB across three ordinary and large fixtures. The 2 ms sampling
interval can miss short peaks.

## Coverage

The raw data includes paired samples, hashes, render arguments, and fixture
and configuration identities. The local archive at
`.git/performance/delta-upstream-2026-12-01.tar.gz` also holds the two binaries,
fixtures, probe scripts, and logs. [Raw validation data](data/upstream-integration-2026-12-01.json)

The Linux checks cover terminal startup, rendering, cancellation, and
closed output. Coverage excludes live TUI staging, editor and terminal
redraw, wheel builds, release publishing, and other platforms.

## Sol review follow-up

GPT-6.2 Sol reviewed merge `7fc6483` against its first parent, `da8d0f2`.
Round one found three issues. Round two approved all three fixups with no
new findings. Token usage was unavailable.

| Finding | Fixup | Evidence |
| --- | --- | --- |
| S1, blocker | `957e101` | Wrapped combined-diff rows reuse the primary row's OSC 1717 identity. Narrow and wide layouts report the same source lines. The rendered text and styles match the reviewed merge. |
| S2, should | `b46fb93` | TUI callbacks use the inherited terminal background without querying the terminal. The test checks light, dark, and an explicit dark override. |
| S3, should | `3830649` | A recording `less` received `-R -S` from `BAT_PAGER` and `DELTA_PAGER`. Delta still passes its ANSI default for generic `PAGER`. |

`just check` passed 607 tests, with eight ignored. The renderer-only,
OSC-inherited terminal, and isolated pager-history checks passed. The
raw-history check still omits the same 21 binary-file notices. All 12
ordinary rendering cases matched byte for byte. The wrapped combined-diff
timing measured 35.27 and 35.41 ms before and after. The live TUI smoke test
used the host's unified layout. The inherited layout check exercised the
callback directly.

The reviewed diff grew from 33 files with 1,492 insertions and 180 deletions
to 34 files with 1,605 insertions and 249 deletions, excluding the original
measurements JSON. Follow-up logs and samples are in
`.git/performance/delta-sol-loop-7fc6483.jCjmWF`.
