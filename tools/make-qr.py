#!/usr/bin/env python3
"""Draws ui/icons/qr.svg, the QR code in the window's corner, with this PC's libqrencode.

    tools/make-qr.py https://hojokaiser.github.io/lumaport/#coffee > ui/icons/qr.svg
"""
import ctypes, sys


class QRcode(ctypes.Structure):
    _fields_ = [("version", ctypes.c_int), ("width", ctypes.c_int), ("data", ctypes.POINTER(ctypes.c_ubyte))]


lib = ctypes.CDLL("libqrencode.so.4")
lib.QRcode_encodeString.restype = ctypes.POINTER(QRcode)
# As small as it gets, 7 % error correction, bytes, upper and lower case
code = lib.QRcode_encodeString(sys.argv[1].encode(), 0, 0, 2, 1).contents
n = code.width
path = ""
for y in range(n):
    x = 0
    while x < n:
        start = x
        while x < n and code.data[y * n + x] & 1:
            x += 1
        if x > start:
            path += f"M{start + 2} {y + 2}h{x - start}v1h-{x - start}z"
        x += 1
# A soft grey, and an edge of 2 modules: enough for phones, and quiet in the dark window
print(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {n + 4} {n + 4}" width="{n + 4}" height="{n + 4}"><rect width="{n + 4}" height="{n + 4}" rx="1.5" fill="#c3ccd8"/><path fill="#0b0f16" d="{path}"/></svg>')
