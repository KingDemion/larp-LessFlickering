# DLSS Ray Reconstruction integration

## Status

This document tracks the staged work toward a genuine NVIDIA DLSS Ray
Reconstruction (RR) integration. The current code adds only the user request
setting; it does **not** load an RR plugin, tag RR resources, dispatch RR, or
change the existing DLSS Super Resolution (SR) path.

Set `LARP_DLSS_RR` to:

- `0`, `off`, `false`, or `disabled` to opt out.
- `1`, `on`, `true`, or `enabled` to explicitly request RR once supported.
- `auto` (the default) to allow future runtime capability detection.

An enabled request is not proof of support or activation. Until the integration
is complete, the existing renderer remains unchanged.

## Implementation stages

1. **Configuration scaffold** — add a typed, tested request setting. (This PR.)
2. **SDK pin and ABI** — choose and pin a NVIDIA Streamline SDK release; derive
   plugin names, feature identifiers, structs, and function signatures from
   that release's headers and samples. Do not guess ABI values.
3. **Runtime discovery** — load and validate the RR plugin alongside the
   existing Streamline runtime, query support on the active D3D12 adapter, and
   report a precise unsupported reason.
4. **Input audit** — use GPU captures to identify whether the title supplies
   noisy HDR radiance, diffuse/specular albedo, normal/roughness, depth,
   motion vectors, and the specular reflection data required by the pinned SDK.
   Record formats, dimensions, color spaces, coordinate conventions and
   resource states.
5. **Resource production and tagging** — capture existing guides or add
   shader instrumentation where they are absent. Do not substitute unrelated
   textures or already-denoised / tone-mapped color for noisy radiance.
6. **RR dispatch** — tag the complete per-frame input set, set camera/jitter/
   exposure constants, handle history invalidation, perform D3D12 barriers,
   and dispatch RR before DLSS SR.
7. **Validation** — verify the RR output is the actual SR input in a GPU
   capture; test camera cuts, dynamic objects, reflections, resolution changes,
   HDR, fallback, and interaction with Frame Generation.

## Safety and fallback requirements

- Keep the existing DLSS SR and FSR paths unchanged until RR output has been
  validated.
- An explicit RR request must never bypass runtime/adapter/input validation.
- Missing plugin, unsupported adapter, missing guide buffer, invalid format,
  or dispatch failure must produce a useful diagnostic and fall back to the
  existing upscaler path.
- Reset RR history on camera cuts, resolution changes, device loss, and any
  event that invalidates temporal correspondence.
- Keep the RR plugin/runtime version aligned with the pinned Streamline SDK.
- Do not infer RR support from an RTX model name alone; query the runtime on
  the active adapter.

## Known integration risk

Larp translates a title's D3D12.X work to host D3D12. Its existing ray-tracing
support and its existing DLSS SR dispatch do not, by themselves, establish that
the title exposes the noisy lighting and material/motion guides RR needs.
That must be demonstrated with captures before an RR dispatch can be enabled.
