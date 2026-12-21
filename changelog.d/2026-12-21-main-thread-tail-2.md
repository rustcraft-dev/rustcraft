---
kind: perf
area: ui
---
Less work on the main thread in flight: finished sounds and screenshots are cleaned up without new queries each frame, the UI is clipped only when its layout or moves changed, and the sea and minimap rescan a column only for a chunk their last scan could read.
