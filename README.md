# LumaBeam

**Beam your iPhone, iPad or Mac onto your Linux PC's screen.** The sister app of LumaCast, with the same window.

LumaBeam is compatible with AirPlay. The receiving is done by [UxPlay](https://github.com/FDH2/UxPlay), a
separate free program that LumaBeam starts, sets up and follows, so no terminal is needed.

![LumaBeam's window: the name to choose on your iPhone or Mac, and how to connect](docs/lumabeam.png)

## Install

For Linux on a normal 64-bit PC (x86_64). Made on Ubuntu 26.04 with UxPlay 1.73. It needs glibc 2.39 or newer; older
versions of UxPlay are untested. No password is needed for LumaBeam itself.

1. Download `lumabeam-<version>-linux-x86_64.tar.xz` from [Releases](https://github.com/Hojokaiser/lumabeam/releases/latest) and unpack it.
2. In the unpacked folder, run `./install.sh`. LumaBeam is then in your apps menu.

`./install.sh --remove` takes it off again.

LumaBeam is in English. Device names in other scripts, such as Chinese, Japanese, Thai or Arabic, use the fonts of your
system. If you see empty boxes instead of letters, install the fonts for your language; on Ubuntu and Debian for example
`sudo apt install fonts-noto-cjk` for Chinese, Japanese and Korean, or `fonts-noto-core` for most others.

The program is stored compressed (about 3 MB). It unpacks into memory each time it starts, which needs `xz`; nearly every
Linux has it.

## Use it

1. Open LumaBeam. If UxPlay is missing, press **Install UxPlay** (Ubuntu and Debian; the system asks for your password).
2. On the iPhone, iPad or Mac, on the same network: **Control Center › Screen Mirroring**, then choose the name LumaBeam shows.
3. The picture opens in its own window. **F11** in that window switches full screen on or off.

## If something doesn't work

| Problem | Try |
|---|---|
| The name isn't in the list | Same network on both? Open the bar at the top: every line should be ticked. With a firewall, switch on **Fixed ports** and open the ports it lists. |
| No picture | **Picture window**: OpenGL or Automatic. |
| Broken or green picture | **Software decoding** on. |
| Black picture in a video app | The video is copy-protected (Netflix and others). That can't be shown. |

Settings, the device key and remembered devices are in `~/.config/lumabeam`.

## Build it yourself

    ./build.sh
    ./install.sh
    ./package.sh            # packs a release file in dist/

## State

First version. It starts and sets up UxPlay correctly, but **it has not been tested with a real iPhone, iPad or Mac yet**.
Reports are welcome in [Issues](https://github.com/Hojokaiser/lumabeam/issues).
The messages it reads are those of UxPlay 1.73.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE). The Inter font has its [own license](ui/fonts/LICENSE-Inter.txt).
The interface is made with [Slint](https://slint.dev) and is based on LumaCast's (MIT OR Apache-2.0).

AirPlay, iPhone, iPad and Mac are trademarks of Apple Inc. LumaBeam is not affiliated with or endorsed by Apple.
