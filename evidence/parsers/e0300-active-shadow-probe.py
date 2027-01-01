"""Execute the bounded, one-block E-0300 interpolation kernel on a synthetic grid."""

import hashlib
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from uc_emu32 import Machine


dll, case = sys.argv[1:]
assert hashlib.sha256(Path(dll).read_bytes()).hexdigest() == (
    "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
)
width, height, col, row, window_x, window_y = {
    "edge": (8, 4, 1, 0, 0, 0),
    "interior": (12, 12, 1, 1, 16, 16),
}[case]
cells = bytes((31 * x + 83 * y + 27 * x * y) % 256
              for y in range(height) for x in range(width))
machine = Machine(dll)

for va, size in [(0x6FB6A6A8, 5), (0x6F966160, 16), (0x6F966170, 16), (0x6F966180, 16)]:
    print(f"{va:08x}: {machine.r(va, size).hex(' ')}")

ctx = machine.alloc(0xA00)
block = machine.alloc(0x50)
blocks = machine.alloc(4)
source = machine.alloc(len(cells))
stride = width * 4 - window_x
out_height = height * 4 - window_y
dest = machine.alloc(out_height * stride)
machine.w(dest, bytes([0xA5]) * (out_height * stride))
machine.w(source, cells)
machine.w32(block + 0x30, col, row)
machine.w(block + 0x4E, b"\x08")
machine.w32(blocks, block)
machine.w32(ctx + 0xB4, width, height)
machine.w32(ctx + 0x258, window_y, window_x, height * 4, width * 4)
machine.w32(ctx + 0x270, dest)
machine.w32(ctx + 0x9C4, source)
machine.w32(ctx + 0x9D0, 1, blocks)
machine.call(0x6F740500, ecx=ctx, max_insns=12000)
assert machine.r(block + 0x4E, 1) == b"\0"

print(f"{case}: cells={width}x{height} block=({col},{row}) window=({window_x},{window_y})")
out = machine.r(dest, out_height * stride)
expected = bytearray([0xA5] * len(out))


def sample(x, y):
    return cells[min(max(y, 0), height - 1) * width + min(max(x, 0), width - 1)]


def corner(x, y):
    return sum(sample(x - dx, y - dy) for dy in (0, 1) for dx in (0, 1)) // 4


for y in range(16):
    at = (16 * row - window_y + y) * stride + 16 * col - window_x
    for x in range(16):
        cell_x = 4 * col + x // 4
        cell_y = 4 * row + y // 4
        fx = x % 4
        fy = y % 4
        # Exact weighted sum with one final truncation, after truncating each corner mean.
        expected[at + x] = sum(
            corner(cell_x + dx, cell_y + dy) * wx * wy
            for dx, wx in enumerate((4 - fx, fx))
            for dy, wy in enumerate((4 - fy, fy))
        ) // 16
    print(out[at:at + 16].hex(' '))

assert out == expected
print("PASS: all output bytes match, including untouched bytes outside the block")
