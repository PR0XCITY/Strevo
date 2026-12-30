# UI

Match the PNGs. `docs/design` is the public version, `personal/design` the owner's. PNGs are about 0.72 scale of a 1280 px wide window, phone screens are 1:1 at 390 px. For exact sizes search `reference/markup.html` for the screen's heading.

## Tokens
In `reference/tokens.css`. Pure black everywhere for AMOLED. One blue for action and liquid, orange only for exams, warnings and the week bottle. No gradients, no shadows, no glass effects.

Font Red Hat Display 400, 500, 600, 700. Body 15 px on desktop, smallest 13 px. The phone has its own smaller scale, see Phone. Numbers use tabular figures in the timer.

## Components
- **Bottle**: cap, neck, rounded glass, liquid with a moving wave. Sizes: today 214x288, setup and focus larger, shelf in three shapes (rounded, round, square), mini for weeks. The liquid is clipped by the inner glass and touches the bottom. The number stays readable over glass and liquid.
- **TaskRow**: drop icon, name, one line of detail, ml or Poured or Half. The whole row toggles.
- **Focus button** on a row: a 16 px timer icon before the ml, only on tasks of today that take time and are not poured.
- **Row menu**: three dots just outside the right edge of the row, in the gap, so nothing in the row moves. Shown on hover and focus. A right click opens the same menu at the pointer. 224 px wide, 44 px rows, arrows and Escape work. On the phone a long press opens it.
- **Skipped line**: one quiet 14 px line under the list, each name with Bring back, then a short note when a further skip still counts.
- **Wishes sheet**: opens from a bottle. 64 px rows with a round pick mark, name, one quiet detail line and the row menu (Edit, Move up, Move down, Delete). Delete asks inside the row. While the bottle is full a warm line says so and the picked wish has no Edit or Delete. A small Enjoyed list sits at the bottom. The same wish fields are used in + Add, Reward. On the phone it is a full height sheet.
- **Empty bottle**: "Add something worth filling this for" in place of the name, in quiet text. On Today it is a blue text button that opens the list.
- **Stepper**: minus, number, plus. Used for minutes and ml.
- **YearStrip**: 365 boxes in week columns, filled from the bottom by the day's fill. Orange outline for papers, orange fill for marked dates, white outline for today. Hover shows date and percent.
- **Chip**, **Sheet** (modal with focus trap), **Button** (primary, outline, plain).

## Layout
- Desktop minimum 1024x700, three columns on Today, year strip at the bottom. Between 700 and 1024 wide, stack to two columns. No horizontal scroll, ever.
- Scrollbars are thin and dark.
- Desktop has no Windows title bar. The header is the title bar, one row with nothing above it: Strevo, tabs, date, Settings, + Add, then minimize, maximize and close touching the top and right edges. It stays in place while the screen below scrolls.
- Window buttons: 46 px wide, full header height, square, 1 px line icons in the muted text colour. Hover is a faint lighter background, close turns `#c42b1c` with a white icon. Maximize becomes restore when maximized.
- Empty parts of the header drag the window, a double click maximizes. Buttons never drag.
- Under 1016 px wide the tabs move to a second line below the bar, so they never reach the window buttons.
- Setup and the loading screen have the same buttons on an empty bar. Sheets show them above the dim layer, and a sheet never covers the bar.
- Every close goes through `closeWindow` in `src/window.ts`. It raises the same close request as Alt + F4. The phone shows none of this.

## Notifications (Windows)
Drawn by Windows, so its font and colours apply. Never draw our own window for this.
- Nudge: title "Hi {name}, we have work to do", one line of text, buttons Start and In 30 min.
- Timer end: title "Time's up", one line of text, button Open Strevo.
- Long duration, the default Windows sound, `brand/windows/256x256.png` as the icon.
- Settings, under the nudge minutes: one line and an Open Windows settings button, only while notifications are off.

## Phone
Quiet and compact, never a stretched desktop screen. Sizes at 390 px wide, in CSS px:

| part | size, weight |
|---|---|
| screen title | 20, 500 |
| date at the top | 16, 600 |
| headline beside the bottle | 17, 500 |
| section title | 15, 600 |
| task name, body, buttons | 13.5, 600 for names |
| detail line, status | 12, 400 |
| bottom bar label | 10.5, 600 |
| number in the bottle | 26, 600 |
| focus timer | 46, 600 |

- Side padding 20. Task row about 50 high, workout row 52. Main button 46 high, small buttons and chips 34, text field 44.
- Small to look at, easy to hit: every control still has a 48 px touch area through padding around it.
- Bottle 92x116 on Today, 72x86 on Shelf, 188x212 in Focus.
- Bottom bar: Today, Week, Workout, Shelf, More, each with a 20 px line icon, 1.5 px stroke. Icon paths are `PI` in `reference/logic.js`. Only the active one is blue.
- More holds Inbox, Missed, Parked and Settings. The next button sits above the bar.
- Respect safe areas, status bar and gesture bar. Status bar black with light icons.
- Android enlarges WebView text with the system font size. Follow it, but cap the scale at 1.15 so the layout holds, and test at the phone's current setting and at the largest one.
- Check at 360, 390 and 412 px wide.

## Motion
| what | how |
|---|---|
| liquid rises | 700 ms, ease out |
| wave | slow, continuous, only while the window is visible |
| tick a task | a drop falls into the bottle, count bumps |
| full day | cap lifts and tilts, a few mist dots, once |
| change tab | 12 px rise and fade, 250 ms |
| list | rows follow each other by 40 ms, first load only |
| sheet | 28 px rise, 300 ms |

Animate transform and opacity only, apart from the liquid height. Stop everything when the window is hidden. With reduced motion, no movement at all.

## States every screen needs
Empty, loading over 200 ms, error in one sentence with a retry, long names (60 characters), 12 tasks in one day, first day of use with no history.

## Accessibility
Contrast at least 4.5 to 1. Real buttons and labels. The bottle has a text value such as "30 of 130 ml". State is never shown by colour alone. Full keyboard use.
