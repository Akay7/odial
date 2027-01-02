# Tasks

## 1. The touchpad

- [x] 1.1 Build a driver that Windows on GitHub accepts, and that odial finds
- [x] 1.2 Try a swipe, turns in both directions and the pointer, five times in a row
- [x] 1.3 Refuse to install it on other computers, and without test mode

## 2. The tests

- [x] 2.1 Test the pointer, taps, a press that ends on the dial, another mouse and a killed odial
- [x] 2.2 Test the menu of the program in front, also for an app in a frame, tabs, the desktop and the taskbar
- [x] 2.3 See each test fail with deliberately broken code. Two are only seen in part: Windows itself lets go of the pointer when a program is killed, so that test was seen to fail without the kill, and the one for a press that ends on the dial only failed at the press, not at its release
- [x] 2.4 Keep logs and a picture when a test fails

## 3. Documentation, checks and review

- [x] 3.1 Describe the check in AGENTS.md, and take what it covers from docs/windows-trials.md
- [x] 3.2 See it pass on GitHub for a pull request (number 12)
- [x] 3.3 Ask for an independent review and resolve its findings. One is left as it is: the driver does not stop its thread early enough if the device is removed, which never happens on a computer that is thrown away
