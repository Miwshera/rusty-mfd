RustyMFD - Star Citizen telemetry on external displays (unofficial)
https://github.com/Miwshera/rusty-mfd

This is the portable version: no installation, nothing written outside your user profile.
Start RustyMFD (rusty-mfd.exe on Windows). It shows a window with the telemetry; open the
SETUP screen to connect to the game. To use a tablet, phone or second PC, allow access there
under "Other devices"; the window keeps working next to them.

To use only tablets and phones, close the window and let RustyMFD keep running in the system
tray. Click its icon to get the window back.

Linux: this version needs WebKitGTK 4.1 from your system and does not start without it:
webkit2gtk-4.1 (Arch), libwebkit2gtk-4.1-0 (Debian/Ubuntu), webkit2gtk4.1 (Fedora). The
tray icon and the alarm sounds need further packages, listed on the project page under
"Install". The AppImage brings WebKitGTK along.

See all options:
    rusty-mfd --help

Updates: RustyMFD tells you when a new version exists. Press "Update now" and it downloads
the new portable package, checks its signature, replaces the files in this folder and restarts.
This needs write access to the folder; otherwise download the new zip and replace the folder.

This project is unofficial and independent. It is neither endorsed nor supported by Roberts
Space Industries or Cloud Imperium Games.

Licences: RustyMFD is licensed under the Apache License 2.0 (LICENSE.txt, NOTICE.txt). It
includes crates of the Star Citizen SDK under the Star Citizen Developer Terms and Licence
(LICENSE-StarCitizen-SDK.txt): free, non-commercial Star Citizen use only. Other third-party
licences: THIRD-PARTY-LICENSES.html.
