Inter (SIL Open Font License 1.1, see LICENSE-Inter.txt), cut down to the characters
LumaPort needs to keep the app small: Latin letters, punctuation and a few symbols.
Other scripts (Greek, Cyrillic, Chinese, ...) use the system's fonts. Made with HarfBuzz:

    hb-subset Inter-<Weight>.otf --unicodes="20-7E,A0-24F,2010-2027,2030-203A,20AC,2122,2190-2195,D7,25CF" \
        --layout-features='kern,liga,calt,ccmp,locl,mark,mkmk' --output-file=<out>.otf
