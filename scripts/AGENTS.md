# Development Scripts

- `make_zoom_screenshots.py`: crops full-screen captures into the images in `resources/screenshots/`. Inputs are hard-coded dated `Screenshot_*.png` names with fixed crop geometry/heights, read from `~/Pictures/Screenshots` by default (`--source-dir`, `--destination-dir` override; default destination is `resources/screenshots`). It shells out to ImageMagick `convert`.

When regenerating, update the input file names and crop geometry in the script's tables first. Not shipped in releases.
