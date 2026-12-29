# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Fixed

- Ctrl-C in a script over Ruby 1.9.2 that waits in a read such as `gets` always raises
  `Interrupt`. Before, about one in two hundred was lost, and the script waited on.
- The Android APK carries `THIRD-PARTY.md` and the licence texts of the bundled Ruby,
  Oniguruma and CORE-MATH, below `assets/`. Before, only the other packages did.

## [0.5.0] - 2026-12-26

A release for safety and for games that failed or hung. A game's scripts can no longer end
another process with `Process.kill` or start a command where they are not confined, a guest
process that stops answering no longer holds the program, and crashes that fuzzing found in
both interpreters and in the image decoders are fixed. In games: the RGSS classes work from
script threads in VX Ace, MIDI plays at every pitch, bitmaps of the largest size reach the
screen, and the window of a game that never ends its scripts can be closed. Input recordings
made with 0.4.1 are not read.

### Security

- With the process functions off, the default, `open`, `IO.read`, `IO.foreach`,
  `IO.readlines` and `File.read` and the like with a name that starts with `|`, and over
  Ruby 1.9.2 `IO.binread`, start no command, and `Process.kill` signals nothing: each
  returns `nil` and says so on the error stream. Before, Ruby 1.8.7 ran the command of
  `open` and both interpreters that of the class methods of `IO` where the guest is not
  confined (macOS, `--sandbox off`, a guest on a thread). `--allow-process-functions` lets
  them run as before.
- `autoload` in a game of XP or VX, and in a script over Ruby 1.8.7, locates its file by
  the rule of `require` at the call: a file outside the game directory raises `LoadError`
  there, as in a game of VX Ace, where before the interpreter loaded it.
- The program takes the number and user of every guest process that connects from the
  kernel (`SO_PEERCRED`, on macOS `LOCAL_PEERPID`) and refuses one of another user or one
  that attaches under another number; the first has to be the guest process it started.
  Before, a guest could name any process, its own group with 0, and have it ended.
- The seccomp filter of a confined guest process, on Linux and Android, answers `EPERM` to
  `kill`, `tkill`, `rt_sigqueueinfo`, `rt_tgsigqueueinfo` and `pidfd_send_signal`, so a
  script's `Process.kill(9, Process.ppid)` no longer ends the window. `tgkill` stays allowed
  for `raise` and `pthread_kill`; only where the kernel has Landlock ABI 6 (Linux 6.12) do
  the Landlock rules also keep it from reaching other processes. Below ABI 6 and on Android,
  native code that a guest already runs could still signal another process with `tgkill`.
- The answers saved, loaded and failed load come from the program alone; a running guest
  that sends them is ignored with a warning, instead of making the window forget its
  resources and stop its audio. A guest that cannot be copied still reports its failed save.

- The regular expression engine of Ruby 1.8.7 no longer reads past the subject when a
  class, `\w` or `\W` matches a character cut off by the end of the subject and a word
  boundary (`\b`, `\B`) follows, as the nightly fuzz run 40296906749 found; such a match
  ends at the end of the subject instead of past it. Ruby 1.9.2 refuses such a subject
  before its engine runs.

- A script of XP or VX with a cut-off multibyte character in a constant after `::`, as
  `::O\xea==`, and a file of VX Ace whose `Marshal` data links a symbol to itself from its own
  encoding no longer end the process with an invalid memory access, as the nightly fuzz runs
  of 2026-11-17 to 2026-12-19 found. The second raises `ArgumentError`, "bad symbol".

- The program no longer waits on a guest process: it reads and writes it without
  blocking, so a guest that stops in the middle of a message or stops reading is ended five
  seconds after it was asked to quit instead of holding the program. A guest process may
  send at most 256 MiB of messages that are not frames between two ticks; one that sends
  more is ended with a message that names the bound. A process that connects to the guest
  socket and says nothing no longer stops the program's messages to the game, and an error
  of accepting connections is reported once instead of making the relay spin. An error of
  the framing says why on the error stream.
- A JPEG no longer makes the decoder allocate for its declared size before a scan: a file
  of 200 bytes that declared 16384 by 16384 pixels and had no scan allocated 1.5 GiB and was
  then decoded a second time by `jpeg-decoder`; it is now an error that allocates less than
  a megabyte. The decoder that follows the original holds at most 4 times its output plus
  1 MiB at once (a 4:4:4 picture of 1024 by 1024 about 7 MiB, 13.6 MiB before), and logs
  at debug level why it leaves a file to `jpeg-decoder`.

### Added

- `cargo xtask fuzz jpeg`, `bmp` and `rgssad`: coverage-guided fuzz targets of the JPEG and
  BMP decoders and of the reader of encrypted archives of both versions, which fail on a
  panic, on part of an image and on more memory than the stated bounds. The nightly fuzz job
  runs them beside the six of the interpreters.

### Changed

- The Rust code that bridges Rust and Ruby, host functions, rooting, the protected call and
  the method calls, is shared by both interpreters in the new crate `vkrgss-ruby-glue`,
  generic over a trait of the C API; `vkrgss-ruby-sys` and `vkrgss-ruby192-sys` implement
  the trait and offer the shared items under their former paths. `Ruby::str_new_utf8`
  exists over Ruby 1.8.7 too.
- `Graphics.frame_count` and the byte counts of `Audio.bgm_pos` and `Audio.bgs_pos` make a
  `Bignum` with `rb_ll2inum` instead of evaluating its decimal text.
- Protocol version 16: the bitmap changes of a frame may travel ahead of it in messages of
  their own, `GuestToHost::Bitmaps`, which the host applies with the next frame before its
  own changes and answers with no tick. Recordings of version 15 are not read.
- The largest bitmap is defined once, `vkrgss_proto::MAX_BITMAP_PIXELS`, for the core and
  both compositors; a test ties the limit of the image decoders to it.
- `Scene::extract` returns an error of the bitmap arena instead of a packet without bitmap
  changes, and the binding ends the game with `RunError::Extraction`.
- `cargo xtask xarch compare` reads the list of games, as `check` does, and takes
  `--list`: a game of the first directory has to be in it. A game of the list may set
  `saves = N`, and the comparison fails for it when either side holds fewer saves; its line
  prints `of N expected`.
- A test of `xtask` holds `docs/architecture.md` to the workspace: its crate table to the
  members, its list of where `unsafe` compiles to the attributes of the crates and their
  modules, and the targets named for an interpreter crate to its list. The documents and doc
  comments were brought in line with the code where they disagreed, among them the crates
  and modules that may hold `unsafe`, the targets of Ruby 1.9.2, the hard requirements of
  Vulkan, the places a SoundFont is looked for (also in the usage message), the order of
  encodings of `Game.ini`, and the keys that a key map may put buttons on.

### Fixed

- `cargo xtask xarch` compares every file that a run wrote below the copy of a game,
  whatever its name: one that the game's directory lacks or holds with other bytes, apart
  from the script archive with the probe and the `vkrgss.toml` that `xarch android` writes,
  while it holds what that wrote. Before, a file was a save only when its name
  said so, so `Save/1.rvdata` and `1.cdat` were never compared, while files of the game
  that no run had touched counted as identical saves.

- Over Ruby 1.9.2, a protected call of the host while a `throw` is pending, such as a host
  function that catches the `throw` of the block it yields to and calls into Ruby before
  resuming it, puts the pending `throw` back without `rb_set_errinfo`. Before, that raised
  `TypeError` (`assigning non-exception to $!`) through the frames of the host.
- A fatal error that a host function resumes stays a fatal error, which `rescue Exception`
  does not catch, in both interpreters. Before, it was raised again as an ordinary
  exception that a script could rescue.

- A bitmap of 16384 by 16384 pixels, which the core accepts as the original runtime does,
  reaches the host from a guest process: its pixels go ahead of the frame in messages under
  the bound of the framing. Before, the first frame that drew it ended the session, because
  one message of 1 GiB of pixels passed the bound.

- In a game of VX Ace the RGSS classes work from a script thread as from the main script,
  and bitmaps and scene elements collected while a thread runs are freed. Before, every
  call from a thread, `Thread.new { Bitmap.new(1, 1) }` among them, raised
  `panic in a host function`, `Input.press?` answered `false` there, and what a collection
  on a thread freed stayed in the arena and in the scene. `Graphics.update` from a thread
  returns after its frame, where the original runtime never returns.
- In a game of XP a tilemap takes the symbol numbers it takes on the original runtime:
  `Tilemap.new` interns no name and the first use of slot N of `autotiles` interns `atN`.
  Before, vkrgss interned `tilemap` and `autotile0` to `autotile6`, its own names, so the
  names a game made afterwards had other numbers than on the original.
- A frame whose ops cover more than 2^22 tiles in total, which a packet of the largest
  logical size with a few full-screen ops reaches, is refused as a limit before anything is
  allocated for it, and the previous frame stays. Before, such a packet made the program
  allocate up to about 4 GiB and compose for minutes.
- A lost Vulkan device, or a submission that has not completed after 60 seconds, ends the
  session with one error and a failure status, in a window and headless. Before, every
  later frame was reported as rejected, for ever, over a black window.
- A frame target that cannot be allocated at a new logical size leaves the previous frame,
  as rendering promises; before, it was gone.
- The staging buffer of bitmap uploads is given back once 60 frames have needed less than a
  quarter of it, where it is 64 MiB or larger; one large upload no longer keeps its
  host-visible memory for the rest of the run.
- A present that shows nothing because the swapchain was out of date twice keeps the frame
  to be shown, so that pacing counts it when it is shown.
- Releasing the surface, as Android does with a paused window, lets the surface go also
  when idling the device fails.
- The device check counts every descriptor of the composition set against
  `maxPerStageUpdateAfterBindResources`, where it counted the bitmap slots alone, and names
  that limit for a device that falls short.
- A fade of no time, `Audio.bgm_fade(0)` for one, stops its channel at once, and a fade that
  follows it no longer makes the mixer give the audio device samples that are not a number.
- The callback of the audio device no longer waits for the error stream when a sound that
  plays meets damaged data, and no longer frees the decoded sounds it ends; the audio
  thread reports and frees them.
- MIDI music plays at every pitch: below 25 and above 300 at an output of 48000 Hz it was
  reported as not in a supported format and stayed silent.
- A panic of the audio thread while it opens a sound is reported once and leaves that sound
  silent, where before it ended the thread and every later sound was dropped without a
  word.
- Closing the window of a game whose scripts do not end, a script in `loop { }` for one,
  closes it five seconds later and ends the program with a failure that says the scripts
  did not end, instead of leaving the window open for ever. The same holds after the frame
  limit of a windowed run.
- A key a script injects with `keybd_event` no longer causes the program's own shortcuts: it
  saves and loads no state, does not fast-forward and F11 does not switch to full screen.
  F12, Alt+Enter and F2 act as in the original runtime.
- The time a headless run reports no longer grows with the notices about states, and a
  loaded state no longer shortens it by a frame.
- Polling the guest end of the link over a socket no longer switches the socket to
  non-blocking mode, which a send on another thread could see fail.
- Loading a slot again at once, right after it was loaded, waits for the resumed game to
  leave its new copy and loads it, instead of saying that the slot holds no state.
- `require` records a file once it has loaded, as Ruby's own does: a file that raised while
  it loaded can be required again, where before it was taken as loaded. `load(name, true)`
  evaluates the file in an anonymous module, where before it ignored `wrap`.

## [0.4.1] - 2026-10-25

### Changed

- The Android app is named "RGSS Player" on the home screen and in the app drawer, and has
  a launcher icon, a pixel-art ruby on dark plum: an adaptive icon with a monochrome layer
  for themed icons, and legacy and round icons per density. The artwork is the owner's, made
  for this project. The package name stays `io.github.xuyanwen2012.vkrgss`, so installs and
  Obtainium updates go on as before.

## [0.4.0] - 2026-10-23

The first release for more than Linux x86_64: a package for Linux aarch64 and a signed APK
for Android 14 or later (installable and updatable through Obtainium) come with it, and the
macOS app (Apple silicon, macOS 14 or later) is built from source. Frames and saves are
identical across x86_64, aarch64, an Apple M4 and two phones. Also new: `vkrgss --script`
runs a Ruby file without a game, guests filter their system calls with seccomp, and the math
of Ruby is correctly rounded (CORE-MATH) so that saves agree on every platform.

### Security

- A confined guest process also filters its system calls with seccomp, on Linux and
  Android, after its Landlock rules: starting programs, tracing other processes, sockets of
  every family but `AF_UNIX`, mounts, namespaces, kernel modules and keys, `bpf`,
  `perf_event_open` and `io_uring` get `EPERM`. On Android, whose kernels have no Landlock,
  the filter is the confinement besides the app's private directory. `--sandbox off` and
  `--allow-process-functions` leave it out, as they leave out Landlock.

- Both embedded interpreters are built with `_FORTIFY_SOURCE=3`, `-fstack-protector-strong`,
  `-fstack-clash-protection` and, on x86_64, `-fcf-protection=full`, asked for by their
  build scripts with gcc and clang alike instead of left to the defaults of Ubuntu's gcc.
- Ruby 1.9.2 of RPG Maker VX Ace games carries the fixes of CVE-2014-4975 (`pack('m')`),
  CVE-2018-8778 (`unpack` counts), CVE-2017-0898 (`sprintf` of infinity and NaN with the
  largest width), CVE-2014-3916 (`String` capacity) and CVE-2026-27820
  (`Zlib::GzipReader#ungetc`). Its regular expression engine carries the fixes of
  CVE-2017-9224, CVE-2017-9226, CVE-2017-9227, CVE-2017-9229 and CVE-2019-19246, of the
  reads past the end of a pattern that upstream Oniguruma fixed, and of nested repeats such
  as `(?:(?:(?:a{0,100000}){0,100000}){0,100000})bc`, which ended the process when compiled.
  `docs/vendored-security.md` reviews the security fixes published after that release and
  says what was done about each.
- The fuzz targets and the sanitized run of Ruby 1.9.2 found defects that vkrgss now fixes:
  a dumped Time with a month above 12, which a save file can hold, read past a table; a
  regexp literal with text after an interpolation, as `/#$y #{"s"}#{"t"}/`, ended the
  process; `class ::c` could end the process at the next collection; a backslash before a
  character cut off by the end of a pattern was read past the pattern; groups that refer to
  each other, as `()(\4)()(\2)`, recursed without end when compiled; and `"%a" % 0.0` wrote
  one byte past its buffer.
- The regular expression engines of both interpreters check the least length of a match
  in backward searches (`String#rindex`), as upstream 33e5b47c does for CVE-2024-27282:
  nested repeats whose least length is too large to count formed a position past the
  subject.
- The fuzz targets of the parsers found more defects that vkrgss now fixes, each after a
  syntax error in a script: in Ruby 1.8.7 a number such as `1_.` was read past the end of
  the lexer's buffer, and a script with `__END__` after an open `module` could copy its
  last line from freed memory; in Ruby 1.9.2 `(A::B += p 1)..1`, and `=~` after a word list
  that is no valid UTF-8, ended the process.
- The nightly fuzz run of the parser of Ruby 1.8.7 found that a `def` with a syntax error in
  its arguments, inside a block, as `[1].each { def m(&b,) 1 }`, could make the compiler put
  objects on the collector's free list twice or while they were still in use, so that a
  later allocation ended the process or handed out an object that was still in use.
  vkrgss now fixes it.

### Added

- A release package for Linux on aarch64, `vkrgss-<version>-aarch64-unknown-linux-gnu.tar.gz`,
  beside the one for x86_64: `cargo xtask dist` packages for the target of the machine it
  runs on, `x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`, and fails on any
  other, and the release workflow builds it on `ubuntu-24.04-arm` and attaches both archives
  with their checksums. Like the x86_64 package it is built on Ubuntu 24.04 and needs glibc
  2.39 or newer.
- `vkrgss --script FILE [ARG...]` runs a Ruby file with the interpreter of a runtime and no
  game, window or device: Ruby 1.9.2 for `--runtime rgss3`, the default, and Ruby 1.8.7 for
  `rgss1` and `rgss2`. The arguments after the file are `ARGV`, the script has the standard
  streams of the terminal, and the status is that of `exit`, 0 at the end of the file and 1
  after an uncaught exception, which is reported on the error stream as `ruby` reports it;
  the blocks of `at_exit` take part in it as in `ruby`. Ctrl-C raises `Interrupt` in the
  script, as in `ruby`; uncaught, `ensure` and `at_exit` run, it is reported, and the
  process ends by SIGINT.
  `require` and its kin follow the rules of a game with the script's directory as the root,
  the RGSS classes are not defined, and on Linux the script is confined as a guest process
  is, below its own directory, unless `--sandbox off` or `--allow-process-functions` is
  given. See "Running a Ruby script" in `docs/running.md`.
- `cargo xtask apk --release` builds the Android app in the release profile and signs it
  with the key of the keystore that `VKRGSS_ANDROID_KEYSTORE`,
  `VKRGSS_ANDROID_KEYSTORE_PASSWORD`, `VKRGSS_ANDROID_KEY_ALIAS` and
  `VKRGSS_ANDROID_KEY_PASSWORD` name, into `target/apk/vkrgss-<version>-android-arm64.apk`
  with its SHA-256 checksum; without them it refuses and names them. The release workflow
  attaches that APK and its checksum to the release of a version tag when the repository
  has the signing secrets, and leaves it out with a notice when it has not. Obtainium
  installs the app and its updates from the releases; see `docs/running.md`.
- The library of the Android app has "Import built-in scripts": a built-in scripts file
  chosen with the picker is stored in the app's private storage under the name of its
  runtime, told by the classes it defines or, when they do not tell it, chosen with the
  buttons "XP", "VX" and "VX Ace". A game reads it when the external files directory has
  no such file, so a player needs no adb.
- `cargo xtask android-run --validation` and `cargo xtask xarch android --validation` put
  the Khronos validation layer that `VKRGSS_ANDROID_VALIDATION_LAYER` names into the debug
  APK and run the games under it; the app writes what the layer reports to logcat, and the
  run fails when it reported an error. The comparison games run without a validation error
  on the Pixel 7a and the Galaxy S24+.
- `cargo xtask xarch run|android|compare` runs the comparison games of a local list in
  vkrgss alone, on Linux, on macOS or on an Android phone over adb, and compares the frames
  and the saves of two runs; see "Comparing the platforms" in `docs/development.md`.
- An Android app, `vkrgss-android`: an APK with `NativeActivity` and no Java code, built by
  `cargo xtask apk` without Gradle, that runs a game of RPG Maker XP or VX on Android 14 or
  later and presents through the Vulkan surface of its window,
  with sound through AAudio. The game is the directory `game` of the app's external files
  directory, and its `vkrgss.toml` can give a seed, an input script, a frame limit and
  frames to dump; `cargo xtask android-run <SERIAL> <GAME_DIR>` runs a game on a phone
  and pulls the log and the frames. On the Pixel 7a and the Galaxy S24+ the frames are
  identical byte for byte to those of a headless run on the desktop. The window may go and
  come back, as when the activity is paused and resumed: the surface is released and made
  anew and the game waits in between.
- On Android the guest runs in a process of its own, as on the desktop: the APK carries
  both guest executables as `lib/arm64-v8a/libvkrgss_guest_rgss12.so` and
  `libvkrgss_guest_rgss3.so`, the app starts them from its native library directory, and
  the guest confines itself with the seccomp filter. Games of RPG Maker VX Ace run (Crysalis
  gives the frames of the desktop on both phones), F3 and F4 save and load states, and when
  the app ends or is ended the guest and its parked copies end too. The app no longer
  starts an interpreter in its own process.
- On Android a player imports games and plays them by touch or with a gamepad. The app
  opens on a library that it draws itself: the imported games by title, the last one played
  first, and "Import", "Import RTP" and "Delete". "Import" opens the system's file picker
  for a zip, which is unpacked into a directory of its own in the app's private storage,
  one level down when its top level is one directory with `Game.ini`, beside which the
  `__MACOSX` directory of a zip made by macOS is left out; names are UTF-8 or,
  failing that, GBK, Shift-JIS or Big5 as for `Game.ini`, and a zip with a path that would
  leave the directory is refused before anything is written. A run-time package is imported
  the same way and named `Standard`, `RPGVX` or `RPGVXAce` by its folders. A game runs in an
  activity and a process of its own, with translucent buttons beside the picture: a
  direction pad, C, B, A, X, Y, Z, L, R, F3, F4 and a menu button that quits the game, with
  several fingers at once, clear of the navigation bar as the library is. The buttons are
  never in a dumped frame: holding the on-screen
  down button gives the frame of the desktop run with the same down key on both phones.
  The keys of a gamepad hold the buttons a gamepad holds on the desktop and, with its
  directional pad, hide the on-screen buttons until the screen is touched again. The
  windowed runner of `vkrgss-host` takes an overlay, which gets the window's touches and
  keys and whose picture is drawn over the frame; without one the desktop runs as before. The APK now has one small Java class,
  compiled by `cargo xtask apk` with the JDK and `d8`, still without Gradle.

- aarch64 Linux is supported (milestone P1): on the owner's Jetson Orin Nano the compared
  frames and saves of the XP, VX and VX Ace games equal those of x86_64 byte for byte, and the
  CI job `gate-aarch64` must pass.
- The workspace builds on macOS with Apple silicon (`aarch64-apple-darwin`) and its tests
  pass there on MoltenVK, those kept to Linux apart; macOS is not supported yet (milestone
  P2). Vulkan enumerates portability drivers there and creates a device with
  `VK_KHR_portability_subset` where it lists it; both interpreters have configuration
  headers measured on the Mac and name the platform `aarch64-darwin`, and `Math` of Ruby
  1.8.7 raises `Errno::ERANGE` for a pole or an overflow there as on Linux; a guest process is
  not confined there and ends with its parent through a kqueue; a headless run composites
  on the Apple GPU by default. `docs/building.md` says how to build and test on the Mac.
- On macOS, `cargo xtask app` assembles `vkrgss.app` and a zip of it: the release
  executables with a Vulkan loader and Homebrew's MoltenVK, so that the app runs without
  Homebrew and without `DYLD_*` variables, signed ad hoc. The loader is built for macOS 14,
  the minimum the app declares, from the source of Khronos at the tag
  `vulkan-sdk-1.4.363.0`, cloned at pinned commits, by `cargo xtask macos-loader`, since
  Homebrew's needs the macOS that Homebrew built it on; and the command fails when a file
  of the bundle needs a newer macOS than 14, naming it and the version it needs. A program
  in an app bundle loads the bundle's loader and takes the bundle's MoltenVK unless
  `VK_DRIVER_FILES` or `VK_ICD_FILENAMES` is set; elsewhere it falls back to Homebrew's
  loader. The app started without a game directory asks for one with the system's folder
  chooser, offering the one chosen last, and a cancel ends it with status 0.

- The workflow `nightly.yml` runs the dependency audit, the collector stress, the sanitized
  suites of Ruby 1.8.7 and five minutes of each fuzz target once a day and by hand.
- Ruby 1.9.2 has a sanitized run of its suites
  (`cargo test -p vkrgss-ruby192-sys --test sanitized -- --ignored`) and the fuzz targets
  `marshal192`, `parse192` and `regex192` of `cargo xtask fuzz`; `nightly.yml` runs both.
- `cargo xtask gate --job <name>` runs one part of the merge gate: `lint`, `ruby`,
  `ruby-stress`, `vulkan`, `vulkan-unvalidated` or `rest`. Together the parts run exactly
  what `cargo xtask gate` runs, which is unchanged.
- When a job of `nightly.yml` fails, the workflow opens the issue "Nightly checks failed",
  or comments on it while it is open.
- A failed fuzz job of `nightly.yml` uploads the inputs its target put aside, for 30 days.
- Both interpreters and the guest executables build for Android (`aarch64-linux-android`) at
  API level 34 or later, the minimum the owner decided on 2026-10-17; a lower level stops the
  build with a message naming 34. `cargo xtask android-test <crate>` runs the tests of an
  interpreter crate on a phone over adb; they pass on the Pixel 7a and the Galaxy S24+. Not
  supported before the milestone P3 is accepted. There Ruby 1.8.7 reads the end of a file
  and of a pipe through `__freadahead`, and `String#crypt` raises `NotImplementedError`.

### Changed

- The Android app keeps the screen on while a game runs.
- The Android app pauses its sound while it is in the background, and the music goes on
  where it stopped when the app comes back.
- The version code of the Android app is `MAJOR * 1000000 + MINOR * 1000 + PATCH`, above
  the codes of the former formula.
- A swapchain whose present timing offers no time domain that can be read says so in the
  log. On the Pixel 7a the driver offers only a clock of a present stage and does not list
  it among the domains it calibrates, so frames are paced by the timer there.
- `nightly.yml` installs `cargo-deny` 0.20.2, which reads the current advisory database;
  0.18.2 could no longer parse it.
- `cargo xtask fuzz` sets aside an input that exhausts the machine stack by nesting, as it
  does an input that runs into the time limit: a stack overflow that AddressSanitizer
  reports in a function that recurses on the nesting of the target's input is counted, and
  its input kept as `stack-<hash>`; any other stack overflow is still a finding.
- Ruby 1.8.7 is built on aarch64 with configuration headers of its own instead of those of
  x86_64, and names the platform `aarch64-linux` there. Ruby 1.9.2, and with it the games
  of RPG Maker VX Ace, is built on aarch64 too. The headers are those that the releases'
  `configure` wrote on aarch64; aarch64 is not supported before the milestone P1 is
  accepted.
- The tests of `vkrgss-vk` run the validation layer with its synchronization validation on,
  through `VK_EXT_layer_settings` where the layer offers it, so a missing or wrong barrier
  fails a test; a test records a hazard on purpose to show that it does. A recorded
  validation message starts with its id. The tests report no hazard.
- The Vulkan backend submits with `vkQueueSubmit2` and waits for its submissions on a
  timeline semaphore instead of a fence that is reset after each wait. Bitmap uploads record
  the barriers of all their images in one dependency before the copies and one after, and an
  image that an upload replaces whole starts from `UNDEFINED`. No composed pixel changes.
- The guest process of a game of RPG Maker XP or VX is the new executable
  `vkrgss-guest-rgss12`, which `vkrgss` starts from beside itself as it starts
  `vkrgss-guest-rgss3` for VX Ace; `vkrgss` no longer starts itself as a guest. The new
  executable links Ruby 1.8.7 and nothing of the host, so the process that a save state
  copies holds no window framework. A run with the guest in a process, the default in a
  window, ends with a message that names the file and the directory when it is missing;
  `--guest thread` needs it not. The release archive holds the three executables, each with
  libcrypt linked statically, and `cargo build --release -p vkrgss -p vkrgss-guest-rgss12 -p
  vkrgss-guest-rgss3` builds them.
- The workflow `ci.yml` runs each part of the gate as a job of its own, in parallel, and
  caches the objects of Rust and C with sccache, so that the interpreters are compiled
  again only when their sources change. The job `gate-aarch64` still runs the whole gate.
- `Math` and the power of floats (`**`) of both interpreters are correctly rounded: they
  come from CORE-MATH, vendored in `third_party/core-math`, instead of the C library, so a
  float that a script computes, and a save that holds it, is the same on every machine,
  version of glibc and operating system. A result differs from the one before only in the
  last bit, where the C library was not correctly rounded; special arguments and errors are
  as before. Both interpreters are compiled with `-ffp-contract=off`, so that no compiler
  fuses a multiplication and an addition on one architecture and not on another.
- The workflows name actions by commit hash, install the OpenSpec CLI at version 1.14.2, and
  build with `CC=gcc-13`, the compiler of the release, named explicitly. A push to `main`
  no longer cancels the run of the push before it.
- The test harness of the binding has no default runtime: `testing::start_as` returns the
  handle through which alone a test reaches the interpreter, so every test declares its
  runtime and the order of the tests no longer decides it. Each test process generates its
  files in a directory of its own.
- The toolchain and dependencies are bumped: Rust 1.99.1 (from 1.99.0); the compatible
  updates of the lock file, among them cc 1.9.0, serde_json 1.0.154, proptest 1.12.0, sha2
  0.11.1, libc 0.2.191, libz-sys 1.1.30 and rustysynth 1.3.8; skrifa 0.48 (from 0.44), the
  parser of the hinted glyph metrics, whose text and frames are unchanged; swash 0.2.10,
  the newest, still uses skrifa 0.44 for its outlines, so both versions are in the build.
  The release workflow installs the Android build tools 37.0.0 (from 36.0.0). The
  workflows use `actions/checkout` v7.0.1 (from v5), `actions/upload-artifact` v7.0.2
  (from v4) and `Swatinem/rust-cache` v2.9.3 (from v2.9.2).

### Fixed

- The guest process on Android turns off the tags that bionic puts into the top byte of heap
  pointers, so that the object ids of Ruby are positive there as on the other platforms: a
  script of Visions & Voices that compares the `id` of an enemy with 8 raised an error in
  battle on the phones.
- The `vkrgss.toml` of a game on Android takes `font_own_metrics`, as the command line's
  `--font-own-metrics`, which it refused before.
- `Font.exist?("Arial")` is true on Android: the substitution lists of the sans, serif and
  monospace families of Windows end with `Roboto`, `Noto Serif` and `Droid Sans Mono`,
  which Android ships, after the families of Linux.
- `cargo xtask oracle` gives each file of its copy of a game the times of its source on
  every platform, and the files it writes there a fixed time; before, the copy kept them on
  macOS and renewed them on Linux, so a game that loads its newest save loaded another one.

- `Math` of Ruby 1.8.7 raises the same errors on every platform and C library, those of
  glibc 2.43: the functions of CORE-MATH set `errno` themselves, so that, for one,
  `Math.atanh` of a subnormal float raises `Errno::ERANGE` on Android and with glibc 2.42 or
  older as well. Where CORE-MATH overflows its correctly rounded infinity is returned, not
  the value of the C library, so `Math.hypot` at the edge of overflow is the same
  everywhere.
- Timestamp queries of the frame time statistics are read with `VK_QUERY_RESULT_WAIT_BIT`,
  as MoltenVK needs even after the submission has been waited for.
- Ruby 1.9.2 of RPG Maker VX Ace games keeps values that only a pointer into them holds
  while it allocates, which the stressed suite on aarch64 showed it did not: the sum of a
  Bignum of two digits and a small integer could read the digits of a collected object, so
  that `(2**63 - 1) + 1` gave 1, every `Time` after 1970 was "out of system range" for
  `File.utime` and local times at changes of daylight saving time came out wrong; and
  `Marshal.dump` of a `Time` with a fraction raised "can't dump anonymous ID 0". An audit of
  `bignum.c`, `marshal.c`, `time.c`, `string.c`, `pack.c` and `sprintf.c` added the same
  guard to Bignum division, multiplication and bitwise operations, `String#sub!`,
  `#each_codepoint`, `#tr`, `#delete`, `#squeeze`, `#count`, signed Bignum conversions of
  `format` and the BER-compressed integers of `Array#pack('w')`.
- Present timing reads the monotonic clock from the system, and any other clock of the
  swapchain only when the device can calibrate it; a swapchain without such a clock is paced
  as without present timing. A time of 0 makes the presenter choose the clock again.
- The validation messenger no longer asks for performance messages, which it never received
  at error severity only.
- `docs/decisions.md` says how fonts are found (`fontdb` and its directory scan) and that
  Linux is the only platform supported now.
- A file written into a directory that was looked into within the same tick of the file
  system's clock is found: on kernels before 6.13, whose directory times advance in steps of
  a few milliseconds, a script that wrote a file and read it back at once could be told it
  did not exist. A directory changed in the last two seconds is listed again at each lookup.

## [0.3.1] - 2026-10-14

### Security

- Ruby 1.9.2 of RPG Maker VX Ace games carries the fix of CVE-2013-4164: a very long digit
  string, such as a Float dumped in a save file, overflowed the heap when it was converted.
  The tree of Ruby 1.8.7 has had the fix since 0.1.0.

### Added

- RPG Maker VX Ace (RGSS3): the endings and loading of the original runtime. `$0` is
  `false` and a script's backtrace ends with ``ruby:in `eval'``; a game without a title is
  `Untitled`; an archive that cannot be loaded shows `Failed to load script.`; `at_exit`
  never runs its block; `exit!` and `Process.exit!` end the game at once. `load_data` asks
  the archive first, also by the name without its extension, then a loose file from the
  current directory, which it reads as a `File`, labels frozen strings too, raises
  `Errno::EACCES` for a directory and checks the name as 3.0.1 does, as `save_data` does.
  vkrgss's own rules: `require` and `load` compile a file as UTF-8, `require_relative` and
  `autoload` follow the rule of `require`, a long report is shown whole, and every uncaught
  error ends with status 1.

### Changed

- The project is renamed vkrgss; versions 0.1.0 to 0.3.0 were released as vkxp. The
  executables are `vkrgss` and `vkrgss-guest-rgss3`, with no executable or link named
  `vkxp`; the package is `vkrgss-<version>-x86_64-unknown-linux-gnu.tar.gz`; the crates are
  `vkrgss` and `vkrgss-*`; the repository is `https://github.com/xuyanwen2012/vkrgss-rs`.
  The user file is `$XDG_CONFIG_HOME/vkrgss/config.toml`, the game's file `vkrgss.toml`, the
  default built-in scripts files are under `$XDG_DATA_HOME/vkrgss/`, and the environment
  variables are named `VKRGSS_*`. Diagnostics start with `vkrgss: `, `--version` prints
  `vkrgss <version>`, a new recording starts with `vkrgss-input 2`, and in a game of XP or
  VX `$0` is `"vkrgss"`. The modules that a filter of `VKRGSS_LOG` names follow the crates:
  `vkxp_host=trace` is now `vkrgss_host=trace`.
- For this version only, a file at its place of 0.3.0 (`vkxp/config.toml`, `vkxp.toml`,
  `vkxp/rpg_builtin*.rb`) is read when the file is not at its new place, and `VKXP_LOG`,
  `VKXP_GUEST`, `VKXP_SANDBOX` and `VKXP_PRESENT_TIMING` are read when the new variable is
  not set, each with a warning that names both; the following release reads neither.
  Recordings whose first line is `vkxp-input 1` or `vkxp-input 2` replay as before, without a
  warning and without an end. docs/running.md, section "Coming from vkxp 0.3.0", says what to
  move.

## [0.3.0] - 2026-10-14

### Added

- Support for RPG Maker VX Ace (RGSS3): the scripts of a game of VX Ace run over Ruby 1.9.2
  in the guest executable `vkxp-guest-rgss3`, which `vkxp` starts from beside itself, always
  as a guest process. The start of a game is that of the original runtime: the built-in
  scripts file with `rgss_main` and `rgss_stop`, `$RGSS_SCRIPTS`, scripts evaluated as
  `{0000}` and compiled as UTF-8, `RGSSReset` with `Graphics.__reset__` and
  `Audio.__reset__`, the endings, the error report of RGSS3, `msgbox`, `msgbox_p`,
  `load_data`, `save_data` and `RGSS_VERSION`. Two games of VX Ace equal the original
  runtime on every compared frame of their title, menus, maps and a battle but for three
  antialiased pixels of one glyph, and a save written at the same frame is byte for byte
  that of the original.
- RPG Maker VX Ace (RGSS3): the class `Tilemap` with `flags` in the place of `passages`,
  drawn by the rules of RGSS3. A write to a slot of `bitmaps` of a disposed tilemap is kept
  where the original runtime ends.
- RPG Maker VX Ace (RGSS3): `Font` and the text and creation of `Bitmap` of RGSS3: the
  defaults of RGSS3, `outline` and `out_color`, the objects a font is given kept as given,
  `Font.exist?` exact, `font=` that copies every attribute, text drawn by the rules of RGSS3,
  no limit of 4194304 pixels on `Bitmap.new`, and the argument errors of the original. The
  guest reads the version of the DLL the game ships, by which `RGSS_VERSION` is `"3.0.0"` or
  `"3.0.1"` and the glyph rule is that of 3.0.0.1 or 3.0.1.1, and a game takes fonts from the
  `Fonts` directories of its run-time packages.
- RPG Maker VX Ace (RGSS3): the module `Audio` of RGSS3. `bgm_play` and `bgs_play` take
  `pos`, `bgm_pos`, `bgs_pos` and `setup_midi` exist, and volume and pitch follow the limits
  of RGSS3. The same music played again goes on and only changes its volume. The position
  follows the rule measured on the original, computed by the game's side from the frames it
  has shown and the header of the file, so it is the same in every run with the same input;
  a music effect holds it. A sound is looked for as `ogg`, `mid`, `mp3`, `wav`, `wma`.
- RPG Maker VX Ace (RGSS3): `Win32API` of RGSS3. The constructor takes four arguments and
  finds a library that is a file of the game, the runtime library of `Game.ini` or a system
  library of Windows of a fixed list, and raises `LoadLibrary` for any other; the import
  declares the parameters, whose count, conversions and errors are those of the original;
  the export decides the value; a filled buffer keeps its encoding label; the profile
  functions read nothing under a bare file name. No library is loaded: functions are
  emulated as for XP and VX or give 0. `DL` exists with its constants and classes and
  refuses every way into a library or into memory with `DL::DLError`.
- Save states and the sandbox for a guest of VX Ace; a state is not saved while a script
  thread is alive.
- The release archive holds `vkxp-guest-rgss3` beside `vkxp` and the licence texts of
  Ruby 1.9.2.
- `cargo xtask stress` has the step `guest-1.9.2`.
- Audio: a sound can start part of the way into its file, the music returns to its volume
  over one second after a music effect of VX Ace, the volume of a playing sound can change
  without a restart, and the mixer plays every pitch from 1 up.

### Changed

- The protocol is at version 15: the play command carries where its sound starts and the
  time over which the music returns after a music effect, and a volume command exists. An
  input recording or a stream of version 14 is refused.
- A game of VX Ace no longer ends with the message that VX Ace is planned. `--guest thread`
  with such a game ends the run with a message that names `--guest process`.

### Fixed

- RPG Maker VX Ace (RGSS3): text is measured and placed from glyphs hinted as Wine's
  FreeType hints them, so that its widths are those of the original runtime.

## [0.2.0] - 2026-10-13

### Added

- Support for RPG Maker VX (RGSS2) games beside those of RPG Maker XP. The runtime of a game
  is taken from its `Game.ini`, or from `--runtime`; a game of VX runs at 544 by 416 and 60
  frames per second, with the classes and functions of RGSS2, its tilemap, window, sprite,
  bitmap operations, keys and input repeat, its run-time package (`--rtp RPGVX=DIR`) and
  its encrypted archive (`Game.rgss2a`). It needs the built-in scripts of RGSS2 in a file
  of their own.
- `cargo xtask oracle` compares games of RPG Maker VX with their original runtime, with the
  options `--original-only` and `--no-threads`.
- A sandbox for the guest process: it confines itself with Landlock before the first script
  runs, writes only below the game directory, executes nothing and opens no TCP connection.
  `--sandbox off` turns it off.
- Audio: MPEG audio layer II, WMA where `ffmpeg` is installed, and MIDI music that loops at
  its controller 111.
- A loaded save state recalls the music and the background sound with their positions.
- Keys that a script injects through `Win32API` reach the game, and a script can hide the
  mouse pointer.
- Fuzz targets for the interpreter (`cargo xtask fuzz`), a stress run of the garbage
  collector (`cargo xtask stress`), and a CI job that builds and tests on aarch64.

### Changed

- The protocol between guest and host is at version 12.
- A picture or other file that a script writes during the run is found by later lookups.

### Fixed

- Transitions with a coloured mask, the additive and the subtractive blend on translucent
  destinations, and bitmap transfers above opacity 255, mirrored or from a disposed source
  follow the original runtime.
- A 32-bit BMP whose alpha bytes are all zero is decoded as the original decodes it.
- Faults that fuzzing found in the parser, in regular expression sources and in Oniguruma.

## [0.1.0] - 2026-10-11

The first public release.

### Added

- A runtime for RPG Maker XP (RGSS1) games on Linux x86_64: the RGSS classes on an embedded
  Ruby 1.8.7-p374 with Oniguruma 5.9.6, built from vendored source.
- A Vulkan compositor and a CPU reference compositor that produce byte-identical frames.
- A window with integer or filtered scaling, borderless fullscreen and frame pacing.
- Audio: Ogg Vorbis, WAV, MP3 and, with a SoundFont, MIDI.
- Keyboard and gamepad input with key maps that can be changed.
- Encrypted archives (`Game.rgssad`) and run-time packages.
- Configuration files for the user and for a game.
- Fast-forward, input recording and replay, and save states.
- A headless mode that writes chosen frames as PNG files.
- `cargo xtask extract-rpg`, which copies the built-in scripts from an RGSS DLL of the user.
- `cargo xtask oracle`, which compares frames with the original runtime under Wine.
