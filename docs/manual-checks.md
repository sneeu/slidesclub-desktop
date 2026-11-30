# Checking the window by hand

What can't be tested automatically: the window's behaviour (plans: phase 6). Run through this with
a live Session, and record the date and result at the bottom.

Build the preview app against a local slides.club (`bun run build:local`), start `bun run dev` in
slides.club, present a Deck, and click **Desktop app** in the Presenter view.

1. **Opens:** the app shows the Slide in a borderless 1280×720 window, centred the first time.
2. **Never on top:** click the Presenter view; it comes in front of the app's window.
3. **Drag:** dragging anywhere on the Slide moves the window.
4. **Controls:** moving the mouse shows the bar; it fades after 2 seconds, with the pointer.
   - 1280×720 and 1920×1080 resize the window.
   - After resizing it by hand, Fit 16:9 makes it 16:9 again, keeping the width.
   - Full screen takes it to macOS full screen; Esc leaves it.
5. **Remembers:** move and resize it, end the Session, present again and click Desktop app: it
   reopens in the same place and size.
6. **Cmd-W** closes the Slide window and shows the first screen; **Cmd-Q** quits.
7. **Dock and menu bar:** the app has a Dock icon, and the menu bar shows its menu when it's in
   front.
8. **Session ends:** stopping live shows "This Session has ended." for a moment, then the first
   screen.
9. **First screen:** pasting a Session link opens it; pasting anything else says "That isn’t a
   Session link."

## Results

| Date | Checked by | Result |
|---|---|---|
| 2026-11-30 | John | All pass. Cmd-W didn't close the Slide window (borderless); fixed, then confirmed by keystroke. |
