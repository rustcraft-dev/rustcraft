---
kind: fix
area: admin
---
An action of the machine whose executor was killed in the middle no longer stays running for good in
the web admin, which kept the buttons beside it refused: it ends failed after three hours. An
action that ended while the hub was down shows the time it ended, not the time the hub came back.
Putting the lobby to sleep is written in the audit log even when the machine fails to stop one of
the lobbies at once.
The Releases page no longer says that a nightly built nothing when GitHub did not tell its jobs, and
the Pipeline page no longer shows the players' launchers, which the hub never counted.
The telemetry's digest counts every crash of its period, a cause older than a crash loop included,
and a report taken with F9 before the first minute of play was sent keeps its true time.
