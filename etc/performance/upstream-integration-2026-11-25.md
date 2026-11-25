# Delta 0.22.0 upstream integration

The starting fork and pre-merge baseline are both `ceb358b`. The upstream
revision is `561d321` and the merge base is `5457875`. The working tree was
clean at task start. Local `main` matches `upstream/main`.

## Fork customizations

| Customization | Integration result |
| --- | --- |
| Compact alignment and deterministic tie-breaking | The alignment code and its reference tests are byte-identical. |
| Direct style-range composition and scope-stack caching | Both remain in use. The new mapped-style fill rule runs on colored input and the cache still belongs to each highlighter. |
| Native lazygit adapter | Input handling, diffstat, graph colors, and status propagation are byte-identical in source. The wrapper and renderer still use the same entry points. |
| OSC 1717 | Runtime negotiation and environment-independent snapshots retain their separate tests. Short submodule rows gain hunk identities and paths keep literal ` (binary file)` suffixes. |
| Release settings and dependencies | Thin LTO, one codegen unit, and existing locked dependencies carry forward. The lockfile adopts the upstream `delta-gitu 0.1.27` dependency and its new SHA-2 dependencies. |
| Local checks and performance workflow | The existing local check recipes, hosted workflow settings, and comparison runner carry forward. |

The CLI exposes `delta tui` and keeps the `--tui` and `--gitu` aliases. The
help mentions the TUI when the binary includes the `gitu` feature. The
merge uses upstream's test-mode check for terminal color detection and
corrects a Rust 2018 formatting warning in the incoming TUI test.

## Correctness

`just check` passes with 581 tests, nine ignored, and no Clippy warnings.
The renderer-only build passes 558 tests with eight ignored. The default tests
also pass under a PTY with `OSC1717=V1` inherited from the host.

All 66 retained rendering cases match byte for byte. This includes isolated
rendering, the active Catppuccin settings, native lazygit input, and hunk
layout. Forty-five executable probes cover retained caller contracts and
incoming changes. The binary-link probe checks the real OSC 8 target and the
literal filename in OSC 1717. The submodule probe checks changed and unchanged
commits with a dirty working tree. The difftastic probe checks named
`map-styles` targets, fill colors, and row identities.

The deprecated-option and isolated pager-history shell tests pass. The
raw-history test omits the same 21 binary-file notices on both binaries. Its
failure body is byte-identical after the timestamp headers.

The pre-push hook refreshed RustSec and rejected the push. With the refreshed
database, the starting fork and merge report the same two vulnerabilities.
`libz-sys 1.1.32` needs 1.1.33 or later, and `url 2.5.8` needs 2.5.9 or
later. The audit also reports two `git2 0.20.4` soundness advisories and five
unmaintained package warnings. [libz-sys advisory](https://rustsec.org/advisories/RUSTSEC-2026-0544.html) and [url advisory](https://rustsec.org/advisories/RUSTSEC-2026-0592.html)

## Performance

Both release builds use Rust 1.99.1, thin LTO, and one codegen unit. The
rendering matrix uses frozen fixtures and 15 alternating pairs per case on
Linux CPU 2. Each sample includes process startup, input transfer, and
rendering to discarded stdout. CPU frequency remains under the host governor.

The complete wrapper matches bytes in all six cases and propagates exit
status 42 from the renderer stub. Its medians are within 0.6% of the baseline.
The direct renderer produces the first diff body at about 13 ms with a
200 ms producer delay. The native adapter still waits for EOF and produces
the body at about 207 ms. Direct and native modes retain their cancellation
and closed-output behavior.

Host activity increased variance in the first pass. Nine renderer cases
that were over 4% and 0.35 ms slower were repeated with 31 alternating pairs.
Eight rechecks were within 1% of the baseline. The configured long-line
case measured 109.67 ms before and 112.31 ms after in the first recheck,
then 105.21 ms before and 106.45 ms after in a second. All eight color-only
cases matched bytes and stayed within 3%.

| Additional case | Before | After |
| --- | ---: | ---: |
| 1,000 binary-file headers with OSC 8 links | 8.12 ms | 8.17 ms |
| 1,000 dirty submodule summaries with OSC 1717 | 13.22 ms | 13.75 ms |
| lazygit view and identity extraction, 1,000-line input | 32.75 ms | 30.98 ms |
| lazygit view and identity extraction, 12,000-line input | 395.64 ms | 389.58 ms |

The dirty submodule case adds 13,890 output bytes including hunk records and
the dirty-state text. The lazygit probe uses one Go worker and measures
ingestion and identity extraction. Renderer execution is measured separately.

The release binary grows by 595,464 bytes, or 5.5%. Median sampled high-water
RSS rises by 208 to 464 KiB across three cases. The 2 ms sampling interval
can miss short peaks.

## Coverage

Executable, fixture, configuration, and asset hashes are recorded with
the paired measurements and individual probe results. The local archive at
`.git/performance/delta-upstream-2026-11-25.tar.gz` also holds the binaries,
frozen inputs, scripts, and logs. [Raw validation data](data/upstream-integration-2026-11-25.json)

The lazygit parser consumes identical actionable identities across the tested
layouts. Coverage excludes editor actions, physical terminal redraw, live TUI
staging, refresh, startup timing, release automation, Windows, and i686.
Upstream's `--agent-instructions` test is ignored while `delta-gitu 0.1.27`
lacks that flag.

## Dependency update for the push

The follow-up starts from `77ca44a`, the validated merge and refreshed audit.
It locks `libz-sys` to 1.1.33 and `url` to 2.5.9. The latter requires
`form_urlencoded` 1.2.3. The refreshed audit reports zero vulnerabilities
and the same seven warnings.

The release builds match byte for byte across all 66 frozen rendering cases.
In a disposable Git repository containing only packed objects, both builds
display the same patch in `delta tui show HEAD` and exit with status 0.
The deprecated-option and pager-history checks pass. The full-history raw
check still omits the same 21 binary-file notices.

The dependency update uses 14 paired timing cases for isolated, configured,
native lazygit, and hunk rendering. Thirteen show at most 1.3% slowdown.
The remaining startup case is 1.10 ms slower in the first pass and 0.72 ms
faster in a 31-pair recheck. The local evidence directory
`.git/performance/delta-audit-update.0ldV5J` holds both executables, samples,
logs, and the packed fixture.
