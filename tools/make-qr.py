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
            path += f"M{start + 4} {y + 4}h{x - start}v1h-{x - start}z"
        x += 1
# With the 4 empty modules around it that readers need
print(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {n + 8} {n + 8}" width="{n + 8}" height="{n + 8}"><rect width="{n + 8}" height="{n + 8}" fill="#fff"/><path fill="#0b0f16" d="{path}"/></svg>')
