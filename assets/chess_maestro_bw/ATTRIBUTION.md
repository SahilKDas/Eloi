# Maestro BW chess pieces

The twelve PNG files in this directory are 512-by-512 transparent raster
conversions of the
`chess_maestro_bw` piece set from
[Kadagaden/chess-pieces](https://github.com/Kadagaden/chess-pieces/tree/master/chess_maestro_bw).

- Creator and source repository: Kadagaden, `chess-pieces`
- Upstream note: a black-and-white version of the Lichess Maestro set
- License: [Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/)
- Changes to the artwork: converted from SVG to PNG without visual alterations

The Rust four-player renderer tints the white-piece images Red, Blue, Yellow,
and Green at runtime and generates area-averaged mip levels for smooth resizing.
The two-player window's brainrot mode draws cartoon faces, limbs and props over
the white pieces at runtime. The source PNG files remain unchanged.

Eloi's board, highlights, panels, buttons, labels, and other interface graphics
are generated in code. Only these twelve piece PNGs are used from the upstream
asset repository.
