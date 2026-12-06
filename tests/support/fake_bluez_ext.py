"""axross's fake BlueZ (named by AMP_FAKE_BLUEZ: the copy beside this file,
fake_bluez.py - see VENDORED - or an axross checkout's) with what the
player's Keep-connected tests need on top, without changing it:

* ``disconnected`` path, reason - BlueZ 5.83's Device1 ``Disconnected``
  signal (``ss``: the reason, a message), then Connected false - BlueZ's own
  order (the signal goes out at once, the property change after it).

Run as the fake itself is (``DBUS_SESSION_BUS_ADDRESS`` set); the fake is
loaded from its file, so a newer axross fake is taken as it is.
"""

from __future__ import annotations

import importlib.util
import os
import sys


def _load():
    path = os.environ["AMP_FAKE_BLUEZ"]
    spec = importlib.util.spec_from_file_location("fake_bluez", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main() -> int:
    base = _load()

    class FakeBluez(base.FakeBluez):
        def command(self, cmd: dict):
            if cmd.get("op") == "disconnected":
                path = cmd["path"]
                self.emit(path, base.DEVICE, "Disconnected", "ss",
                          (cmd["reason"], cmd.get("message", "")))
                self.remove_gatt(path)
                self.set_props(path, base.DEVICE,
                               {"ServicesResolved": False, "Connected": False})
                return True
            return super().command(cmd)

    if not os.environ.get("DBUS_SESSION_BUS_ADDRESS"):
        print("DBUS_SESSION_BUS_ADDRESS is not set", file=sys.stderr)
        return 2
    FakeBluez().run()
    return 0


if __name__ == "__main__":
    sys.exit(main())
