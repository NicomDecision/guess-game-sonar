class GuessGameSonar < Formula
  desc "Number-guessing game with GPUI desktop and Ratatui terminal interfaces"
  homepage "https://github.com/NicomDecision/guess-game-sonar"
  url "https://github.com/NicomDecision/guess-game-sonar/releases/download/v__VERSION__/guess-game-sonar-macos"
  sha256 "__SHA256__"
  version "__VERSION__"
  license "MIT"

  def install
    bin.install "guess-game-sonar-macos" => "guess-game-sonar"
  end

  test do
    assert_match "guess-game-sonar", shell_output("#{bin}/guess-game-sonar --version")
  end
end
