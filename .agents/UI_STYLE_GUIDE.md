# Sonar UI style guide

Applies to the desktop GUI and the shared Android/iOS UI. Keep the same visual hierarchy and action order across platforms, but adapt spacing and hit areas to the input method. The CLI has its own terminal styles.

## Color and typography

- Use `GuiPalette` from `src/gui_theme.rs` for surfaces, text, borders, and status colors. Use `accent` for selection and primary actions, `muted` for supporting text, and `hot` for destructive actions. Keep Reset Stats and its confirmation visually destructive.
- Text should have at least 4.5:1 contrast against what it actually sits on. Use `on_fill_color` for filled result and destructive modal buttons; test label/fill pairs across themes, including both appearances for each pair.
- Use the frontend's `MONO_FONT` for the wordmark, game data, and compact labels. The language picker is an intentional exception: use proportional text for both the selected value and the dropdown. Localize labels through `rust_i18n`.
- Use a vector Settings icon, centered in both axes inside its control. Check desktop pill alignment relative to the title bar separately from icon alignment inside the pill.

## Screens and actions

- **Difficulty:** Keep Custom and Stats centered as a pair.
- **Settings:** Keep the Language label on the left and the picker on the right in the same row. Show a flag for each language and a globe for Follow System, in both the trigger and the dropdown. Set control height separately from font sizing.
- **Themes:** Keep a full-width, two-column grid inside the page padding. Put a Light / Dark / Auto switcher with a neutral selected segment beside the Theme heading. Put a radio indicator and the paired theme names above each preview. Every pair previews light and dark with a diagonal split. Use an accent radio indicator and an accent preview border to show selection.
- **Settings, Stats, and Custom Level:** Fill the available width inside page padding. Put footer actions below the content, left-aligned and not sticky. Custom Level shows **Start, then Back**; Settings and Stats show only Back in the footer. Use the same secondary Back style on all three screens within each frontend. Keep Reset Stats in the Stats header.

## Mobile layout and motion

- Give touch controls a minimum 44 × 44 logical px hit area. Use `MIN_TOUCH_SIZE` and `touch_target()` where applicable. A visible icon or pill can be smaller than its hit area.
- Respect the status bar and bottom gesture area. Include `bottom_inset()` in bottom padding on scrollable pages so their final controls remain reachable.
- Honor reduced motion. When changing gameplay layout, keep the radar transition's landing geometry in sync with the playing screen.

## Review checklist

- Check light and dark appearances, a narrow mobile layout, and long localized labels. Confirm action order, touch targets, and icon alignment.
- Run the desktop tests and the mobile tests with `test-support`. Those cover regressions such as theme contrast and narrow layouts. For safe areas, font rendering, and visual alignment, also check the native UI on the affected platforms; compile checks are not visual checks.
