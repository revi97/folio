cask "folio" do
  version "0.1.0"

  on_arm do
    sha256 "282280ccec1156250e18621d1649debd79b0e3614f70776377db23f7d9bdc771"
    url "https://github.com/revi97/folio/releases/download/v#{version}/Folio-macos-arm64.dmg"
  end

  on_intel do
    sha256 "<INTEL_DMG_SHA256>"
    url "https://github.com/revi97/folio/releases/download/v#{version}/Folio-macos-x86_64.dmg"
  end

  name "Folio"
  desc "Local-only media player and library with fine-paper editorial design"
  homepage "https://github.com/revi97/folio"

  app "Folio.app"

  postflight do
    # Clear quarantine flag so unsigned builds launch without Gatekeeper blocking
    system_command "/usr/bin/xattr",
                   args: ["-cr", "#{appdir}/Folio.app"],
                   sudo: false
  end

  zap trash: [
    "~/Library/Application Support/folio",
    "~/Library/Caches/folio",
  ]
end
