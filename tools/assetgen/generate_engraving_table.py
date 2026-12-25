"""Draws the 16x16 textures of the engraving table: a bench of hewn stone rimmed with copper, its
obsidian top carved with a ring of teal strokes round a diamond point.

Usage: python3 tools/assetgen/generate_engraving_table.py
"""

from pathlib import Path

from generate_volcanic import png

BLOCKS = Path(__file__).resolve().parents[2] / "assets" / "graphics" / "base_textures" / "blocks"
COLOURS = {
    # copper, hewn stone, obsidian, teal, diamond, shade
    "C": "d98a56", "c": "b06a3c", "k": "7d4726", "S": "8b8d92", "s": "75777d", "r": "5c5e66", "o": "1c1d2b",
    "p": "2a2940", "T": "3fc4b4", "t": "1f7f7e", "D": "c8fbf2", "d": "7fe3d8", "x": "15161d",
}
TOP = """
kCCCCCCCCCCCCCCk
CckppppppppppkcC
CkpoooooooooopkC
CpooooTttToooopC
CpootToooooTtopC
CpoTopoooopoTopC
CpotooodDoootopC
CpotoodDDdootopC
CpotoodDDdootopC
CpotooodDoootopC
CpoTopoooopoTopC
CpootToooooTtopC
CpooooTttToooopC
CkpoooooooooopkC
CckppppppppppkcC
kCCCCCCCCCCCCCCk
"""
SIDE = """
CCCCCCCCCCCCCCCC
cCccccCccCccccCc
kkkkkkkkkkkkkkkk
popoopopopoopopo
oTootoTootoTooto
ototTotoTotoTtot
ootooootooootooo
pppopppopppopppo
rrrrrrrrrrrrrrrr
SSSSsxxxxxxsSSSr
SssssxxxxxxsSssr
SsrssxxxxxxsSssr
SssssxxxxxxsSrsr
SssrsxxxxxxsSssr
SssssxxxxxxsSssr
rrrrrxxxxxxrrrrr
"""


(BLOCKS / "EngravingTable.png").write_bytes(png(SIDE.split(), COLOURS))
(BLOCKS / "EngravingTableTop.png").write_bytes(png(TOP.split(), COLOURS))
