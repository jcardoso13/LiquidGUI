#!/bin/sh
# LiquidGUI launcher.
#
# The real binary lives in /usr/lib/liquid-gui/. This wrapper only sets up
# the environment where the defaults don't work out of the box:
#
#  * WSL/WSLg: some setups can't create an EGL/GLX context with the
#    virtualized GPU driver, so fall back to Mesa's software renderer and
#    the X11 backend. Set LIQUIDGUI_NATIVE_GL=1 to opt out.

if [ -z "$LIQUIDGUI_NATIVE_GL" ] && grep -qi microsoft /proc/version 2>/dev/null; then
    unset WAYLAND_DISPLAY
    LIBGL_ALWAYS_SOFTWARE=1
    GALLIUM_DRIVER=llvmpipe
    export LIBGL_ALWAYS_SOFTWARE GALLIUM_DRIVER
fi

exec /usr/lib/liquid-gui/liquid-gui "$@"
