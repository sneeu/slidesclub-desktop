# The contract with slides.club

This app shows pages from slides.club, whose code is private; the two agree on the few things
below. slides.club keeps the same shapes in `src/core/desktopBridge.ts`: change both together.

## Sessions

- A Session id is 22 characters of URL-safe base64: `[A-Za-z0-9_-]{22}`.
- The app shows a Session's Audience view at `<origin>/s/<id>/audience`. That page follows the
  presenter over the Session's socket, isn't counted as a Viewer, and shows only the Slide.

## Links

| Build | Origin | Opens |
|---|---|---|
| slides.club | `https://slides.club` | `slides-club://audience/<id>` |
| slides.club Preview | `https://preview.slides.club` | `slides-club-preview://audience/<id>` |

The Presenter view's **Desktop app** button opens these. A pasted `<origin>/s/<id>` (or its
`/audience` page, or the bare id) works too. Anything else, including another site, is refused.

## The bridge

The app injects `window.slidesClubDesktop.postMessage(message)` into the Audience view; the page
shows its window controls only when it's there. Messages, page → app:

| Message | Means |
|---|---|
| `{ "type": "size", "width": 1280, "height": 720 }` | make the window this size (also 1920×1080) |
| `{ "type": "fit" }` | snap the window to the nearest 16:9 size |
| `{ "type": "fullscreen" }` | toggle macOS full screen |
| `{ "type": "ended" }` | the Session has ended and the page has said so for a moment: the app closes the window, back to its first screen |
