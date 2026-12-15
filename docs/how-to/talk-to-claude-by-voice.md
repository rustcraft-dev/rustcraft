# Talk to Claude by voice

The game can write what you say in the field of Claude's drawer (`/claude`), for you to read
over and send. It records the microphone itself and hands the recording to whisper.cpp, a
program you install: nothing leaves the computer, and nothing is sent to Claude before you press
Enter.

It is an option of the build, off by default: the builds of the CI and of the releases do not
have it.

## Turn it on

1. Build the game with the feature `voice`:

   ```sh
   cargo run -p rustcraft-game --features voice
   ```

   It adds no native build: the microphone is read by `cpal`, which the game's audio already
   builds.

2. Install whisper.cpp, whose program is `whisper-cli` (the package `whisper.cpp` of most
   distributions, or a build of <https://github.com/ggml-org/whisper.cpp>). The game looks for
   `whisper-cli`, `whisper-cpp` and `whisper.cpp` on `PATH`.

3. Download a model, a `ggml-*.bin` file, into `<game folder>/agent/whisper/`: `ggml-base.bin`
   (about 140 MB) works, `ggml-small.bin` (about 470 MB) understands French better. With
   several, the game takes the largest.

   ```sh
   mkdir -p <game folder>/agent/whisper
   curl -L -o <game folder>/agent/whisper/ggml-small.bin \
     https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin
   ```

## Use it

In a world of your own, hold **Right Alt** (Controls → "Talk to Claude by voice"), speak, and
release: the drawer opens on Claude, says it listens, then that it writes, and the words land in
the field after what it held. A recording stops by itself after 30 seconds.

When something is missing, the line over the field says what: the program, the model (and the
folder it is looked for in), the microphone, or what whisper said when it failed.

## Settings

`<game folder>/agent/whisper/voice.json`, optional, every field optional:

```json
{
  "program": "/opt/whisper.cpp/build/bin/whisper-cli",
  "model": "ggml-small.bin",
  "language": "fr",
  "threads": 4
}
```

- `program`: a path, or a name looked for on `PATH`.
- `model`: a path, relative to the folder of whisper.
- `language`: a code of whisper (`fr`, `en`, `auto`...); by default the language of the game.
- `threads`: handed to `-t`.

The last recording stays in the folder as `last.wav`, to try whisper on it by hand:
`whisper-cli -m ggml-small.bin -f last.wav -l fr -nt`.

## In the code

`crates/client/src/ui/hud/claude/voice.rs` (the key, the microphone, the drawer) and `whisper.rs`
(the WAV, the command, the reading of its output; tested with a fake program, also without the
feature).
