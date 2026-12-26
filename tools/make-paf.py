#!/usr/bin/env python3
"""Packs a finished LumaPortPortable folder into a PortableApps.com .paf.exe, on Linux:

    tools/make-paf.py <LumaPortPortable> <version> <tools> <out folder>

<tools> holds "installer", the unpacked PortableApps.com Installer (its .paf.exe opens with 7-Zip), and
"nsis", the /usr of the Linux package of NSIS. The Installer's own script is used unchanged; this only
writes the PortableApps.comInstallerConfig.nsh that its wizard would write.
"""
import configparser, os, shutil, subprocess, sys, tempfile, time
from pathlib import Path

folder, version, tools, out = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]).resolve(), Path(sys.argv[4]).resolve()
tool, nsis = tools / "installer", tools / "nsis"
if not (tool / "App/installer/PortableApps.comInstaller.nsi").is_file() or not (nsis / "bin/makensis").is_file():
    sys.exit(f"error: the PortableApps.com Installer and NSIS are missing in {tools} (see tools/make-paf.py)")


def read(path):
    ini = configparser.ConfigParser(interpolation=None)
    ini.optionxform = str
    ini.read(path, encoding="utf-8")
    return ini


with tempfile.TemporaryDirectory() as t:
    app = Path(t) / "LumaPortPortable"
    shutil.copytree(folder, app)
    info, src = app / "App/AppInfo", app / "Other/Source"
    ini, ins = read(info / "appinfo.ini"), read(info / "installer.ini")
    det = ini["Details"]
    name = f"{det['AppID']}_{version}_{det['Language']}"
    config = {
        "PORTABLEAPPNAME": det["Name"], "PORTABLEAPPNAMEDOUBLEDAMPERSANDS": det["Name"].replace("&", "&&"), "APPID": det["AppID"],
        "VERSION": ini["Version"]["PackageVersion"], "FILENAME": name, "REQUIRESADMIN": "no", "FINISHPAGERUN": ini["Control"]["Start"],
        "CHECKRUNNING": ins["CheckRunning"]["CloseEXE"], "CLOSENAME": ins["CheckRunning"]["CloseName"], "ADDONSDIRECTORYPRESERVE": "NONE",
        "INSTALLERCOMMENTS": "For additional details, visit PortableApps.com", "INSTALLERADDITIONALTRADEMARKS": "",
        "INSTALLERLANGUAGE": det["Language"], "REMOVEAPPDIRECTORY": "true", "REMOVEOTHERDIRECTORY": "true",
    }
    config |= {key.upper(): value for key, value in ins["DirectoriesToPreserve"].items()}
    shutil.copytree(tool / "App/installer", src, dirs_exist_ok=True)
    for f in (tool / "App/default_bits").glob("PortableApps.comInstallerHeader*.bmp"):
        shutil.copy(f, src)
    (src / "PortableApps.comInstallerConfig.nsh").write_text("".join(f'!define {k} "{v}"\n' for k, v in config.items()), encoding="utf-8-sig")
    now = time.localtime()
    (info / "pac_installer_log.ini").write_text(
        "[PortableApps.comInstaller]\nInfo1=Do not delete or modify this file. It may be necessary for this app to function correctly.\n"
        f"Run=false\nPackagingDate={time.strftime('%Y-%m-%d', now)}\nPackagingTime={time.strftime('%H:%M:%S', now)}\n", newline="\r\n")
    done = subprocess.run(
        [nsis / "bin/makensis", "-V2", f"-X!addincludedir \"{tool / 'App/nsis/Include'}\"",
         f"-X!addplugindir /x86-unicode \"{tool / 'App/nsis/Plugins/x86-unicode'}\"", "PortableApps.comInstaller.nsi"],
        cwd=src, env=dict(os.environ, NSISDIR=str(nsis / "share/nsis")), capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"error: the .paf.exe couldn't be made\n{done.stdout[-3000:]}{done.stderr[-1500:]}")
    shutil.move(Path(t) / f"{name}.paf.exe", out / f"{name}.paf.exe")
