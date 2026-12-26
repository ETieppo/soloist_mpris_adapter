# soloist_mpris_adapter

MPRIS bridge for Spotify Soloist. It exposes the headless Spotify Connect daemon
on D-Bus, so `playerctl`, media keys, status bars and Bluetooth headset buttons
can see and control it.

## Install

Runs on macOS and Linux. Requires Rust and a running D-Bus session bus.

```sh
cargo install --locked --git https://github.com/etieppo/soloist_mpris_adapter
```

macOS does not ship D-Bus:

```sh
brew install dbus
brew services start dbus
```

## Usage

Start Soloist with its WebSocket API enabled, then the adapter with the
same directory

```sh
soloist --device-name <name> --ws 127.0.0.1:0 --data-dir ~/.local/share/soloist
soloist_mpris_adapter --data-dir ~/.local/share/soloist
```

Without `--data-dir`, the adapter uses `$XDG_DATA_HOME/soloist`, or
`~/.local/share/soloist` if the variable is not set. On macOS, Soloist's own
default is `~/Library/Application Support/soloist`, so pass the flag there.

The adapter exits when Soloist disconnects, or right away if another instance is
already running. It does not reconnect, start it again after restarting Soloist.

## Control

Any MPRIS client can control the player, which is named `soloist`. With
`playerctl` on Linux:

```sh
playerctl -p soloist play-pause
playerctl -p soloist next
playerctl -p soloist volume 0.5
playerctl -p soloist metadata
```

Playback, seek, volume, shuffle, track metadata and opening `spotify:` URIs are
supported. `Stop` pauses. Loop mode and track lists are not supported.

If you use nvim, perhaps mine [nvim config](https://github.com/etieppo/nvim) will be
a great place to test(it get some plugins and a lot of lang treesitters), open,`:Max`(enable features that can't be included into servers, like the music module), `:Deps i` (install some needed including this adapter) and press `<leader>mm`
