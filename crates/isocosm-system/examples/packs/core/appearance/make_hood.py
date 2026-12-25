import os
import struct

CLOTH = 9 + 1
SIZE = (10, 24, 8)

FILLS = [
    (2, 8, 22, 24, 2, 7),
    (2, 3, 16, 22, 2, 7),
    (7, 8, 16, 22, 2, 7),
    (3, 7, 14, 22, 6, 7),
    (1, 9, 15, 17, 4, 7),
    (3, 7, 22, 23, 1, 2),
]


def voxels():
    cells = {}
    for x0, x1, y0, y1, z0, z1 in FILLS:
        for x in range(x0, x1):
            for y in range(y0, y1):
                for z in range(z0, z1):
                    cells[(x, y, z)] = CLOTH
    return cells


def chunk(name, content, children=b""):
    return name + struct.pack("<ii", len(content), len(children)) + content + children


def write(path):
    cells = voxels()
    wide, high, deep = SIZE
    size = struct.pack("<iii", wide, deep, high)
    body = struct.pack("<i", len(cells))
    for (x, y, z), slot in sorted(cells.items()):
        body += struct.pack("<BBBB", x, deep - 1 - z, y, slot)
    palette = [(0x4a, 0x5a, 0x3a, 0xff)] * 256
    rgba = b"".join(struct.pack("<BBBB", *c) for c in palette)
    children = chunk(b"SIZE", size) + chunk(b"XYZI", body) + chunk(b"RGBA", rgba)
    with open(path, "wb") as f:
        f.write(b"VOX " + struct.pack("<i", 150) + chunk(b"MAIN", b"", children))


if __name__ == "__main__":
    write(os.path.join(os.path.dirname(os.path.abspath(__file__)), "hood.vox"))
