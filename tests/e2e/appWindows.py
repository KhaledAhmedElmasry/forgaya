"""Finds the windows of one program that a viewer sees, for the tests on Linux.

    python3 appWindows.py count <process id>    prints how many there are
    python3 appWindows.py close <process id>    presses the X of the first one

A test has no desktop around it that draws an X, so this sends the message that a
desktop would send then. It needs nothing but Python and the X library.
"""

import sys
from ctypes import (
    CDLL, POINTER, Structure, Union, byref, c_char_p, c_int, c_long, c_ubyte,
    c_uint, c_ulong, c_void_p, cast,
)

x11 = CDLL("libX11.so.6")
x11.XOpenDisplay.restype = c_void_p
x11.XOpenDisplay.argtypes = [c_char_p]
x11.XDefaultRootWindow.restype = c_ulong
x11.XDefaultRootWindow.argtypes = [c_void_p]
x11.XInternAtom.restype = c_ulong
x11.XInternAtom.argtypes = [c_void_p, c_char_p, c_int]
x11.XFree.argtypes = [c_void_p]
x11.XCloseDisplay.argtypes = [c_void_p]
x11.XQueryTree.argtypes = [
    c_void_p, c_ulong, POINTER(c_ulong), POINTER(c_ulong),
    POINTER(POINTER(c_ulong)), POINTER(c_uint),
]
x11.XGetWindowProperty.argtypes = [
    c_void_p, c_ulong, c_ulong, c_long, c_long, c_int, c_ulong, POINTER(c_ulong),
    POINTER(c_int), POINTER(c_ulong), POINTER(c_ulong), POINTER(POINTER(c_ubyte)),
]
x11.XFetchName.argtypes = [c_void_p, c_ulong, POINTER(c_void_p)]
x11.XGetWindowAttributes.argtypes = [c_void_p, c_ulong, c_void_p]
x11.XSendEvent.argtypes = [c_void_p, c_ulong, c_int, c_long, c_void_p]

ANY_TYPE = 0
CLIENT_MESSAGE = 33


VIEWABLE = 2


class Attributes(Structure):
    _fields_ = [
        ("place", c_int * 6), ("visual", c_void_p), ("root", c_ulong),
        ("kinds", c_int * 4), ("planes", c_ulong * 2), ("save_under", c_int),
        ("colormap", c_ulong), ("map_installed", c_int), ("map_state", c_int),
        # The rest is of no use here, but the library writes it all the same.
        ("room", c_long * 12),
    ]


class ClientMessage(Structure):
    _fields_ = [
        ("type", c_int), ("serial", c_ulong), ("send_event", c_int),
        ("display", c_void_p), ("window", c_ulong), ("message_type", c_ulong),
        ("format", c_int), ("data", c_long * 5),
    ]


class Event(Union):
    _fields_ = [("client", ClientMessage), ("room", c_long * 24)]


display = x11.XOpenDisplay(None)
if not display:
    sys.exit("there is no screen")


def atom(name):
    return x11.XInternAtom(display, name, 0)


def numbers(window, name):
    """The numbers that a window says about itself under this name."""
    kind, size, count, left = c_ulong(), c_int(), c_ulong(), c_ulong()
    data = POINTER(c_ubyte)()
    x11.XGetWindowProperty(
        display, window, atom(name), 0, 32, 0, ANY_TYPE,
        byref(kind), byref(size), byref(count), byref(left), byref(data),
    )
    if not data:
        return []
    found = cast(data, POINTER(c_ulong))[: count.value] if size.value == 32 else []
    x11.XFree(data)
    return found


def windows(parent, depth=3):
    """A desktop puts each window into one of its own, so this looks inside too."""
    if depth == 0:
        return []
    root, above, count = c_ulong(), c_ulong(), c_uint()
    children = POINTER(c_ulong)()
    x11.XQueryTree(
        display, parent, byref(root), byref(above), byref(children), byref(count)
    )
    if not children:
        return []
    found = children[: count.value]
    x11.XFree(children)
    return found + [inside for one in found for inside in windows(one, depth - 1)]


def is_seen(window):
    """Menus and hints are windows too, but only a real one has a title."""
    about, title = Attributes(), c_void_p()
    x11.XGetWindowAttributes(display, window, byref(about))
    x11.XFetchName(display, window, byref(title))
    has_title = bool(title) and cast(title, c_char_p).value != b""
    if title:
        x11.XFree(title)
    return has_title and about.map_state == VIEWABLE


def press_x(window):
    event = Event()
    event.client.type = CLIENT_MESSAGE
    event.client.window = window
    event.client.message_type = atom(b"WM_PROTOCOLS")
    event.client.format = 32
    event.client.data[0] = delete
    x11.XSendEvent(display, window, 0, 0, byref(event))


wanted, program = sys.argv[1], int(sys.argv[2])
delete = atom(b"WM_DELETE_WINDOW")
found = [
    window
    for window in windows(x11.XDefaultRootWindow(display))
    if program in numbers(window, b"_NET_WM_PID")
    and delete in numbers(window, b"WM_PROTOCOLS")
    and is_seen(window)
]
if wanted == "count":
    print(len(found))
elif found:
    press_x(found[0])
else:
    sys.exit(f"program {program} has no window to close")
x11.XCloseDisplay(display)
