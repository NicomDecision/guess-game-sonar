# НЕБОЩИТ — visual rules (replaces Sonar UI style guide)

Read docs/design/DESIGN_HANDOFF.md and the eight current reference PNGs (01–08) in docs/design/final/ before touching GUI. These approved reference images and assets/neboshchyt/theme/layout_tokens.json govern visual acceptance; existing legacy rendering code is not a design authority.

- Desktop and mobile: same centered portrait content layout; platform safe areas and input adapters only. Use a 430 logical px max-width column, 16px padding, 12px gaps. Responsive shrink and scrolling; never clip controls.
- Use semantic GuiPalette with the eight existing palettes and verify contrast >= 4.5:1. Align semantic color values with assets/neboshchyt/theme/tokens.json; retain system appearance modes.
- Neboshchyt Pixel for brand, headings and big statuses; legible shared body/number typography. Use supplied PNG pixel icons and themed branding/skyline instead of Unicode approximations; preserve nearest-neighbor art.
- Home: logo, skyline, four mission cards, custom + stats footer. Gameplay: header back/title/targets, responsive radar up to 340 px, meter, range/history, numeric grid. Result: static unique damaged sprite rating with wrap/scroll, no five-target cap.
- Settings: language, appearance, two-column palette cards, only supported settings; Stats: new mission data and records; Custom: validated target count, range, shared attempts, movement, timer.
- Splash: standalone visual route, minimum 700 ms from first displayed frame in normal motion; wait for both data and minimum display. Mission selection opens gameplay directly (no Mission Intro screen or phase); the mission timer starts after the first rendered active gameplay frame. Transitions last 150–200 ms and do not block interaction. No waiting in reduced motion beyond a single static splash frame.
- Respect >=44px touch targets, OS insets, keyboard navigation, four locale key sets, reduced motion and app lifecycle. Share tokens, do not force identical physical pixels across DPI.
- Never embed reference screenshots as UI. Screenshot all eight states on desktop and mobile, compare to references, and report unverified states explicitly. cargo check is not visual acceptance.
