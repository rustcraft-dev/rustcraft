The worlds may be round (`shared::world::globe`): `WorldGenSettings` gains `round` (the Earth is
the six sheets of `Sheets::earth`), and `Planet` of `solar` gains `sheets`, the six sheets of a
planet's ground (`Sheets { side, pitch, middle, sea, bottom, top, corner }`); `Solar` gains `land`,
which each side fills from `round`. Both sides cross the edge of a sheet in the shared movement
step.
