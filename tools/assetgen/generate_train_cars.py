#!/usr/bin/env python3
"""The ready cars of the trains (docs/rfcs/trains.md), as blueprints: assets/trains/*.ron.

A car lies along z, its front at z = 0. Its bogies and couplers are at the bottom, on the middle
line x = 2; its floor is five blocks wide over them, so that the wheels show.

    uv run --project tools/assetgen python tools/assetgen/generate_train_cars.py
"""

from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "assets/trains"
KEYS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"


class Car:
    def __init__(self, length, bogies):
        self.length = length
        self.cells = {}
        for z in range(length):
            self.put(2, 0, z, "dark_oak_planks")
        for z in bogies:
            self.put(2, 0, z, "bogie")
        self.put(2, 0, 0, "coupler@north")
        self.put(2, 0, length - 1, "coupler@south")
        # the floor, and the plates one walks over to the next car
        self.box(0, 1, 1, 4, 1, length - 2, "dark_oak_planks")
        self.box(1, 1, 0, 3, 1, 0, "dark_oak_planks")
        self.box(1, 1, length - 1, 3, 1, length - 1, "dark_oak_planks")

    def put(self, x, y, z, block):
        if block is None:
            self.cells.pop((x, y, z), None)
        else:
            self.cells[x, y, z] = block

    def box(self, x0, y0, z0, x1, y1, z1, block):
        for x in range(x0, x1 + 1):
            for y in range(y0, y1 + 1):
                for z in range(z0, z1 + 1):
                    self.put(x, y, z, block)

    def door(self, z):
        """A way in on each side, two blocks high, with a step under it."""
        for x, into, toward in ((0, 1, "east"), (4, 3, "west")):
            self.box(x, 1, z, x, 3, z, None)
            self.put(x, 0, z, f"oak_stairs@{STAIRS[toward]}")
            self.put(into, 0, z, "dark_oak_planks")

    def body(self, low, middle, high, roof):
        """The walls, the openings at both ends and the roof of a coach."""
        last = self.length - 2
        for x in (0, 4):
            self.box(x, 2, 1, x, 2, last, low)
            self.box(x, 3, 1, x, 3, last, middle)
            self.box(x, 4, 1, x, 4, last, high)
            for z in range(1, last + 1, 3):
                self.box(x, 2, z, x, 4, z, low)
        self.box(0, 5, 1, 4, 5, last, roof)
        self.box(1, 6, 2, 3, 6, last - 1, roof)

    def write(self, name, about):
        blocks = sorted(set(self.cells.values()))
        keys = dict(zip(blocks, KEYS))
        top = max(y for _, y, _ in self.cells)
        lines = [f"// {about}", "// Written by tools/assetgen/generate_train_cars.py.", "(", "    palette: {"]
        lines += [f"        '{key}': \"{block}\"," for block, key in keys.items()]
        lines += ["    },", "    layers: ["]
        for y in range(top + 1):
            lines.append("        [")
            for z in range(self.length):
                row = "".join(keys.get(self.cells.get((x, y, z)), ".") for x in range(5))
                lines.append(f'            "{row}",')
            lines.append("        ],")
        lines += ["    ],", "    origin: (0, 0, 0),", ")", ""]
        OUT.mkdir(parents=True, exist_ok=True)
        (OUT / f"{name}.ron").write_text("\n".join(lines))


# the side a stair faces to be climbed toward the key
STAIRS = {"east": "west", "west": "east"}


def locomotive():
    car = Car(13, (3, 9))
    car.box(1, 2, 2, 3, 3, 6, "black_concrete")
    car.box(0, 2, 1, 4, 2, 1, "red_concrete")
    car.box(0, 1, 1, 4, 1, 1, "red_concrete")
    for x in (0, 4):
        car.box(x, 1, 2, x, 1, 11, "red_concrete")
    car.put(2, 3, 1, "lantern")
    car.put(2, 2, 1, "red_concrete")
    car.box(2, 4, 3, 2, 6, 3, "black_concrete")
    car.put(2, 4, 5, "copper_block")
    # the cab: the fire in front, the driver high at its left, the way to the train behind
    for x in (0, 4):
        car.box(x, 2, 7, x, 4, 11, "red_concrete")
        car.box(x, 4, 8, x, 4, 10, "glass")
        car.put(x, 3, 10, "glass")
    car.box(1, 2, 7, 3, 3, 7, "black_concrete")
    car.put(2, 2, 7, "steam_boiler@south")
    car.box(1, 4, 7, 3, 4, 7, "glass")
    car.box(0, 5, 7, 4, 5, 11, "red_concrete")
    car.put(1, 2, 9, "dark_oak_planks")
    car.put(1, 3, 9, "vehicle_helm@north")
    car.put(3, 2, 11, "chest@north")
    car.door(8)
    car.write("locomotive", "A steam locomotive: its boiler and its helm are in the cab.")


def seats(car, rows):
    for z in rows:
        toward = "north" if (z // 2) % 2 else "south"
        for x in (1, 3):
            car.put(x, 2, z, f"spruce_chair@{toward}")


def coach():
    car = Car(17, (3, 13))
    car.body("red_concrete", "glass", "red_concrete", "spruce_planks")
    car.door(2)
    car.door(14)
    seats(car, range(4, 13, 2))
    for z in (4, 8, 12):
        car.put(2, 5, z, "glowcrystal")
    car.write("coach", "A coach: seats, windows, a door at each end and two on each side.")


def sleeping_car():
    car = Car(17, (3, 13))
    car.body("blue_concrete", "blue_concrete", "blue_concrete", "spruce_planks")
    for x in (0, 4):
        for z in (4, 7, 10, 12):
            car.put(x, 3, z, "glass")
    car.door(2)
    car.door(14)
    for z in (4, 6, 8, 10):
        for x, bed in ((1, "bedroll"), (3, "white_bedroll")):
            car.put(x, 2, z, f"{bed}@south")
    car.put(1, 2, 12, "furnace@east")
    car.put(3, 2, 12, "chest@west")
    car.put(1, 2, 13, "oak_table")
    for z in (3, 8, 13):
        car.put(2, 5, z, "glowcrystal")
    car.write("sleeping_car", "A sleeping car: eight beds, a furnace and a chest.")


def freight_car():
    car = Car(17, (3, 13))
    car.body("spruce_planks", "spruce_planks", "spruce_planks", "dark_oak_planks")
    car.door(2)
    car.door(14)
    for z in (4, 6, 8, 10, 12):
        car.put(1, 2, z, "chest@east")
        car.put(3, 2, z, "chest@west")
    for z in (3, 8, 13):
        car.put(2, 5, z, "glowcrystal")
    car.write("freight_car", "A freight car: ten chests along a gangway.")


if __name__ == "__main__":
    locomotive()
    coach()
    sleeping_car()
    freight_car()
