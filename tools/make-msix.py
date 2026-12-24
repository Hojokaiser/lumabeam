#!/usr/bin/env python3
"""Packs a folder into an unsigned .msix on Linux (the Microsoft Store signs it).

    tools/make-msix.py <folder> <AppxManifest.xml> <version yyyy.MM.dd.HH.mm> <out.msix> \\
        [--identity NAME --publisher CN=... --publisher-name NAME]

Without the three values from Partner Center > Product identity it makes a test package. On Windows 11,
as administrator: Add-AppxPackage -AllowUnsigned <file>.msix
"""
import argparse, base64, hashlib, pathlib, urllib.parse, zipfile
from xml.sax.saxutils import escape, quoteattr

a = argparse.ArgumentParser()
for n in ("folder", "manifest", "version", "out"):
    a.add_argument(n)
a.add_argument("--identity", default="Test.LumaApp")
a.add_argument("--publisher", default="CN=Luma Test, OID.2.25.311729368913984317654407730594956997722=1")
a.add_argument("--publisher-name", default="Luma Test")
a = a.parse_args()

# MSIX allows four numbers, and the Store wants the last one to be 0.
v = a.version.split(".")
version = f"{v[0]}.{int(v[1] + v[2])}.{int(v[3] + v[4])}.0"
manifest = pathlib.Path(a.manifest).read_text()
for key, value in {"IDENTITY_NAME": a.identity, "PUBLISHER": a.publisher, "PUBLISHER_DISPLAY_NAME": a.publisher_name, "VERSION": version}.items():
    manifest = manifest.replace(f"@{key}@", escape(value, {'"': "&quot;"}))

root = pathlib.Path(a.folder)
files = [(f.relative_to(root).as_posix(), f.read_bytes()) for f in sorted(root.rglob("*")) if f.is_file()]
files.append(("AppxManifest.xml", manifest.encode()))

BLOCK = 65536
blocks = ['<?xml version="1.0" encoding="UTF-8" standalone="no"?>\n<BlockMap xmlns="http://schemas.microsoft.com/appx/2010/blockmap" HashMethod="http://www.w3.org/2001/04/xmlenc#sha256">']
for name, data in files:
    # 30 bytes and the name: the size of the file's header in the zip.
    header = 30 + len(urllib.parse.quote(name))
    blocks.append(f'<File Name={quoteattr(name.replace("/", chr(92)))} Size="{len(data)}" LfhSize="{header}">')
    blocks += [f'<Block Hash="{base64.b64encode(hashlib.sha256(data[i:i + BLOCK]).digest()).decode()}"/>' for i in range(0, len(data), BLOCK)]
    blocks.append("</File>")
blocks.append("</BlockMap>")

types = {"exe": "application/x-msdownload", "dll": "application/x-msdownload", "png": "image/png", "txt": "text/plain", "xml": "application/vnd.ms-appx.manifest+xml"}
used = {n.rsplit(".", 1)[-1] for n, _ in files}
content = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
content += "".join(f'<Default Extension="{e}" ContentType="{types[e]}"/>' for e in sorted(used))
content += '<Override PartName="/AppxBlockMap.xml" ContentType="application/vnd.ms-appx.blockmap+xml"/></Types>'

with zipfile.ZipFile(a.out, "w", zipfile.ZIP_STORED) as z:
    for name, data in files + [("AppxBlockMap.xml", "".join(blocks).encode()), ("[Content_Types].xml", content.encode())]:
        info = zipfile.ZipInfo(name if name.startswith("[") else urllib.parse.quote(name), (2026, 1, 1, 0, 0, 0))
        z.writestr(info, data)
print(a.out, version)
