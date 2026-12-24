#!/bin/sh
# Runs in the machine, as root.
modprobe -a uinput uhid
PYTHONDONTWRITEBYTECODE=1 exec python3.13 -u inside/tests.py
