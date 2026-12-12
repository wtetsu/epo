class Epo < Formula
  desc "Handy epoch converter"
  homepage "https://github.com/wtetsu/epo"
  version "1.1.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/wtetsu/epo/releases/download/v1.1.0/epo_macos_arm_v1.1.0.zip"
      sha256 "3dc45988f167f9a85ec0100591f3972a84256f9b407b5f0d68aad55545e13226"
    end
    on_intel do
      url "https://github.com/wtetsu/epo/releases/download/v1.1.0/epo_macos_amd_v1.1.0.zip"
      sha256 "3ba6ab17b5a81541e37956906f2869c891129822837b57485a878b788e246c9b"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/wtetsu/epo/releases/download/v1.1.0/epo_linux_v1.1.0.zip"
      sha256 "a7037339486940be394ccc8b7f0c16d188ee49f07303a9be6b9e2d279bb77b48"
    end
  end

  def install
    bin.install "epo"
  end

  test do
    assert_equal "0 1970-01-01T00:00:00+0000\n", shell_output("#{bin}/epo -p 0 Greenwich")
  end
end
