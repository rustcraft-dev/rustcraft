Trains: `PlayerFrameInput::next_frame` (the frame of the next coach, beside `deck_frame`),
`TrackMsg::Lay`, `Lift`, `Rerail` and `Told`, and the feature message `TrainMsg::All`
(`rustcraft:engineering/trains`) with a `TrainView` per train. `InventoryAction::OpenHold` opens a
furnace aboard too, and `OwnInventory::open_furnace` is then the one of the vehicle `open_aboard`.
