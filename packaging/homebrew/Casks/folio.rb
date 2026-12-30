cask "folio" do
  version "0.1.9"

  on_arm do
    sha256 "debbff4b7485b5e32b03400ae53a9df246f7c7b2ef5a6564b19602570a0f5faa"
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
