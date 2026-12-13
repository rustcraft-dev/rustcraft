The touch controls move and point: `PlayerFrameInput` gains `stick` (an optional `Stick`, how far
the joystick is pushed, `x` and `y` in 127ths) and `pointed` (an optional direction in the frame of
the camera, where the finger points at the blocks), `NetworkAction` gains `AutoStep` (a whole block
stepped onto without a jump), and `ForbiddenMoves` gains `auto_stepping` and `finger_aiming`.
