# LumaPort

**[Web page with pictures and downloads](https://hojokaiser.github.io/lumaport/)**

**LumaPort: a wireless port for your screen.** Shows your iPhone, iPad or Mac on your PC. For Linux, and as a test version for Windows. The sister app of [LumaCast](https://github.com/Hojokaiser/lumacast), with the same window. LumaCast receives from Android phones and Windows PCs (Miracast); LumaPort receives from Apple devices.

LumaPort is compatible with AirPlay. The receiving is done by [UxPlay](https://github.com/FDH2/UxPlay), a
separate free program that LumaPort starts, sets up and follows, so no terminal is needed.

Android phone or Windows PC? That's what [LumaCast](https://github.com/Hojokaiser/lumacast) is for. Each app has a line that opens the other.

![LumaPort's window: the name to choose on your iPhone or Mac, and how to connect](docs/lumaport.png)

LumaPort is free. If it's useful to you, you can [buy me a coffee](https://paypal.me/hojokaiser).

## Install

For 64-bit PCs. Download one of these from [Releases](https://github.com/Hojokaiser/lumaport/releases/latest); no commands needed:

- **`.flatpak`**: any Linux with Flatpak. Open the file with your software app and install it.
- **`.AppImage`**: one file, nothing to install. In its Properties, allow it to run as a program, then open it. Needs glibc 2.39 or newer.

**Windows 10 and 11: test version.** It has not run on a real Windows PC yet; please report how it goes.

- **`-windows-setup.exe`**: the normal installation, for your user only. Adds LumaPort to the Start menu; remove it in Windows' settings.
- **`LumaPortPortable_….paf.exe`**: in [PortableApps.com](https://portableapps.com) format. Keeps its settings and UxPlay in its own folder. Apple's Bonjour, which UxPlay needs, is still installed in Windows.

The files are not signed, so Windows may warn: **More info › Run anyway**. If the firewall asks about `uxplay.exe`, allow it on private networks.

### The parts that receive the picture

LumaPort is only the window. The receiving is done by other people's programs, which are **not included**. If they are
missing, LumaPort shows what they are and asks. Only if you agree does your own system download and install them from your
Linux distribution, and ask for your password.

| Program | What for | License |
|---|---|---|
| [UxPlay](https://github.com/FDH2/UxPlay) | Receiving | GPL 3 or later; parts LGPL 2.1 or later, MIT |
| [GStreamer](https://gstreamer.freedesktop.org) | Picture and sound | LGPL 2 or later; some plugins GPL 2 or later, MIT, MPL 1.1 |
| [FFmpeg](https://ffmpeg.org) | Decoding H.264, H.265 and AAC | LGPL 2.1 or later; most distributions build it as GPL 2 or later |
| libplist | Used by UxPlay | LGPL 2.1 or later |
| Avahi | Used by UxPlay | LGPL 2 or later |
| OpenSSL | Used by UxPlay | Apache 2.0 |

UxPlay contains code for Apple's FairPlay that was made by reverse engineering, without Apple's approval, and in some
countries and regions H.264, H.265 and AAC are covered by patents. Laws differ by country and region, so please check that
you're allowed to use these programs where you live. They come without warranty; the makers of LumaPort don't supply them
and accept no liability for them.

On Windows, LumaPort downloads [this build of UxPlay](https://github.com/mbologna/uxplay-windows), made by someone else, with
GStreamer and FFmpeg inside (GPL 3 or later), and Windows' own installer (winget) gets Apple's Bonjour. About 80 MB.

On Linux, the automatic installation works on Debian, Ubuntu, Fedora and their relatives. Arch, openSUSE and read-only systems
(Silverblue, Bazzite, ...) don't offer UxPlay that way; install it yourself there, and LumaPort finds it.

LumaPort is in English. Device names in other scripts, such as Chinese, Japanese, Thai or Arabic, use the fonts of your
system. If you see empty boxes instead of letters, install the fonts for your language; on Ubuntu and Debian for example
`sudo apt install fonts-noto-cjk` for Chinese, Japanese and Korean, or `fonts-noto-core` for most others.

## Use it

1. Open LumaPort. If UxPlay is missing, it explains and asks whether to install it.
2. On the iPhone, iPad or Mac, on the same network: **Control Center › Screen Mirroring**, then choose the name LumaPort shows.
3. The picture opens in its own window. **F11** in that window switches full screen on or off.

## If something doesn't work

| Problem | Try |
|---|---|
| The name isn't in the list | Same network on both? Open the bar at the top: every line should be ticked. With a firewall, switch on **Fixed ports** and open the ports it lists. |
| No picture | **Picture window**: OpenGL or Automatic. |
| Broken or green picture | **Software decoding** on. |
| Black picture in a video app | The video is copy-protected (Netflix and others). That can't be shown. |

Settings, the device key and remembered devices are in `~/.config/lumaport` (Flatpak: `~/.var/app/io.github.hojokaiser.LumaPort/config/lumaport`, Windows: `%LOCALAPPDATA%\LumaPort`).

## Build it yourself

    ./build.sh
    ./install.sh
    ./package.sh            # makes the Flatpak and the AppImage in dist/
    ./build-windows.sh      # the Windows files, made on Linux

What LumaPort does with data: [PRIVACY.md](PRIVACY.md).

## State

First version. It starts and sets up UxPlay correctly, but **it has not been tested with a real iPhone, iPad or Mac yet**.
Reports are welcome in [Issues](https://github.com/Hojokaiser/lumaport/issues).
The messages it reads are those of UxPlay 1.73.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE). The Inter font has its [own license](ui/fonts/LICENSE-Inter.txt).
The interface is made with [Slint](https://slint.dev) and is based on LumaCast's (MIT OR Apache-2.0).

AirPlay, iPhone, iPad and Mac are trademarks of Apple Inc. LumaPort is not affiliated with or endorsed by Apple.
