# The Android app

The game on phones and tablets: the same client and embedded server as the desktop's, built as
the shared library `crates/android` and run by a GameActivity (this Gradle project). Solo worlds,
the Abyss and its mods, and the servers of the network all work there; the fingers play it
(`crates/client/src/input/touch/`) and the phone's keyboard types in its text fields.

## Build and run

```sh
just android                       # build, install on the device adb sees, start, follow the log
just android -- --bench abyss      # the same, with the client's options (a debuggable APK only)
just android --abi x86_64          # for the emulator
just android-build --release       # a release APK, printed at the end
just android-check                 # cargo check for arm64, as `just prepush` and the CI run it
```

`tools/dev/android.sh` does it all; its header lists its options. It needs:

- the Android SDK (`ANDROID_HOME`, else `~/Android/Sdk`) with platform 36, build-tools 37 and an
  NDK (`ndk;30.0.16248370`; `ANDROID_NDK_HOME` names another);
- a JDK 17 or later and Gradle 9 (`gradle`); Gradle fetches the Android plugin and the libraries;
- the Rust targets `aarch64-linux-android` (phones) or `x86_64-linux-android` (the emulator),
  which the script adds.

A build makes, in order: the mods of the packs of `assets/content/` (`tools/dev/build-mods.sh`),
the library in the `play` profile (`release` with `--release`) with the NDK's clang for
Android 10 (API 29), the asset pack (`tools/dev/web-pack.py --with-mods`, the web's pack with the
built mods), both under `app/rust/` (ignored by git), then the APK. The library is built with
`CARGO_RESOLVER_FEATURE_UNIFICATION=selected`: unified over the workspace, the desktop's features
(Bevy linked dynamically, the file watcher) would come along. Its dependencies are Android's
alone, so the desktop's build of Bevy never sees its features.

A release APK is signed with the key `RUSTCRAFT_ANDROID_KEYSTORE` names
(`RUSTCRAFT_ANDROID_KEYSTORE_PASSWORD`, `RUSTCRAFT_ANDROID_KEY_ALIAS`,
`RUSTCRAFT_ANDROID_KEY_PASSWORD`), else with the debug key of the machine.

## The published APK

The CI builds it (`.github/workflows/android.yml`): after each nightly, as
`rustcraft-nightly-android-aarch64.apk` in the pre-release `nightly`, and for each stable release
(`release.yml`), as `rustcraft-<tag>-android-aarch64.apk` beside the archives; the download page
of the site links the latest. It is signed with the project's release key, kept in the
repository's secrets (`RUSTCRAFT_ANDROID_KEYSTORE_B64`, the PKCS12 keystore in base64, and
`RUSTCRAFT_ANDROID_KEYSTORE_PASSWORD`, `RUSTCRAFT_ANDROID_KEY_ALIAS`,
`RUSTCRAFT_ANDROID_KEY_PASSWORD`). Android installs an update only over an app signed with the same
key: the key never changes, and a build without it fails rather than sign with another one. The
`versionCode` is the number of commits, which grows from one APK to the next.

## How the game runs there

- **The activity** (`app/src/main/java/dev/rustcraft/game/MainActivity.java`): GameActivity
  2.0.2, the version whose C sources android-activity 0.6 builds into the library. It hides the
  system bars, draws the game under the notch and tells it the margins to keep clear of it
  (`ui/widgets/safe_area.rs`), turns Back into Escape (pause, close a menu) instead of
  leaving the game, sends the keys to the game rather than to GameTextInput, which would keep them
  all once the keyboard has shown, sets up the soft keyboard, copies to the clipboard, and writes the
  arguments of a development launch (`--es args "..."`, debuggable APKs only) to
  `files/launch-args.txt`.
- **The data** (`crates/android/src/data.rs`): the APK carries the asset pack as
  `assets/assets-<hash>.pack`. At the first start of each version it is written out into the
  app's files as `files/data`, which the game reads with `std::fs` as on the desktop (`bin/../data`,
  `BEVY_ASSET_ROOT` being `files/bin`). Saves and settings are under `files` (`HOME`), the mods
  compiled by Cranelift in the app's cache (`XDG_CACHE_HOME`), which Android may empty.
- **The GPU**: Vulkan 1.1, required by the manifest. Wireframes (`POLYGON_MODE_LINE`) are not
  asked for: many phone GPUs lack them.
- **The screen**: the window's scale factor is lowered so that its logical height is at least
  600 px (`ui/widgets/scale.rs`), the height the game's screens are laid out for; Android's own
  would leave a phone in landscape about 410.
- **Text**: Bevy opens the soft keyboard when a text field takes the focus, but winit drops the
  text typed on it; `ui/widgets/soft_keyboard.rs` mirrors GameActivity's text state and the
  focused field into one another, the caret and the selection too, opens the keyboard only for a field that was touched, and
  slides the screen up so that the field stays in sight above it.
- **First settings**: `VideoSettings::mobile()`: distance 6, no shadows, low shaders, flat
  clouds, no MSAA, 75 % render scale, 30 frames a second held by the adaptive quality.
- **The background** (`crates/client/src/lifecycle.rs`): when Android suspends the app, a solo world is
  saved and the sound stops until it comes back. Android may freeze the process meanwhile, the
  embedded server with it: neither side counts more than a second of silence at once
  (`network/pump.rs`, `SoloNetcode` in `crates/server/src/init.rs`), or the session would end on the
  way back.
- **Quitting**: when the game ends, its process ends too, after a panic as well
  (`crates/android/src/lib.rs`; `StoppedActivity`, in a process of its own, then tells the player), and when Android destroys the activity (`MainActivity.onDestroy`):
  Android would keep it for the next launch, and Bevy cannot start twice in one process.
- **Secrets**: GameTextInput logs what is typed; a release APK is built without debug lines
  (`app/proguard-rules.pro`). The backups leave the session of the account out (`res/xml/`).

## The emulator

An AVD with an x86_64 image of Android 16 runs the x86_64 build (`--abi x86_64`) on the host's
GPU:

```sh
emulator -avd <name> -memory 4096 -no-window -no-audio -gpu host &
adb exec-out screencap -p > screen.png
adb shell input tap X Y; adb shell input swipe X1 Y1 X2 Y2 MS
```

`input tap` presses for a few milliseconds, less than a frame of the emulator, and the menus
miss such a touch; press with `input swipe X Y X Y 300`.

What an older or newer Android does otherwise, and how to see it:

- The image of Android 10 has no Vulkan that the game can use on every host: it then shows what a
  phone without a fit driver does.
- Back and the soft keyboard: try Android 12 and 14 too; Back is a key on the first, a callback from
  Android 13 on.
- A game frozen in the background: `adb shell am freeze --sticky dev.rustcraft.game`, half a minute,
  then `adb shell am unfreeze --sticky dev.rustcraft.game`.
- An activity made again: `adb shell settings put secure font_weight_adjustment 300`, then `0`.

It says nothing of the speed of a phone's GPU: measure on a phone.
