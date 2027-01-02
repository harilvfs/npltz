<p align="center">
  <img src="../site/terminal.png" alt="npltz calendar terminal icon" width="112">
</p>

<h1 align="center">npltz</h1>

<div align="center">

[![Built With Ratatui][ratatui]][ratatui-link]
[![Build Status][check]][check-link]
[![Crates.io][crates]][crates-link]
[![Downloads][downloads]][downloads-link]
[![License][license]][license-link]

</div>

**[npltz](https://github.com/harilvfs/npltz)** is a free and open-source, keyboard-driven Nepali calendar (Bikram Sambat) for your terminal, built in Rust with [`ratatui`](https://github.com/ratatui-org/ratatui). Browse BS dates with matching AD dates, convert both ways, and export months to your calendar app, fully offline.

> There is also a native Android app: **[npltz for Android](https://github.com/harilvfs/npltz-android)**.

<div align="center">

[Website](https://harilvfs.github.io/npltz/) •
[Install](https://harilvfs.github.io/npltz/#install) •
[Usage](https://harilvfs.github.io/npltz/#usage) •
[Themes](https://harilvfs.github.io/npltz/#themes) •
[Changelog ⇢](https://github.com/harilvfs/npltz/blob/main/CHANGELOG.md)

</div>

## Preview

<p align="center">
  <img src="https://raw.githubusercontent.com/harilvfs/npltz/refs/heads/main/.github/preview.gif" alt="npltz preview" />
</p>

> Preview by: [vhs](https://github.com/charmbracelet/vhs)

## Quick start

```sh
curl -fsSL npltz.chalisehari.com.np/install | sh
```

The install script detects Linux or Termux and your architecture, then installs the correct binary. Cargo, pre-built binaries and source builds are covered on the [website](https://harilvfs.github.io/npltz/#install).

Press `?` inside the TUI for every keyboard shortcut. Commands for conversion, export, themes and Termux are documented on the [website](https://harilvfs.github.io/npltz/#usage).

## Contributing

See [CONTRIBUTING.md](https://github.com/harilvfs/npltz/blob/main/.github/CONTRIBUTING.md) for guidelines.

## Community

Join the [Discord](https://discord.com/invite/8NJWstnUHd) for discussions and yapping.

## Thanks

Special thanks to [medic](https://github.com/medic) for the [`bikram-sambat`](https://github.com/medic/bikram-sambat) library that provided the verified calendar data, and to other open-source devs maintaining the awesome crates and tools that npltz depends on. Appreciate that.

## License

npltz is under the MIT license. See [LICENSE](https://github.com/harilvfs/npltz/blob/main/LICENSE) for details.

Made with ❤️ by Hari Chalise in Nepal.

<!-- Badges -->

[ratatui]: https://img.shields.io/badge/Built_With-Ratatui-000?logo=ratatui&logoColor=fff&labelColor=000&color=fff
[ratatui-link]: https://ratatui.rs/
[check]: https://img.shields.io/github/actions/workflow/status/harilvfs/npltz/ci.yml?branch=main&style=flat&color=fff&labelColor=000&logo=GitHub%20Actions&logoColor=fff&label=CI
[check-link]: https://github.com/harilvfs/npltz/actions/workflows/ci.yml
[downloads]: https://img.shields.io/github/downloads/harilvfs/npltz/total?style=flat&color=fff&logoColor=fff&labelColor=000&logo=github
[downloads-link]: https://github.com/harilvfs/npltz/releases/latest
[crates]: https://img.shields.io/crates/v/npltz?style=flat&logo=rust&color=fff&logoColor=fff&labelColor=000
[crates-link]: https://crates.io/crates/npltz
[license]: https://img.shields.io/github/license/harilvfs/npltz?color=fff&labelColor=000&style=flat&logo=github&logoColor=fff
[license-link]: https://github.com/harilvfs/npltz/blob/main/LICENSE
