# Attention

Component craft is care for the user's attention across every state, keystroke, pointer gesture, and formatted number. Every desktop (`meridian-egui`) and web component honours this contract alongside `chrome.md` and `speed.md`.

## Five complete states

Every data-driven or asynchronous component designs all five states explicitly:

- **Loading:** Render a layout-matched calm skeleton while toolbars and navigation remain live. Honour the `100ms` delay (`motion::SHIMMER_DELAY_MS`, `--m-motion-shimmer-delay`) before starting shimmer motion so fast local work never flashes.
- **Empty:** Present a centred, inviting next move (quiet icon, plain title, one-sentence next step, and primary action) rather than a bare blank rectangle.
- **Active / Running:** Show at most one eye-guiding motion cue per visual area. Lock card and header dimensions across states so entering or leaving a running state causes zero layout jump (`0px` shift).
- **Settled / Done:** Morph status indicators in place (for example, spinner to check mark with rolled-up duration) without reshuffling surrounding layout.
- **Error / Incomplete / Skipped:** Explain the condition inline and keep the recovery action in place. Skipped paths step back with quieter ink and a clear status label or strike while keeping at least `4.5:1` readability wherever text carries unique meaning.

## Keyboard and pointer mastery

- **Single Tab stop per collection:** Graphs, spines, menus, toolbars, segmented strips, and long lists use roving focus so arrow keys walk items and `Home` / `End` jump to ends. A forty-node graph or list is one Tab stop, never forty.
- **Strict `Escape` unwind stack:** Pressing `Escape` dismisses exactly one layer at a time, in order: active drag, picker or menu, open popover or tooltip, inspector or settings drawer, bottom panel, and finally selection. Every dismissed layer restores focus to its exact trigger rather than dropping focus to the window root or `document.body`.
- **Keyboard-only focus rings:** Focus rings appear on keyboard navigation (`:focus-visible` on the web; keyboard-navigation focus in `egui`), never as lingering boxes after a pointer click. Focused graph edges thicken with an accent halo rather than a bounding box.
- **Direct manipulation:** Canvas panning (middle-drag, two-finger scroll/trackpad pan, background drag) works smoothly without interfering with command-palette shortcuts. Resizable splitters show a clear hover affordance, support keyboard arrow resizing, and double-click back to their default width.

## Micro-formatting discipline

- **Truncate cleanly:** Clipped names show an ellipsis and reveal their full text on hover (`tooltip` or `hover_card`). File names preserve their extension when shortened.
- **Tabular numerals everywhere:** Counts, row totals, metrics, and durations align on tabular figures (`tnum`) with thousands separators where appropriate.
- **Consistent durations:** Format elapsed times predictably as `184 ms`, `1.42s`, `2m 05s`, and `1h 02m`.
- **Polite live announcements:** Announce live run transitions once per step completion or failure (`aria-live="polite"` / assistive status updates), never per animation frame.

## Motion and performance contract

- **Bounded grammar:** Extend `speed.md`'s deceleration curves (`cubic-bezier(0.22, 1, 0.36, 1)` on CSS; `ease_out_cubic` in Rust) and six timing tiers (`120 / 160 / 180 / 200 / 215 / 320 ms`) to live edge-flow pulses, gentle view-glide without jarring zoom changes, and spinner-to-check settlement morphs.
- **Reduced-motion parity:** Under `prefers-reduced-motion: reduce` or `MotionSettings { reduced_motion: true }`, every transition snaps immediately on frame zero, shimmers and skeletons hold a static tint, and animated edge or card traces render as steady rings with zero glide or pulse.
- **Zero idle repaints:** Settled desktop components stop calling `request_repaint()` once `t >= 1.0`. Ambient canvas flow indicators stop immediately on window blur, modal open, and reduced motion.
