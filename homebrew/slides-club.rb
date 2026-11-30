cask "slides-club" do
  version "0.1.0"
  sha256 "54084ce9ccb926bcb5af115826e9b90c7b32223d9b6b7cb313d74767d90a326a"

  url "https://github.com/sneeu/slidesclub-desktop/releases/download/v#{version}/slides.club-#{version}-arm64.zip"
  name "slides.club"
  desc "Share a slides.club presentation into Zoom or Teams as a clean window"
  homepage "https://slides.club/desktop"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on arch: :arm64
  depends_on macos: ">= :ventura"

  app "slides.club.app"

  zap trash: [
    "~/Library/Application Support/club.slides.desktop",
    "~/Library/Caches/club.slides.desktop",
    "~/Library/WebKit/club.slides.desktop",
  ]

  caveats <<~EOS
    slides.club isn't signed by Apple, so macOS blocks it the first time you open it.
    When it says it can't verify slides.club, click Done (not Move to Bin). Then open
    System Settings → Privacy & Security, find "slides.club was blocked", and click
    Open Anyway. You only need to do this once.
  EOS
end
