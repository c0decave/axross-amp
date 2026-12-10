# Graphics

Back to the [README](../README.md) - the overview: the [extended README](README-extended.md).

The window is drawn by the GPU through wgpu.

## The setting

- **Options › Graphics**: *Auto*, *Power saving*, *High performance*; it names the adapter in use.
  The choice is taken at the next start.
- **Auto** with an integrated and a dedicated GPU: the integrated one on a machine with a battery
  (a player sits on one for hours), the dedicated one without (Linux and Windows say which it
  is; elsewhere the integrated one).
- A software adapter (llvmpipe, WARP) only where there is no GPU.
- *Power saving* on a desktop draws the shader faces slower on a 4K monitor than the dedicated
  card would.

## Variables

The environment decides instead of the setting; a start whose graphics cannot be set up names
these variables.

| Variable | What it does |
|---|---|
| `WGPU_BACKEND` | the backends asked at all: `vulkan`, `gl`, `metal`, `dx12` (several with commas) |
| `WGPU_ADAPTER_NAME` | the adapter whose name holds this (any case), e.g. `WGPU_ADAPTER_NAME=nvidia` |
| `WGPU_POWER_PREF` | `low` (the integrated GPU) or `high` (the dedicated one) |
| `AMP_GPU_SHADERS` | `1` / `0`: the shader faces by the GPU's shaders or drawn by the CPU, whatever was measured at the start |

## A laptop with two GPUs (Linux: Optimus, PRIME)

The integrated GPU draws the desktop and an OpenGL program sees only it (with no Vulkan loader,
wgpu draws with OpenGL). Where the setting wants the dedicated GPU (High performance, or Auto
without a battery), the player asks for it before any graphics start (src/offload.rs):

- it reads `/sys/class/drm`: each GPU's vendor, which one drew the boot screen, its driver (an
  AMD APU and an AMD card told apart by their memory);
- NVIDIA's own driver: `__NV_PRIME_RENDER_OFFLOAD=1`, `__GLX_VENDOR_LIBRARY_NAME=nvidia`,
  `__VK_LAYER_NV_optimus=NVIDIA_only` (and NVIDIA's EGL vendor file);
- a Mesa driver (nouveau, amdgpu, radeon): `DRI_PRIME=1`;
- variables you set yourself are left as they are;
- a window the dedicated GPU cannot give is made again at once on the integrated one (from a
  terminal, by the copy in the background too).

## Finding out what happened

- Options › Graphics says what was done.
- `axross-amp --adapters` lists every adapter by API, the one the window would draw with and the
  note - paste it into a bug report.
- Installing the Vulkan loader lets wgpu see both GPUs by Vulkan: Debian / Ubuntu `libvulkan1`,
  Fedora `vulkan-loader`, Arch `vulkan-icd-loader`.
