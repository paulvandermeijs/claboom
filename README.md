# Claboom

A turn-based artillery game in the spirit of Scorched Earth, sculpted in clay. Tanks take turns lobbing shells over a layered landscape that is scooped out, tunnelled and piled up as they play.

It is written in Rust with [Bevy](https://bevy.org) and [Rapier](https://rapier.rs). Every model, sound and landscape is made by code. The only asset files are the typeface and the pictures of the interface, which a script bakes.

## Installation

Install [Rust](https://rustup.rs). On Linux, Bevy also needs a few system libraries:

```bash
sudo apt-get install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

## Usage

Start the game:

```bash
cargo run --release
```

| Action          | Keyboard             | Mouse or touch                                  |
| --------------- | -------------------- | ----------------------------------------------- |
| Aim             | Left and right arrow | Drag away from your tank, or turn the dial      |
| Power           | Up and down arrow    | Drag further from your tank, or along the balls |
| Aim precisely   | Hold Shift           |                                                 |
| Choose a weapon | Q and E              | Tap a weapon in the console                     |
| Fire            | Space                | Fire button                                     |

### Browser

Build the browser version into `dist/` and serve it with any static file server:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version "$(cargo pkgid wasm-bindgen | cut -d@ -f2)"
web/build.sh
```

### Interface

The cardboard and clay of the interface is drawn by `tools/ui_art` and baked into `assets/ui`. Bake it again after a change:

```bash
pip install numpy scipy pillow
python3 tools/ui_art/bake.py
```

### Pictures

`CLABOOM_CAPTURE` plays a short script and takes pictures, which helps to check the look without playing:

```bash
CLABOOM_CAPTURE="wait:2,key:enter,wait:3,shot:battle.png,wait:1,quit" cargo run --release
```

## Credits

- The clay shader follows the material of [claymation](https://github.com/fournarin/claymation) by Narinthon Yangngam, under the MIT license in [LICENSE-claymation](LICENSE-claymation).
- The typeface is [Bagel Fat One](https://github.com/JAMO-TYPEFACE/BagelFat), under the SIL Open Font License in [assets/fonts/OFL.txt](assets/fonts/OFL.txt).
