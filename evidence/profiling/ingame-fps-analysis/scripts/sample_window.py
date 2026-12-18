import ctypes as c
from ctypes import wintypes as w
import json
from pathlib import Path
import re
import subprocess
import sys
import time

u = c.WinDLL('user32', use_last_error=True)
k = c.WinDLL('kernel32', use_last_error=True)
u.SetProcessDpiAwarenessContext(c.c_void_p(-4))
enum_proc = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
u.EnumWindows.argtypes = [enum_proc, w.LPARAM]
u.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
u.IsWindowVisible.argtypes = [w.HWND]
u.GetClientRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
u.GetWindowRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
u.SetWindowPos.argtypes = [w.HWND, w.HWND, c.c_int, c.c_int, c.c_int, c.c_int, w.UINT]
k.GetProcessTimes.argtypes = [w.HANDLE] + [c.POINTER(w.FILETIME)] * 4

def find_window(pid):
    windows = []
    @enum_proc
    def callback(hwnd, _):
        current = w.DWORD()
        u.GetWindowThreadProcessId(hwnd, c.byref(current))
        if current.value == pid and u.IsWindowVisible(hwnd):
            windows.append(hwnd)
        return True
    u.EnumWindows(callback, 0)
    return windows[0] if windows else None

def sizes(hwnd, reader):
    rect = w.RECT()
    if not reader(hwnd, c.byref(rect)):
        raise c.WinError(c.get_last_error())
    return rect.right - rect.left, rect.bottom - rect.top

def cpu_seconds(process):
    values = [w.FILETIME() for _ in range(4)]
    if not k.GetProcessTimes(int(process._handle), *(c.byref(v) for v in values)):
        raise c.WinError(c.get_last_error())
    return sum(v.dwHighDateTime * 2**32 + v.dwLowDateTime for v in values[2:]) / 1e7

folder = Path(__file__).parent
exe = Path('dist/game-client/game_client.exe').resolve()
archive = Path('testdata/WarcraftIIIFrozenThrone').resolve()
map_path = Path('testdata/DotA v6.83d.w3x').resolve()
for label, wanted in (('small-a', (800, 600)), ('large', (2560, 1440)), ('small-b', (800, 600))):
    with (folder / f'world-{label}.stdout.log').open('wb') as out, (folder / f'world-{label}.stderr.log').open('wb') as err:
        started = time.monotonic()
        process = subprocess.Popen([str(exe), '--datadir', str(archive), '--map', str(map_path), '--window', '--ms', '18000', '--prefs-store', 'memory'], stdout=out, stderr=err)
        try:
            hwnd = None
            while hwnd is None and time.monotonic() - started < 45 and process.poll() is None:
                hwnd = find_window(process.pid)
                time.sleep(.05)
            if hwnd is None:
                raise RuntimeError(f'No window for {label} pid={process.pid} rc={process.poll()}')
            old_client = sizes(hwnd, u.GetClientRect)
            old_window = sizes(hwnd, u.GetWindowRect)
            width, height = [orig - client + value for orig, client, value in zip(old_window, old_client, wanted)]
            if not u.SetWindowPos(hwnd, None, 120, 100, width, height, 0x14):
                raise c.WinError(c.get_last_error())
            time.sleep(4)
            observed = sizes(hwnd, u.GetClientRect)
            start_cpu, start_wall = cpu_seconds(process), time.monotonic()
            time.sleep(10)
            end_wall, end_cpu = time.monotonic(), cpu_seconds(process)
            exit_code = process.wait(40)
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(5)
    summary = next(line for line in (folder / f'world-{label}.stdout.log').read_text(encoding='utf-8').splitlines() if line.startswith('SUMMARY '))
    values = {key: int(re.search(rf'\b{key}=(\d+)', summary)[1]) for key in ('frames', 'presented', 'elapsed_ms', 'game_ticks')}
    print(json.dumps(dict(run=label, client_px=observed, original_px=old_client, pid=process.pid, exit_code=exit_code, core_equivalent=round((end_cpu-start_cpu)/(end_wall-start_wall), 3), budget_fps=round(values['presented']/18, 3), **values)), flush=True)
