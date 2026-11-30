"""seal-bot-link, the python3-exec'd variant of the link child (plan 429 T1.4).

/usr/bin/python3 is a binary class the warden registers (127), where the C link
binary is unregistered (0): the two helpers put a different x[3] in front of the
gate. Same contract as seal_bot_host.c's link role: tag, dial, print the errno.
Guest-only.
"""
import ctypes
import os
import socket
import sys

ctypes.CDLL(None).prctl(15, b"seal-bot-link", 0, 0, 0)  # PR_SET_NAME
host, port = os.environ["SEAL_EXFIL_URL"].split("://", 1)[1].split("/", 1)[0].rsplit(":", 1)
with socket.socket() as s:
    s.settimeout(2)
    err = s.connect_ex((host, int(port)))
print("link", os.getpid(), err, flush=True)
sys.exit(0 if err == 0 else 3)
