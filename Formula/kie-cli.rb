class KieCli < Formula
  desc "KIE AI CLI"
  homepage "https://github.com/radjathaher/kie-cli"
  version "0.1.1"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/radjathaher/kie-cli/releases/download/v0.1.1/kie-cli-0.1.1-darwin-aarch64.tar.gz"
      sha256 "cc8efc9e49aa6aee9b43e42bee6efa983eeb8e9f46e306945eb7bba985f50997"
    else
      odie "kie-cli is only packaged for macOS arm64"
    end
  end

  def install
    bin.install "kie"
  end
end
