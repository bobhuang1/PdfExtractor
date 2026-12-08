# Patches kept with the cycles that measured them

Each file is a build this repository measured and did not keep at the time. During its cycle it lived
in `/tmp`; it is kept here so a temporary directory is not the only copy, and so the queue of priced
trades is visible in the tree rather than in a shell's history. Nothing here is applied by the build.

| File | Cycle | Status |
| --- | --- | --- |
| `c142-display_cut.patch` | C142 | Refused then. Its position cut is part of C143's patch. |
| `c143-display_split.patch` | C143 | **Landed at C151** (+13 `formula`, +3 `text` for 12 one-sided rows). The file is the pre-rebase patch: applying it to a tree after C149 needs one edit, because `hanging_edge` returns a `Hanging` and not the bare `f64` the patch's `display_equation` reads. |

Two other patches from the same rounds were never archived because they landed in their cycle:
C137's `list_item` pass (landed at C141) and C145's hanging split (landed at C149).

C150's insertion build was measured and reverted; it has no file here because C152 superseded it —
the order score now reads the blocks a reference tree never reached at the place their own boxes
name, while the alignment, the rows and every reading stay as they were.
