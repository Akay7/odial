# Design

## Context

Seen on the PX13 at 21:58 on 26 December, after "Idle Timeout" and a wake-up without a key: `WTSQuerySessionInformationW` said "unlocked", the desktop that gets the input was the ordinary one, and the window in front belonged to `C:\Windows\SystemApps\Microsoft.LockApp_cw5n1h2txyewy\LockApp.exe`. An ordinary program may ask for that path.

Windows is right that the screen is not locked: no password was asked after the picture. It probably only asks for one if the computer has slept for longer than `DelayLockInterval`, which is 15 minutes there. After that, it says "locked", and odial has paused for that before this change, too.

`LockApp.exe` keeps running after unlocking, so whether it runs says nothing.

## Decisions

### 1. The program in front decides

`Facts` gets the path of the program in front. `why_away` says "Windows shows the lock picture" if the file is `LockApp.exe` in a folder that begins with `Microsoft.LockApp_`, without looking at the case. The folder keeps another program with that name from switching the dial off. A lock that Windows knows about says more, so it comes first.

If there is no window in front, or its program does not tell its path, nothing changes: that also happens for a moment while windows change.

### 2. A new window in front is news

`session::follow` also follows `EVENT_SYSTEM_FOREGROUND`. Otherwise the dial would stay on for up to two seconds after the picture has come, and stay off as long after it is gone: Windows sends no message about unlocking in this case. An effect is safe in any case, because odial asks right before each one.

## Risks / Trade-offs

- [Microsoft gives the program another name] → The dial works at the lock picture as before this change, and nothing else breaks.
- [Asking takes time before each effect] → One more question about a window and a program, which takes about 0.05 ms on the PX13. All questions together take 0.16 ms.
- [When the computer wakes up, some time passes until the picture is in front, 0.2 to 0.5 s on the PX13] → The dial can work in that moment, because nothing tells that the picture will come. That is too short to do harm.
- [The picture might stay "in front" when it is gone and no other window is open] → The dial would then stay off until the user opens a window. Not seen so far; docs/windows-trials.md has a trial for it. If it happens, ask with `DWMWA_CLOAKED` whether the picture is really visible.
