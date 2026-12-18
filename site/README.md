# npltz website

Static landing page for npltz.

## Preview

From the repository root:

```sh
python3 serve.py
```

Serves at `http://localhost:8000/site/`.

## Build

```sh
sh site/build.sh
```

Writes `site/dist/` for any static host. The release preview workflow refreshes `.github/preview.gif` and `site/preview.png`.
