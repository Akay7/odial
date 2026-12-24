#!/usr/bin/env python3
"""Asks qemu for a picture of the screen: picture.py SOCKET FILE"""

import json
import socket
import sys

with socket.socket(socket.AF_UNIX) as connection:
    connection.connect(sys.argv[1])
    answers = connection.makefile()
    answers.readline()
    for command, arguments in [
        ("qmp_capabilities", {}),
        ("screendump", {"filename": sys.argv[2], "format": "png"}),
    ]:
        connection.sendall(json.dumps({"execute": command, "arguments": arguments}).encode())
        while "event" in (answer := json.loads(answers.readline())):
            pass
        if "error" in answer:
            sys.exit(answer["error"]["desc"])
