# UI

The look is a bottle shelf at night: pure black, one soft lamp from above, wooden shelves, glass bottles, amber liquid. Every task is a bottle. Cozy, small and quiet.

## Pictures
- `personal/design/*.png`: the finished look, 1288x720 at double size. These win over everything else in this file.
- `personal/reference/look/*.html` with `look.css`: the exact markup behind each picture. Open the one screen you are building for sizes, bottle paths and gradients. Values there are a reference, port them into tokens and CSS modules. Bottle markup repeats, read one bottle only.
- `docs/design/old` and `personal/design/old`: the first, blue look. Use them only for what a screen without a new picture contains (setup, papers, review, unlock, inbox), never for colour, font, size or layout style.
- Names, numbers and dates in the pictures are examples. Never copy them into code or tests.

## Colour
| token | amber, the default | use |
|---|---|---|
| accent | #e6b06a | main button, active text, liquid top |
| accent-light | #f3cf96 | top of the liquid, lit cap |
| accent-deep | #b06a28 | bottom of the liquid, back wave |
| on-accent | #2a1804 | text on the accent |
| tint | rgba(230, 176, 106, 0.13) | soft buttons, picked chips |
| glow | 230, 165, 85 | lamp and halo |
| mark | #e08a72 | papers, marked dates, due soon, locked |

Shared by every colour: background #000000, text #f1e9df, secondary text #a3968a, list text #b8ab9d, faint text #8f8373, line #2c241c, sheet #120e0a with border #2a2119, tag #1a130c, wood `linear-gradient(180deg, #6b4c30, #3d2a1a 60%, #22170e)`, cap #4b3a2a #8a6a4a #38291c, deadline cap #6b3226 #c76f58 #54251c.

Settings has Colour with four choices. Only the accent group changes, set by one attribute on `html`:

| | accent | light | deep | on | tint | glow | mark |
|---|---|---|---|---|---|---|---|
| Amber | #e6b06a | #f3cf96 | #b06a28 | #2a1804 | 230, 176, 106 | 230, 165, 85 | #e08a72 |
| Sage | #b3c79a | #cfdfb6 | #6d8a5a | #172010 | 179, 199, 154 | 215, 185, 120 | #e6b06a |
| Blue | #8cc9de | #bfe4f0 | #3f8ba6 | #06222c | 140, 201, 222 | 140, 190, 220 | #e6b06a |
| Rose | #e39a86 | #f5c4b5 | #a85a48 | #2a0f08 | 227, 154, 134 | 230, 150, 120 | #e6b06a |

Gradients are allowed in four places only: lamp, liquid, wood and caps. No blur, no glass panels. The only shadow is the one under a shelf. The background is black at the edges of the window, so the lamp fades out fully.

## Type
Quicksand, variable, bundled from npm. Weights 500 and 600 only, never 400 (too thin on black) and never 700.

| part | desktop px, weight |
|---|---|
| screen title | 20, 500 |
| sheet title | 17, 500 |
| Strevo in the bar, section title | 14, 500 |
| task name | 12.5, 500 |
| body, text field | 11.5, 500 |
| tabs, main button | 11, 500 and 600 |
| details, chips, soft buttons | 10.5, 500 and 600 |
| focus timer | 37, 500 |

Nothing under 10.5 except the slot letter in the semester calendar. Quicksand has no equal width digits, so give each digit of a running timer its own fixed box, or it will jitter. Line height 1.45.

## Components
- **Bottle**: one inline SVG component with seven shapes: `rounded`, `round`, `tall`, `squat`, `oval`, `small`, `flask`. Sizes at scale 1 (body width x body height, corner, cap width x height): rounded 92x140 26 30x26, round 108x130 54 30x24, tall 74x168 14 32x30, squat 104x118 18 46x20, oval 84x146 34 26x28, small 80x112 22 34x20, flask 88x150 8 24x34. Heights include cap and neck. Liquid is clipped by the inner glass, has a wave and reaches the bottom. Outline stays about 1.25 px at every scale. Highlight: one thin curve that follows the inside of the glass at the top left corner, 1.5 px wide, white at 14 percent at its strongest, fading to nothing at both ends. Never a straight bar. The liquid is drawn in front of it. A bottle drawn under 60 px wide has no highlight. This is the same for all seven shapes on desktop and phone, and wins over the pictures. Gradient and clip ids come from `useId`.
- **Which shape**: deadlines are always `flask` with the red cap, workouts `oval`. Habits take rounded, round, tall, squat, small in turn by their place in the user's habit list, so a habit keeps its shape every day. One off tasks are `rounded`. The rule sits in one small function, with no habit names in it.
- **Shelf plank**: 10 px high, 3 px corner, wood gradient. Bottles stand on it, touching it. Labels hang under it. It replaces cards and divider lines.
- **TaskBottle**: replaces TaskRow. Bottle, name, one line of detail, centred in a 190 px slot. A click anywhere on the slot pours or takes back, as the row did. Fill is 0, half or full. The next task has the lit cap, the halo and an accent name. A poured name turns to secondary text and its detail says Poured. New is a small tint word after the name.
- **Slot actions**: on hover or keyboard focus, three small controls appear under the label: Half, the timer (only when the task has one) and three dots with the same menu as before. The space is always kept so nothing moves. Right click still opens the menu at the pointer.
- **Tag**: tint block with 9 px corners for a class. Hangs from a plank by a 1 px line. A cancelled class is struck through and faint.
- **Buttons**: main is an accent pill 34 high, one per screen at most. Soft is a tint pill 28 high with accent text: Did it, Log weight, It's a holiday. Plain is secondary text: Half, Cancel, Look back. Never a solid bright button inside a list.
- **Chip** 28 high, outline, picked is tint with accent text. **Text field** 36 high pill. **Sheet** 460 to 500 wide, 22 corner, focus trap. **Toast** and **Menu** use the sheet colours.
- Small controls keep a 28 px high target on the desktop at least, through padding.
- YearStrip: 7 px boxes with 2 px corners, 9.9 px apart, filled from the bottom by the day's fill in the accent. Papers outlined in mark, marked dates filled with mark, today outlined in text colour. Hover shows date and percent.

## Layout
- Content column 1000 px wide, centred. Same left edge on every screen. Title top left with one quiet line under it, the one action top right on the same row.
- Window at least 1024x700. With more than 780 px of height, content keeps its size and starts lower, up to 40 px. In a window wider than 1500 px the column grows to 1180 and bottles to 1.15. No horizontal scroll, ever. Scrollbars thin and brown.
- **Gaps around a shelf**, on Today, Workout, Shelf, Missed and Parked. They are the tokens `--gap-title`, `--gap-label` and `--gap-shelf`, never numbers per screen, and they win over the pictures.
  - At least 32 px between the bottom of the title row, main button included, and the cap of the tallest bottle on the first shelf.
  - 12 px between the bottom of a plank and the name under it.
  - At least 28 px between the last line of labels, with the space kept for the hover controls, and the caps on the next shelf.
  - A shelf is as high as its tallest bottle. When the window is too short the page scrolls. The gaps are never squeezed.
- **Bar**: 44 px, transparent over the lamp, no line under it. Strevo, tabs, date, round + button, settings icon, window buttons. Active tab is a faint pill. It is the title bar: empty parts drag, double click maximizes, buttons never drag. The + and settings icons have names for screen readers and tooltips. Window buttons 42 px wide, full height, hover faint, close turns `#c42b1c` with a white icon.
- When content scrolls under the bar, the bar gets a solid black background that fades in.
- Setup and loading show the same window buttons on an empty bar. A sheet never covers the bar. Every close goes through `closeWindow` in `src/window.ts`.

## Screens
- **Today**, top to bottom: greeting by time of day with the name, one line from the view, the next button. Task shelf. Reward shelf with three small bottles, name and progress. Class tags with free time and the holiday button, only on days with classes. Year strip left, due and goals right.
  - Up to 6 tasks: one shelf at scale 1, or 0.86 when there are classes. Seven or more: two shelves at 0.62, split evenly, first half on top. Over 12: a third shelf, and the page scrolls.
  - Everything the old Today showed stays: headline, new line, drop line, skipped line with Bring back, Sunday look back, exam card, note, reminder, cost, countdown, claim. Short ones share the quiet line under the title or sit under the shelf as one quiet line. The exam card takes the place of the class tags, with mark text.
  - The main button is the next task, then Open or Start for a full bottle, then the countdown.
  - Clicking a reward bottle opens its wishes.
- **Timetable, week**: day names on the plank, classes hang from it as tags, the chosen day in accent. The panel on the right as in the picture. **Semester**: four months, class days as brown blocks, papers in accent with the slot letter, lab exams outlined in mark, free days plain numbers.
- **Workout**: seven bottles for the week, label under each. Below it three parts in a row: Your weight, Gym log, Plan with Claude.
  - Weight: line 1.8 px in the accent, last point as a dot, goal line dashed in `--line-strong`, no axes. Pointing at the line shows that day. Under two entries one quiet line takes the place of the chart.
  - Gym log: one row per exercise with today's sets in the accent, or the last ones. While locked the rows are faded and the line under the title is in mark. A row opens its sheet: plan, last time, new set, sets of the day, then the days before.
  - Unlocking and locking are plain buttons under the gym log, both with a confirm.
- **Food**: five bottles at 0.86, one shape per meal, full or empty, the next one lit. Names of logged meals step back to secondary text. Below: For dinner with three rows (small bottle, name, reason and foods, numbers, Change, Had it) and Show others, and Today so far on the right with three 3 px lines, the lowest amount and the note about estimates. Then the usual foods as chips, ending in All foods, with Your targets and Update with JSON as plain buttons on the same line as the title. The main button logs the next meal.
  - The log sheet: search, chips, one row per food with minus and plus in its own step, the total in a tint box, Save and Save as a meal. Taking every food out takes the meal back.
  - What changes: grouped lines, the old number in `--text-3`, the new one in the accent. The same list shows a suggestion from Claude.
- **Shelf**: three large bottles with their wish lists below. The first four wishes show, then See all, which opens the wishes sheet. A round mark picks the wish. Things you enjoy sit at the bottom as chips.
- **Missed**: small bottle, name and cost per row, then Half and Did it. This week as a shelf of seven small bottles. Goals on the right.
- **Parked**: ideas as empty corked bottles, three to a shelf.
- **Inbox**: one plank per find with an empty bottle, kind in the accent, title, detail, who left it and when it is due. The tab shows only when there is a find, an inbox folder or Claude is on. A link shows its full address in a sheet before it opens.
- **A week from Claude**: Now and After side by side for seven days, changed days in the accent, "Use this week" and "Keep mine".
- **Add, Settings and all other sheets**: see the two pictures. Settings lists only what works today. LeetCode, Claude and Inbox folder rows sit after Your habits. Last come Updates with its weekly switch (Windows, the phone gets a link to the download page), Count me with the exact message under it (only in a build with a counter), Feedback and About with Privacy, Licences and Delete everything.
- **Can Strevo count you**: a small sheet. Yes and No are two soft buttons of the same width, neither is gold.
- **Delete everything**: says what goes. Keep it is first and focused, then Save a copy first, and the delete itself is the plain button.
- **Licences**: a list of parts, one opens at a time to show its text in the small mono box.
- **Focus**: one large round bottle on a short plank, time inside the glass above the liquid. Text over liquid uses on-accent and stays in the upper half of the liquid.
- **Kind of day**: without a timetable, Today has one line under the reward shelf: the question, Busy, Free and Light as chips, and one sentence. The tab Timetable is called Week and shows seven bottles on a plank with the amount, the session and the three chips under each.
- **Made for you**: three numbered steps, no cards. The note about the photos is in mark. The request opens in the same box as the Claude settings.
- **Setup, look back, unlock, time up, exam, import, tray panel**: same parts, same sizes, same bar.

## Notifications (Windows)
Drawn by Windows, so its font and colours apply. Never draw our own window for this.
- Nudge: title "Hi {name}, we have work to do", one line of text, buttons Start and In 30 min.
- Timer end: title "Time's up", one line of text, button Open Strevo.
- Long duration, the default Windows sound, `brand/windows/256x256.png` as the icon.
- Settings, under the nudge minutes: one line and an Open Windows settings button, only while notifications are off.

## Phone
Same look, own scale, never a stretched desktop screen. Pictures `phone-*.png` at 390 px wide. Text is a little larger than in the pictures, for reading at arm's length. CSS px:

| part | size, weight |
|---|---|
| screen title | 18, 500 |
| date at the top | 14, 500 |
| section title | 14, 500 |
| task name, body, buttons | 13, 500 and 600 |
| detail line | 11.5, 500 |
| bottom bar label | 10.5, 500 |
| focus timer | 37, 500 |

- Side padding 22. Three bottles to a shelf at 0.78, more shelves below. The next button sits above the bottom bar, 44 high.
- Small to look at, easy to hit: every control has a 48 px touch area through padding around it.
- Food: five rows with a small bottle, the energy of a logged meal, Log, or Had it for a usual one, then the plank, the three lines and the suggestions. Tapping a suggestion opens it to change. Today has one Food line while a meal is open.
- Long press on a bottle opens a bottom sheet with Half, timer and the menu. Wishes and Your habits are full height sheets.
- Bottom bar: Today, Week, Workout, Shelf, More, each with a 20 px line icon, 1.5 px stroke. Icon paths are in `phone.html`. More holds Food (while it is on), Inbox (phase 6), Missed, Parked, Semester, Your habits and Settings.
- Respect safe areas, status bar and gesture bar. Status bar black with light icons.
- Follow the system font size, but cap the scale at 1.15, and test at the phone's setting and at the largest one.
- Check at 360, 390 and 412 px wide.

## Motion
| what | how |
|---|---|
| pour | a drop falls into that bottle, liquid rises 700 ms, ease out |
| reward bottle | rises with it, 150 ms later |
| wave | slow, only in the next task, the reward bottles and Focus, only while visible; 12 small steps a second on a shelf and 30 in Focus, so an open window stays quiet on the processor |
| full day | the day reward's cap lifts and tilts, a few mist dots, once |
| next task changes | halo moves with a 400 ms fade |
| change tab | 12 px rise and fade, 250 ms |
| shelf | bottles follow each other by 40 ms, first load only |
| sheet | 28 px rise, 300 ms |

Animate transform and opacity only, apart from the liquid height. Stop everything when the window is hidden. With reduced motion, no movement at all.

## States every screen needs
Empty (an empty shelf with one line and the + button), loading over 200 ms, error in one sentence with a retry, long names (60 characters: two lines in the slot, then cut with the full name in a tooltip), 1, 6, 7 and 12 tasks in one day, first day of use with no history.

## Accessibility
Contrast at least 4.5 to 1 in all four colours, checked by a test over the tokens. Real buttons and labels. A task bottle is a button with `aria-pressed` false, mixed or true and a name such as "LeetCode, one problem, 30 ml". Reward bottles have a text value. State is never shown by colour alone: fill level, words and the red cap shape carry it. Full keyboard use, with a visible focus ring in the accent.
