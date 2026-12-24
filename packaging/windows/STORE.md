# Text for the Microsoft Store

The Store wants needed programs named at the very start of the description (policy 10.2.4).

## Description

LumaBeam needs two other programs: UxPlay (free, GPL) and Apple's Bonjour. They are not part of LumaBeam. If they
are missing, it explains them and installs them only if you agree.

Shows the screen of your iPhone, iPad or Mac on this PC. Choose the PC's name under Control Center > Screen
Mirroring, and the picture opens in its own window. Copy-protected video, such as Netflix, can't be shown.

Compatible with AirPlay. AirPlay, iPhone, iPad and Mac are trademarks of Apple Inc. LumaBeam is not affiliated with or
endorsed by Apple. Free software under the GNU GPL, version 3 or later.

## Notes for certification

- runFullTrust: a desktop program that starts UxPlay as a separate process.
- Depends on a service that isn't Microsoft's: Apple's Bonjour, installed with winget (Apple.Bonjour) after the user agrees.
- UxPlay is downloaded after the user agrees, from github.com/mbologna/uxplay-windows, always the same file, checked by
  its SHA-256. It contains reverse-engineered code for Apple's FairPlay.
- To test it, an iPhone, iPad or Mac on the same network is needed.

## Links

- Privacy policy: https://github.com/Hojokaiser/lumabeam/blob/main/PRIVACY.md
- Support: https://github.com/Hojokaiser/lumabeam/issues
