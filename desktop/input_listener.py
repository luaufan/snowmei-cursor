#!/usr/bin/env python3
"""Pointer-only global Linux input_event listener (clicks, drag holds, scroll wheel).

Reads strictly from pointer devices (devices advertising EV_REL + BTN_LEFT via
EVIOCGBIT ioctl). Never reads or opens keyboard-only devices.
"""

from __future__ import annotations

import fcntl
import glob
import os
import queue
import select
import struct
import threading
from typing import Optional

# Linux input constants
EV_SYN = 0x00
EV_KEY = 0x01
EV_REL = 0x02

BTN_LEFT = 0x110
BTN_RIGHT = 0x111
BTN_MIDDLE = 0x112

REL_WHEEL = 0x08
REL_WHEEL_HI_RES = 0x0B

# struct input_event on 64-bit Linux: timeval (ll) + type (H) + code (H) + value (i)
INPUT_EVENT_FMT = "llHHi"
INPUT_EVENT_SIZE = struct.calcsize(INPUT_EVENT_FMT)

# ioctl helper for EVIOCGBIT(ev, len)
_IOC_READ = 2
_IOC_NRBITS = 8
_IOC_TYPEBITS = 8
_IOC_SIZEBITS = 14
_IOC_TYPESHIFT = _IOC_NRBITS
_IOC_SIZESHIFT = _IOC_TYPESHIFT + _IOC_TYPEBITS
_IOC_DIRSHIFT = _IOC_SIZESHIFT + _IOC_SIZEBITS


def _eviocgbit(ev: int, length: int) -> int:
    return (
        (_IOC_READ << _IOC_DIRSHIFT)
        | (ord("E") << _IOC_TYPESHIFT)
        | ((0x20 + ev) << 0)
        | (length << _IOC_SIZESHIFT)
    )


def _has_bit(buf: bytes, bit: int) -> bool:
    byte_idx = bit // 8
    bit_idx = bit % 8
    return byte_idx < len(buf) and bool(buf[byte_idx] & (1 << bit_idx))


def _is_pointer_device(fd: int) -> bool:
    try:
        ev_bits = bytearray(4)
        fcntl.ioctl(fd, _eviocgbit(0, len(ev_bits)), ev_bits)
        if not (_has_bit(ev_bits, EV_KEY) and _has_bit(ev_bits, EV_REL)):
            return False
        key_bits = bytearray(96)
        fcntl.ioctl(fd, _eviocgbit(EV_KEY, len(key_bits)), key_bits)
        return _has_bit(key_bits, BTN_LEFT)
    except OSError:
        return False


def discover_pointer_devices() -> list[str]:
    found: list[str] = []
    for path in sorted(glob.glob("/dev/input/event*")):
        if not os.access(path, os.R_OK):
            continue
        fd = -1
        try:
            fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK)
            if _is_pointer_device(fd):
                found.append(path)
        except OSError:
            continue
        finally:
            if fd >= 0:
                try:
                    os.close(fd)
                except OSError:
                    pass
    return found


class PointerListener:
    """Background daemon thread queuing clean pointer click/scroll/drag events."""

    def __init__(self) -> None:
        self.events: queue.SimpleQueue[str] = queue.SimpleQueue()
        self._stop = threading.Event()
        self._thread: Optional[threading.Thread] = None
        self.devices: list[str] = []

    def start(self) -> bool:
        self.devices = discover_pointer_devices()
        if not self.devices:
            return False
        self._stop.clear()
        self._thread = threading.Thread(target=self._run, name="snowmei-pointer", daemon=True)
        self._thread.start()
        return True

    def stop(self) -> None:
        self._stop.set()
        if self._thread is not None:
            self._thread.join(timeout=0.5)
            self._thread = None

    def drain(self) -> list[str]:
        items: list[str] = []
        while True:
            try:
                items.append(self.events.get_nowait())
            except queue.Empty:
                break
        return items

    def _run(self) -> None:
        fds: dict[int, str] = {}
        for path in self.devices:
            try:
                fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK)
                fds[fd] = path
            except OSError:
                continue
        if not fds:
            return
        try:
            while not self._stop.is_set():
                try:
                    ready, _, _ = select.select(list(fds.keys()), [], [], 0.25)
                except (OSError, ValueError):
                    break
                for fd in ready:
                    try:
                        data = os.read(fd, INPUT_EVENT_SIZE * 32)
                    except BlockingIOError:
                        continue
                    except OSError:
                        try:
                            os.close(fd)
                        except OSError:
                            pass
                        fds.pop(fd, None)
                        continue
                    if not data:
                        continue
                    count = len(data) // INPUT_EVENT_SIZE
                    for i in range(count):
                        _sec, _usec, etype, code, value = struct.unpack_from(
                            INPUT_EVENT_FMT, data, i * INPUT_EVENT_SIZE
                        )
                        if etype == EV_KEY:
                            if code == BTN_LEFT:
                                self.events.put("left_down" if value == 1 else "left_up" if value == 0 else "")
                            elif code == BTN_RIGHT and value == 1:
                                self.events.put("right_down")
                            elif code == BTN_MIDDLE and value == 1:
                                self.events.put("middle_down")
                        elif etype == EV_REL:
                            if code == REL_WHEEL and value != 0:
                                self.events.put("scroll_up" if value > 0 else "scroll_down")
        finally:
            for fd in list(fds.keys()):
                try:
                    os.close(fd)
                except OSError:
                    pass
