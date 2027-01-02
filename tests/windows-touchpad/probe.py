"""A window that writes each event it gets into a file: python probe.py FILE"""

import sys
import tkinter

file = open(sys.argv[1], "w", buffering=1)
window = tkinter.Tk()
window.title("Probe of odial")
window.geometry("700x500+100+80")
HELD = 0x100


window.bind("<ButtonPress>", lambda event: print(f"press {event.num}", file=file))
window.bind("<ButtonRelease>", lambda event: print(f"release {event.num}", file=file))
window.bind("<MouseWheel>", lambda event: print("wheel", file=file))
window.bind("<Motion>", lambda event: print("drag" if event.state & HELD else "move", file=file))
window.after(200, lambda: print("ready", file=file))
window.mainloop()
