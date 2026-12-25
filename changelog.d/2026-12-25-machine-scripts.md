---
kind: fix
area: hub
---
Run now on the firewall, in the web admin, applies its rules again: the service stays active after
the boot, so the button did nothing. The account and status pages are built again after a build of
the site that failed on the push that changed them. The automatic update of the test server waits
for its own updater, no longer for the official server's.
