# Attention

Component craft protects the user's attention across every state, keystroke, pointer gesture, and formatted number. Every desktop (`meridian-egui`) and web component honours this contract alongside [chrome.md](chrome.md) and [speed.md](speed.md). Cite this page in review when a component ships an unhandled state, shifts layout during loading, breaks keyboard navigation, or repaints while idle.

## Five complete states

Every data-driven or asynchronous component designs all five states explicitly:

- **Loading:** render a layout-matched calm skeleton while toolbars and navigation remain live. Honour the `100 ms` delay (`motion::SHIMMER_DELAY_MS`, `--m-motion-shimmer-delay`) before starting shimmer motion so fast local work never flashes.
- **Empty:** show a centred next move (quiet icon, plain title, one-sentence next step, and primary action) rather than a bare rectangle.
- **Active / Running:** show at most one eye-guiding motion cue per visual area. Lock card and header dimensions across states so entering or leaving a running state causes zero layout jump (`0px` shift).
- **Settled / Done:** morph status indicators in place (for example, spinner to check mark with rolled-up duration) without reshuffling surrounding layout.
- **Error / Incomplete / Skipped:** explain the condition inline and keep the recovery action in place. Skipped paths step back with quieter ink and a clear status label or strike while keeping at least `4.5:1` readability wherever text carries unique meaning.

## Keyboard and pointer mastery

- **Single Tab stop per collection:** graphs, spines, menus, toolbars, segmented strips, and long lists use roving focus so arrow keys walk items and `Home` / `End` jump to ends. A forty-node graph or list is one Tab stop, never forty.
- **Strict `Escape` unwind stack:** pressing `Escape` dismisses exactly one layer at a time, in order: active drag, picker or menu, open popover or tooltip, inspector or settings drawer, bottom panel, and finally selection. Every dismissed layer restores focus to its exact trigger rather than dropping focus to the window root or `document.body`.
- **Keyboard-only focus rings:** focus rings appear on keyboard navigation (`:focus-visible` on the web; keyboard-navigation focus in `egui`), never as lingering boxes after a pointer click. Focused graph edges thicken with an accent halo rather than a bounding box.
- **Direct manipulation:** canvas panning (middle-drag, two-finger scroll or trackpad pan, background drag) works smoothly without interfering with command-palette shortcuts. Resizable splitters show a clear hover affordance, support keyboard arrow resizing, and double-click back to their default width.

## Micro-formatting discipline

- **Truncate cleanly:** clipped names show an ellipsis and reveal their full text on hover (`tooltip` or `hover_card`). File names preserve their extension when shortened.
- **Tabular numerals everywhere:** counts, row totals, metrics, and durations align on tabular figures (`tnum`) with thousands separators where appropriate.
- **Consistent durations:** format elapsed times predictably as `184 ms`, `1.42s`, `2m 05s`, and `1h 02m`.
- **Polite live announcements:** announce live run transitions once per step completion or failure (`aria-live="polite"` or assistive status updates), never per animation frame.

## Motion and performance contract

- **Bounded grammar:** extend [speed.md](speed.md)'s deceleration curves (`cubic-bezier(0.22, 1, 0.36, 1)` on CSS; `ease_out_cubic` in Rust) and six timing tiers (`120 / 160 / 180 / 200 / 215 / 320 ms`) to live edge-flow pulses, gentle view-glide without jarring zoom changes, and spinner-to-check settlement morphs.
- **Reduced-motion parity:** under `prefers-reduced-motion: reduce` or `MotionSettings { reduced_motion: true }`, every transition snaps immediately on frame zero, shimmers and skeletons hold a static tint, and animated edge or card traces render as steady rings with zero glide or pulse.
- **Zero idle repaints:** settled desktop components stop calling `request_repaint()` once `t >= 1.0`. Ambient canvas flow indicators stop immediately on window blur, modal open, and reduced motion.

## Evidence

[ADR 0010](../decisions/0010-speed-budgets-as-policy.md), [ADR 0011](../decisions/0011-desktop-component-code-and-the-licence-firewall.md), and [ADR 0013](../decisions/0013-square-chrome.md). `meridian-egui/tests/motion.rs` verifies reduced-motion snapping and zero idle repaints at `t >= 1.0`, and `meridian-design/tests/chrome_gate.rs` verifies contrast floors across every state and surface.
