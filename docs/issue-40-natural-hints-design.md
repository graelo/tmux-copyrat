# Natural one-character hints

- Status: implemented and verified on `feat/natural-hints`.
- Issue: <https://github.com/graelo/tmux-copyrat/issues/40>
- Branch: `feat/natural-hints` from `main`.

## Behavior

**Generated-hint mode remains the default.** It uses the existing alphabet-based
assignment. **Natural-hint mode** is a supported alternative enabled by
`--natural-hints` in either binary or `@copyrat-natural-hints true` in tmux. It
does not replace or deprecate the default. The shared fixes below correct
unreachable duplicate hints and a rendering panic; they are not a change of
assignment strategy.

In natural-hint mode, a match such as `8231c43` can use `8` as its hint, so
Copyrat highlights the character rather than substituting an unrelated letter. A
hint unit is one match, or one distinct captured text with `--unique-hint`. All
copies of the same text share that unit's hint in the latter case. Count units
for this mode's allocation; keep the existing span-count budgeting in
generated-hint mode.

A unit is a natural candidate if its leading character is printable ASCII other
than space, `A`–`Z`, `n`, or `y`, and is a standalone grapheme at the match
start. Check the surrounding line where necessary: a capture can end immediately
before an accent attached to its first character. With shared hints, require
every occurrence to pass this check before the unit can claim its natural key.
Don't confuse ASCII byte width with grapheme boundaries, or use a hand-written
combining-mark list. Uppercase input requests paste in tmux, and reserved keys
bypass the hint trie. The rule constrains the hint, not the text copied.

Count eligible leads per unit. If multiple units claim the same lead, all get
fallback hints; never break such a tie by traversal order or extend the lead to
two characters. A unique candidate can have a one-character natural hint, even
if the key is outside the configured alphabet. Generated fallbacks use the
configured alphabet wherever possible, with all singles assigned before pairs
in fallback traversal order. No hint exceeds two characters.

## Capacity and allocation

Work with the ordered set of distinct, reachable alphabet keys. For an alphabet
of size `m`, let `k` be the count of retained naturals **inside** that alphabet
and `t` the count of **all** retained naturals. A natural `a` blocks `a` and
all pairs beginning with `a` but does not block `ba`. Each remaining lead can
be a single or start `m` pairs, never both. Therefore:

```text
max fallback count = (m - k) * m
max hinted units  = t + (m - k) * m
```

This is exact: using every available lead as a pair prefix attains the bound.
With `abcd` and naturals `a` and `b`, two naturals plus eight fallbacks cover at
most ten units. For eleven units, revoke one of those naturals: capacity rises
to thirteen and the configured alphabet still suffices.

Don't implement filter-and-top-up. With natural `d` and four fallbacks needed,
`make_hints` requests of 4 through 7 on `abcd` all filter to `a b c`; request 8
instead gives `a b ca cb` after filtering. Neither stopping on a plateau nor
appending to a previous batch is correct. A full batch of `m²` pairs would reach
the bound after filtering, but constructing the answer directly avoids retries
and preserves as many single-character fallbacks as possible.

### Pick an alphabet and retain naturals

1. Collect units and candidate naturals in **document order**, before applying
   `--reverse`. Use stable unit indices and keep each unit's first document
   position; do not make a choice by iterating a hash map.
2. Test the configured alphabet first. Its ceiling even after every revocation
    is `m²` plus the count of naturals outside it. If that still cannot cover
    all units, switch to `longest` and re-evaluate the **original** natural
    candidates against that alphabet. Do not carry revocations made for a
    smaller alphabet. If `longest` is already configured, don't retry it.
3. For the selected alphabet, keep all naturals if they fit. Otherwise revoke
    only enough in-alphabet naturals to fit, latest first by the unit's first
    document position. Each revocation replaces one natural but opens `m`
    fallback slots, a net gain of `m - 1`. Never revoke an outside-alphabet
    natural: doing so spends a fallback slot without opening a branch. If even
    `longest` cannot fit everyone, revoke the in-alphabet naturals that increase
    capacity and leave the remaining overflow units unhinted but navigable.
    Revoking a natural for an alphabet of size one buys nothing.
4. Determine fallback unit order by walking matches in the requested traversal
   direction and taking each unit on first encounter. With shared hints, simply
   reversing the list of first document positions is not equivalent to this
   walk. Attach the resulting hints to spans in document order so the lookup
   trie still resolves a shared hint to its first document occurrence.

`longest` currently contains `~` twice. Deduplicate stably in the shared
alphabet parser after removing reserved keys. It has 49 distinct keys, for 2,401
distinct pairs, not 2,500. Update the existing capacity tests and comments
accordingly; leave the default generation and alphabet-switching rules otherwise
intact.

### Construct generated fallbacks

Let `a` be the number of unreserved leads, `r` the required fallback count
(capped at `a * m` for overflow), and `s` the number of singles. Choose the
largest `s` with `0 <= s <= min(r, a)` and `r - s <= (a - s) * m`:

```text
s = min(r, a, (a * m - r) / (m - 1))     for m > 1, integer division
s = min(r, a)                            for m <= 1
```

Take the first `s` unreserved leads in alphabet order as singles. Emit exactly
`r - s` pairs from the remaining leads in alphabet order, using the full
alphabet in order for suffixes, including keys reserved as natural leads. Do not
allocate all possible pairs or insert placeholder hints. This construction
maximizes singles subject to fitting the requested count and ensures every
assigned hint remains a reachable trie leaf. Give overflow units no hint;
render no overlay and omit them from the trie. They still participate in focus,
Enter/yank, and multi-select navigation.

## Rendering and input

- Carry explicit natural/generated/absent metadata from model to renderer. Don't
  infer a natural hint because its generated string happens to match the first
  character of the text.
- Draw a natural at the span's leading cell even under trailing alignment. Draw
  the same glyph in hint colors with the optional bold, italic, or underline
  style. Omit `Surround` for natural hints. Keep the existing focused-state
  behavior (no overlay) and selected-state behavior.
- Fix trailing subtraction for all generated hints: measure in display columns,
  not UTF-8 bytes, and fall back to leading placement if the hint is wider than
  the match. Do not truncate a two-key hint to make it fit.
- In natural-hint mode, omit generated `Surround` wrappers when they would
    extend outside the match or the visible row. For a bare pair wider than the
    match, allow leading placement only if the whole hint fits on the row
    without overwriting another match. If it cannot be drawn safely, leave its
    text intact and keep the span navigable; don't change the trie as the
    viewport moves. This is a display limitation, separate from allocator
    exhaustion. Apply the same placement rules to full, focus, and toggle
    redraws so they cannot erase a neighboring natural hint. No general layout
    redesign is part of this change.
- Keep the input loop unchanged: natural and generated hints go through the
  same trie, case handling, and select/toggle logic. Navigation, output, and
  paste-after-copy controls are unchanged.

## Implementation sequence

1. **Shared prerequisites.** In `src/textbuf/alphabet.rs`, deduplicate keys
   without reordering them and update `longest` tests. In `src/ui/vc.rs`, make
   trailing placement safe and cover a two-key hint on a one-cell match.
2. **Model.** In `src/textbuf/model.rs` and `src/textbuf/span.rs`, add an
    explicit hint mode and hint metadata. Group mode/sharing in a small options
    type if needed. Keep the default assignment in its existing path; add a
    separate, testable allocator for natural-hint mode. Exclude absent hints
    when building the trie. Test the allocator before wiring the flag. Keep
    grapheme checking isolated in the opt-in path and use a Unicode segmentation
    implementation if needed; don't introduce an unlocked dependency resolution
    in CI.
3. **Renderer.** Add the natural overlay and safe opt-in fallback placement.
   Cover both full and partial redraws, especially adjacent narrow matches.
4. **CLI and tmux.** Add a long-only boolean to `src/config/basic.rs` and
    thread it via `src/lib.rs`. Handle `@copyrat-natural-hints` in
    `src/config/extended.rs` when tmux options are read; a false tmux setting
    must not override an explicit `--natural-hints`. `--ignore-tmux-options`
    ignores that setting but not the flag. In `tmux-copyrat.tmux`, default the
    option to `false` and pass the flag through the common binding builder when
    true (both capture regions).
5. **Docs.** Update `README.md`, `CONFIGURATION.md`, and both manpages with the
   opt-in, eligibility, capacity trade-off, and presentation behavior. Call the
   default strategy generated-hint mode. Do not change any key binding, runtime
   control, or release metadata.

## Verification

- Re-run existing default assignment cases for singles, pairs, `--reverse`, and
  `--unique-hint`; only bug-specific expectations should change.
- Cover the issue's digits, collision groups, reserved/uppercase/non-ASCII
  leads, graphemes crossing a match boundary, and naturals outside the alphabet.
- Exercise capacity just below, at, and above the bound; the `abcd`/natural `d`
  plateau; minimal revocation on `abcd` with `a`, `b`, and eleven units; stable
  revocation under `--reverse`; switching to `longest` with the original
  candidates; and overflow without duplicate or empty trie entries.
- Exhaustively check small ordered alphabets and natural subsets: uniqueness,
  reachability, prefix-freeness, maximum single count, and pair length limit.
  For duplicate texts, check traversal and the trie representative separately.
- Check trailing/Surround, combining sequences, narrow and adjacent matches,
  and focus/toggle redraws. Check that typing a natural digit selects the
  original text and a generated pair still toggles in multi-select.
- Check both CLI entry points with and without the flag. Exercise tmux
    `false`, tmux `true`, explicit flag plus `false`, and
    `--ignore-tmux-options`. Smoke-test the bindings in a separate tmux server,
    not the user's active session.
- Run `make check`, `make md`, and `make man`; preview both rendered manpages
    per `CONTRIBUTING.md`. Use locked dependency resolution for focused Cargo
    checks.

## Verification results

- `make check`: 128 tests and 3 doctests passed, along with formatting,
  Clippy, release builds, and CLI help checks.
- `make md`, `make man`, and `make audit` passed.
- Pseudo-TTY selection passed with natural key `8` and generated key `a`;
  generated-hint mode rejected `8` as expected.
- An isolated tmux server produced 18 bindings containing `--natural-hints`
  when enabled and none when disabled.
- Final read-only diff review reported no blocking findings.
