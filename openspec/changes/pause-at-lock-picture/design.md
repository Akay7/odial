# Design

## Context

Seen on the PX13 at 21:58 on 26 December, after "Idle Timeout" and a wake-up without a key: `WTSQuerySessionInformationW` said "unlocked", the desktop that gets the input was the ordinary one, and the window in front belonged to `C:\Windows\SystemApps\Microsoft.LockApp_cw5n1h2txyewy\LockApp.exe`. An ordinary program may ask for that path.

`LockApp.exe` keeps running after unlocking, so whether it runs says nothing.

## Decisions

### 1. The program in front decides

`Facts` gets the path of the program in front. `why_away` says "Windows shows the lock picture" if the file is `LockApp.exe` in a folder that begins with `Microsoft.LockApp_`, without looking at the case. The folder keeps another program with that name from switching the dial off. A lock that Windows knows about says more, so it comes first.

If there is no window in front, or its program does not tell its path, nothing changes: that also happens for a moment while windows change.

### 2. A new window in front is news

`session::follow` also follows `EVENT_SYSTEM_FOREGROUND`. Otherwise the dial would stay on for up to two seconds after the picture has come, and stay off as long after it is gone: Windows sends no message about unlocking in this case. An effect is safe in any case, because odial asks right before each one.

## Risks / Trade-offs

- [Microsoft gives the program another name] → The dial works at the lock picture as before this change, and nothing else breaks.
- [Asking takes time before each effect] → One more question about a window and a program, which takes some microseconds. The tasks measure it.
