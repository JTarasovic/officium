# The app icon

An open book with a ribbon marker, in the app's colors: the rubric red
`#9b1c1c`, paper `#f7f3ea` and ink `#1f1f1f`. Original to officium.

- `officium.svg`: the master, on a 1024 canvas. The tile is macOS's 824-unit
  rounded square, 100 in from each edge, with a lighter edge so it holds its
  shape on a dark background; the drawing keeps to a 32-unit grid.
- `officium-16.svg`: the 16 px icon, drawn on the pixel grid.
- The rest is made from these two: change an SVG, then

  ```sh
  mise run icons   # cargo xtask icons, with resvg from mise.toml
  ```

  and commit what it writes: `officium-<size>.png` (16 from
  `officium-16.svg`, 24 to 1024 from `officium.svg`), `officium.ico` (16, 24,
  32, 48, 64, 256) and `officium.icns`, packed from a full `.iconset` (16 to
  512, @1x and @2x) that it leaves in `target/icons/`.
