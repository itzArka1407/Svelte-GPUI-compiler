# SVELTE-TO-GPUI
A minimal compiler to convert svelte code into gpui

## Main objectives:
- Keep it fast: Many files have to be converted at the same time.
- Robust: Code should be correctly converted without errors. For unsupported components in svelte and native web tech - a compilation error is preferred.
- Performant code(on the generated GPUI side) is NOT the top priority as of now.

## Proposed architecture:
- Use no. of OS threads for parallelism - as for concurrency, FOR NOW - the design does not rely on concurrency. This is the prescribed design -- might be changed in future if needed.
- The conversion if per-file. It is a `.<src-extension>` to `.rs` conversion.
