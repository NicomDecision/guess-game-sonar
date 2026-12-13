cask "guess-game-sonar" do
  version "__VERSION__"
  sha256 "__SHA256__"

  url "https://github.com/NicomDecision/guess-game-sonar/releases/download/v#{version}/guess-game-sonar-macos"
  name "GuessGameSonar"
  desc "Number-guessing game with GPUI desktop and Ratatui terminal interfaces"
  homepage "https://github.com/NicomDecision/guess-game-sonar"

  binary "guess-game-sonar-macos", target: "guess-game-sonar"

  caveats <<~EOS
    This build is not signed or notarized, so macOS Gatekeeper may block the
    first launch. If that happens, clear the quarantine flag and retry:
      xattr -dr com.apple.quarantine "$(brew --prefix)/Caskroom/guess-game-sonar"
  EOS
end
