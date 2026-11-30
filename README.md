# slides.club for the desktop

Share a [slides.club](https://slides.club) presentation into **Zoom** or **Teams** as a clean
window: just the Slides, following you as you present, with no browser frame. (In **Google
Meet**, share the Audience view popup as a tab instead; you don't need this app.)

## Install

```sh
brew install --cask sneeu/tap/slides-club
```

For Macs with Apple silicon, on macOS 13 or later.

The app isn't signed by Apple, so the first time you open it macOS stops it:

1. When macOS says it can't verify slides.club, click **Done** (not Move to Bin).
2. Open **System Settings → Privacy & Security**, find "slides.club was blocked", and click
   **Open Anyway**. Confirm, then click **Open Anyway** once more.

The button is there for about an hour after you try to open the app. You only do this once.
`brew upgrade` keeps it up to date.

## Use

1. Present a Deck on slides.club.
2. In the Presenter view, click **Desktop app**. (It goes live if you aren't already.)
3. The app shows your Slides in a borderless window. In Zoom or Teams, share that window.

Or paste a Session link into the app's first screen. Move the window by dragging the Slide.
Don't minimise it while sharing: a minimised window stops updating in the call.

## Build from source

You need [Rust](https://rustup.rs) and [Bun](https://bun.sh) on macOS 13 or later.

```sh
bun install
bun run test            # the Rust tests
bun run build           # slides.club.app, in src-tauri/target/release/bundle/macos/
bun run build:preview   # "slides.club Preview", for preview.slides.club (installs beside it)
```

## Releasing

Bump `version` in `src-tauri/Cargo.toml`, then `bun run release`: it builds, zips and drafts the
GitHub Release, and prints the version and sha256 for the cask. Publish the draft, then put them in
[sneeu/homebrew-tap](https://github.com/sneeu/homebrew-tap)'s `Casks/slides-club.rb` (a copy is
in `homebrew/`).

A build is fixed to its site at build time (`SLIDES_CLUB_ORIGIN`), and its link scheme comes from
its Tauri config (`tauri.preview.conf.json` for the preview app):
`bun run build:local` points the preview app at a local slides.club on `http://localhost:8787`.
See [CONTRACT.md](CONTRACT.md) for what the app and slides.club agree on.

## Licence

MIT. slides.club itself is a separate, private project.
