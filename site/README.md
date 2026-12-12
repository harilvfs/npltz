# npltz website

The landing page for npltz is a static HTML, CSS and JavaScript site. It mirrors the terminal app: keyboard-first copy, a terminal preview, the same nine themes and the same English and Nepali languages. Inter is bundled locally under the SIL Open Font License.

It does not use an API, a framework or the calendar data file. Everything on the page is static.

## Run locally

From the repository root, run:

```sh
python3 serve.py
```

The script opens the site at `http://localhost:8000/site/`. Pass a starting port as the first argument, or use `--no-open` to keep it from opening a browser. If that port is busy, it tries the next available port.

## Build a self-contained deploy folder

From the repository root, run:

```sh
sh site/build.sh
```

This creates `site/dist/` with the page, styles, script, fonts, icons and the preview taken from `.github/preview.gif`. Deploy the contents of `site/dist/` to any static host. The generated folder is ignored by Git.

The release preview workflow refreshes `.github/preview.gif` and `site/preview.png`, and the next Pages build picks both up automatically.
