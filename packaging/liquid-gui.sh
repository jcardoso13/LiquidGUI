#!/bin/sh
# LiquidGUI launcher.
#
# The real binary lives in /usr/lib/liquid-gui/. GPUI uses wgpu/Vulkan with
# automatic Wayland/X11 detection and software fallback where needed.
# Set WGPU_BACKEND or GPUI_* environment variables if you want to override
# backend selection on unusual display setups.

exec /usr/lib/liquid-gui/liquid-gui "$@"
