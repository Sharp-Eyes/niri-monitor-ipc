# niri-monitor-ipc

Crummy [niri-ipc](https://docs.rs/niri-ipc/latest/niri_ipc/)-based tool to support my monitor's Picture-by-Picture mode for the scrolling window manager [niri](https://github.com/YaLTeR/niri).

I don't expect anyone else to *ever* need this but at least I can't lose it anymore! Thanks, GitHub!

niri-monitor-ipc is designed for a single 32:9 5120x1440 monitor that can split into two 16:9 2560x1440 monitors;
even if it is configured as one monitor, two outputs are connected (two physical DisplayPort connections). These numbers should be trivial to change if you, by whatever miracle, have the same needs on a different monitor.

niri-monitor-ipc relies on niri config [include](https://github.com/YaLTeR/niri/wiki/Configuration:-Include)s: There's separate configs for Fullscreen mode and PbP mode. Finally, a third config file contains only an include for the appropriate mode config. This third file is included by the main niri config.

## What does this do?
My niri config looks like this:
```
~/.config/niri
├── config.kdl
├── subconfigs
│  └── monitor
│     ├── fullscreen.kdl
│     ├── pbp.kdl
│     └── include.kdl
```
<details>
<summary>Config details</summary>

- ``fullscreen.kdl`` contains the [output](https://github.com/YaLTeR/niri/wiki/Configuration:-Outputs) settings for fullscreen mode:
``DP-1`` set to ``5120x1440@240hz`` and ``DP-2`` set to ``off``;
- ``pbp.kdl`` contains the output settings for pbp mode: both ``DP-1`` and ``DP-2`` set to ``2560x1440@120hz``;
- ``include.kdl`` contains a single line: either ``include "fullscreen.kdl"`` or ``include "pbp.kdl"``. This is set by this rust script;
- ``config.kdl`` sets all the other settings and contains ``include "subconfigs/monitor/include.kdl"``.
</details>

The rust script keeps track of the current monitor mode by checking the connected outputs for whether they support the full width of 5120 pixels.
It then listens for updates to the connected outputs; if the mode changes, it changes ``include.kdl`` to include either ``fullscreen.kdl`` or ``pbp.kdl`` according to the new mode.

Why did I do this with three different config files? Honestly just so that there's as little dynamic config as possible, in some vague hope that there's fewer things that can go wrong. It's probably somewhat rough on the config parser, but... it works!
