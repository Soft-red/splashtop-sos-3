<h1 align="center">Splashtop Sos 3 - Remote Support and Unattended Access for Windows 10/11</h1>

<p align="center"><i>Splashtop SOS 3 is a remote support and unattended access application from Splashtop, built for IT helpdesk and service desk teams. It lets a technician view and control a remote Windows machine through a short session code or a saved device list, and it includes multi-monitor viewing, file transfer and session recording. It is used most often by support staff who troubleshoot other people's computers without leaving their desk.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a7ea4?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Splashtop Sos 3 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://soft-red.github.io/splashtop-sos-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Splashtop Sos 3

Splashtop SOS 3 is a remote support and unattended access tool from Splashtop, the company known for its remote desktop products. Unlike consumer screen-sharing apps that require both sides to create an account, SOS lets a technician run the host app on a user's machine and connect through a nine-digit session code, which is the part that sets it apart from the obvious alternatives.

It was built for the everyday work of a helpdesk: a user calls with a problem, the technician connects quickly, and the session is closed when the issue is resolved. On Windows it handles screen control, multi-monitor switching, file transfer and optional session recording, and it runs alongside the ticket system or asset tracker a team already uses rather than replacing them.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (latest build) |
| CPU | 1.6 GHz dual-core | 2.4 GHz quad-core or better |
| RAM | 4 GB | 8 GB |
| Network | 5 Mbps broadband | 15 Mbps or faster wired or Wi-Fi |
| Storage | 500 MB free space | 2 GB free space for recordings |
| Session code | 9-digit code displayed on host | Saved unattended access agent |

## What It Does

* Connects a technician to a remote Windows desktop after the user reads out a nine-digit session code.
* Displays every monitor attached to the remote machine and lets the technician switch between them or view them side by side.
* Transfers files and folders between the local and remote machines in both directions during a live session.
* Records a session to a local video file so the support call can be reviewed later or attached to a ticket.
* Installs a lightweight agent that keeps designated computers available for unattended access without anyone present.
* Sends keyboard shortcuts and Ctrl+Alt+Del commands to the remote machine so system-level tasks can be handled.
* Manages a device list with names, groups and last-seen timestamps so a team can find and reconnect to known machines quickly.

## Why It's Useful

When someone calls the helpdesk about a printer that will not install or an application that keeps crashing, describing the screen over the phone is slow and error-prone. Connecting to the session code takes a few seconds, and the technician can see exactly what the user sees, which turns a fifteen-minute phone call into a two-minute fix.

Machines that need attention when nobody is sitting at them, such as a reception PC or a server in a back office, are the other half of the story. The unattended agent keeps those computers in a device list, so the technician can log in after hours to apply updates or check a service without waiting for the user to be at the desk.

Recording matters for teams that have to justify their work or train new staff. A recorded session attached to a ticket shows what was changed and when, and it gives junior technicians a library of real fixes they can watch back when a similar problem comes up.

## Getting Started

1. Download the Splashtop SOS host installer from the vendor's site and run it on the Windows machine, then accept the elevation prompt so it can start.
2. Open the app and note the nine-digit session code shown on the main screen, or send it to the user if they are the one receiving help.
3. In the technician console, enter the session code under Connect and choose the Connect button.
4. When the remote desktop appears, use the monitor selector at the top of the viewer to pick the correct display if the machine has more than one.
5. Open the toolbar's File Transfer button, copy a test file to the remote desktop, and confirm it appears in the remote folder to check that the connection and permissions are working.

## Common Tasks

**Connect to a user for a one-time support call.** Ask the user to open the host app and read the nine-digit code from the main window. Enter that code in the technician console and press Connect, then choose the monitor you need from the display selector.

**Set up a computer for unattended access.** Install the unattended agent on the target machine, sign in with the team account, and give the device a recognizable name and group in the device list. It then appears in the console for future sessions without a code.

**Send a log file to the remote machine.** During a session, open the File Transfer panel, browse to the local folder holding the log, and copy it to the remote desktop or a chosen folder there. The transfer runs alongside the live session and does not interrupt screen control.

**Record a tricky fix for the ticket.** Start the recording option from the session toolbar before making changes, work through the fix, and stop recording when finished. The video is saved locally and can be attached to the ticket or shared with the team.

## FAQ

### Does the person being helped need to install anything?
The user runs the small host app and reads out the session code. No account is needed on their side, and the app can be closed once the session ends.

### Can I see both monitors of a dual-screen machine at once?
Yes. The viewer lists every display attached to the remote computer and lets the technician switch between them or view them together, which helps when a user has windows spread across two screens.

### What happens to a session recording after it is saved?
The recording is written to a local file on the technician's machine. From there it can be attached to a ticket, stored on a shared drive, or deleted according to the team's retention policy.

### Can unattended access be limited to specific computers?
Yes. The agent is installed only on machines the team chooses, and each one appears in the device list by name and group, so access stays scoped to the computers that were deliberately enrolled.

## Notes

Splashtop and SOS are trademarks of Splashtop Inc. This page is an independent description of the Windows application and is not published by or affiliated with Splashtop. Feature availability may differ between subscription tiers.