---
kind: fix
area: graphics
---
The target frame rate no longer makes the game flat and blurry for nothing. Where the graphics card
tells how long it takes to draw a frame (on Windows, Linux and most computers), the game now sees
whether the card or the processor holds the frames back: when the card has time to spare, it keeps
the picture as you chose it and lowers only the render distance, and only while that makes the
game faster. What was lowered of the picture comes back once the card has room again. A message
says the first time the game draws less to hold the target, and why; the note under Target frame
rate in the video settings says it too while it lasts.
