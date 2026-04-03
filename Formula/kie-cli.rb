class KieCli < Formula
  desc "KIE AI CLI"
  homepage "https://github.com/radjathaher/kie-cli"
  version "0.1.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/radjathaher/kie-cli/releases/download/v0.1.0/kie-cli-0.1.0-darwin-aarch64.tar.gz"
      sha256 "92f775ff948f3caa6b6902bee72f920f1221e83dc083062d27c6c4dcb5711a4a"
    else
      odie "kie-cli is only packaged for macOS arm64"
    end
  end

  def install
    bin.install "kie"
  end
end
