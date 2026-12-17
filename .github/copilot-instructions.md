# Repository instructions

Feibai is a lightweight Linux Chinese pinyin input method, implemented as a Rust
2024 workspace with one executable and two desktop frontends. Keep the single
binary design and the existing async-io runtime rather than introducing Tokio.

## Build, test, and lint

Run commands from the repository root. Building requires a Rust toolchain
supporting edition 2024 and Linux native dependencies; on Debian/Ubuntu:

```sh
sudo apt install libwayland-dev libxkbcommon-dev pkg-config
cargo build --release
```

The executable is `target/release/feibai`.

```sh
# All Rust tests, including the IBus object-lifecycle test
dbus-run-session -- cargo test --workspace

# Pinyin engine unit tests and dictionary-backed input-flow tests
cargo test -p feibai-pinyin

# One integration test
cargo test -p feibai-pinyin --test input_flow flow_type_nihao_and_commit -- --exact

# One engine unit test
cargo test -p feibai-pinyin --lib engine::tests::spelling_aliases_share_candidates_and_learning_keys -- --exact

# One IBus test, on an isolated session bus
dbus-run-session -- cargo test -p feibai ibus::tests::destroy_unregisters_engine_object -- --exact

# Dictionary-sync tests (Python standard library only)
python3 -m unittest discover -s tools -p 'test_*.py'

# One dictionary-sync test
python3 -m unittest discover -s tools -p 'test_*.py' -k test_write_requires_approval

# Standard Rust formatting and lint checks
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
```

Rust unit tests live alongside implementation code; `crates/feibai-pinyin/tests/input_flow.rs`
simulates key events against repository dictionaries using `CARGO_MANIFEST_DIR`
paths. Python tests copy the sync script and dictionary fixtures into temporary
directories. The IBus test may skip without a session bus, so use
`dbus-run-session` to exercise it.

## Architecture

- `feibai-core` defines the frontend-independent contract: `Engine: Send`,
  `KeyEvent`, `Candidate`, and ordered `Vec<EngineAction>` results. It also exports
  the shared logging macros.
- `feibai-pinyin` owns composition, progressive word selection, nine-candidate
  paging, Chinese/English switching, dictionary lookup, and user learning.
  `engine.rs` segments pinyin using the embedded `data/pinyin_syllables.txt`,
  looks up exact/prefix matches in a `BTreeMap`, and generates whole-sentence
  candidates with Viterbi DP. `userdb.rs` supplies ranking and bigram persistence.
- `feibai-japanese` implements romaji-to-kana and a simplified in-process
  kana-to-kanji converter using generated Mozc dictionary data. The binary's
  `multilingual` engine switches between Chinese and Japanese with Ctrl+Shift+J;
  standalone Shift switches the active language to/from English.
- `feibai` loads dictionaries and selects the frontend in `main.rs`: `--ibus`
  forces IBus; GNOME or an unavailable Wayland input-method-v2 protocol also
  selects IBus. The Wayland path uses calloop, an input-method keyboard grab,
  xkbcommon, and a virtual keyboard for forwarding. `ibus.rs` exposes the IBus
  Factory, Engine, and Service interfaces through zbus with async-io; engine
  objects share an `Arc<async_lock::Mutex<PinyinEngine>>`.
- `feibai-ui` shapes text with cosmic-text and rasterizes with tiny-skia.
  `popup.rs` transports the rendered pixel buffer through Wayland shared memory.
  IBus uses the system candidate window, not this renderer or its themes.

## Engine and frontend conventions

- Implement input behavior in the shared engine; frontends translate keys and
  apply actions. A result can contain both a commit and `Forward`: apply the
  commit before forwarding the key. In IBus, any `Forward` means the event is
  unconsumed even when other actions were emitted.
- Shift press/release events must reach the client to preserve modifier state;
  only a standalone Shift toggles input mode. Wayland tracks forwarded presses
  so their releases are forwarded too. Engine reset clears composition and
  context, but preserves the selected Chinese/English mode.
- Candidate pages contain nine entries and number selection is page-relative.
  Keep engine paging, IBus lookup-table size, and renderer limits consistent.
- Canonicalize `lue`/`nue` to `lve`/`nve` at syllable boundaries for lookup and
  learning, while leaving displayed input unchanged. Do not blindly replace
  substrings across boundaries such as `nu er`. Implicit standalone `m`/`n`
  inside continuous input must not participate in automatic sentence composition;
  explicit apostrophe-separated syllables remain usable.
- Ranking keeps static `base_weight` separate from selection counts. Weekly
  decay affects scores, not stored counts; bigram boosts are bounded, not scaled
  by dictionary weights. For cross-key prefix sorting, compute each entry's
  score using its own key's top weight, then use `cmp_tiebreak`. `cmp_ranked` is
  descending and assumes a common key top; `best_composable` reverses its
  arguments for `max_by` and excludes unconfirmed one-selection user words.
  Viterbi prefers fewer words, then higher summed log base weights.

## Dictionaries and learning persistence

- Chinese dictionaries use Rime-style YAML headers (`---` through `...`) followed
  by tab-separated `word`, `pinyin`, and `weight`; pinyin can be concatenated or
  space-separated. English dictionaries use `word` and `weight`. Preserve MIT
  provenance documented in `data/dicts/SOURCES.md`.
- The Japanese TSV dictionary is generated from Mozc using
  `tools/build_japanese_dict.py`, has its own mixed license in
  `data/dicts/MOZC-LICENSE.txt`, and is loaded lazily when Japanese is selected.
  Keep it sorted by reading and word for binary search, including after installer
  merges. Keep it and its license in installation/release assets.
- Runtime loading scans the XDG config directory's `feibai/*.dict.yaml`, loading
  the base dictionary first and other files in filename order; names containing
  `.en.` select the English loader. If no Chinese dictionaries are found, fallback
  locations are searched for the base dictionary only, starting with
  `data/dicts`. Running from the checkout does not automatically load its extra,
  tech, or English dictionaries.
- Learning files are `user.dict.txt` (`pinyin<TAB>word<TAB>c=count t=week`) and
  `user.bigram.txt` (`previous<TAB>current<TAB>c=count`). Legacy migration backs up
  to `user.dict.txt.legacy-bak`. Preserve sorted output and temporary-file/rename
  writes. If loading either existing learning file fails, persistence is disabled
  for that engine instance to prevent overwriting unreadable data.
- Learning rejects ASCII words and multi-character words with insufficient or
  invalid syllables. Context follows the most recent learnable Chinese selection
  and is cleared on reset or Escape during composition.
- `tools/sync_user_dict.sh` is a Bash wrapper around embedded Python. Its default
  is preview-only; writes require `--write --approved FILE`, where the reviewed
  file has exactly `word<TAB>pinyin` columns, not the four-column preview output.
  Approval cannot bypass eligibility filters or pinyin matching. It appends only
  new words absent from base/tech/extra dictionaries, preserves existing order,
  and leaves local learning files untouched. `FEIBAI_USER_DICT` and
  `FEIBAI_SYNC_EXCLUDE` override its local input paths. Keep its syllable
  segmentation and alias normalization aligned with the Rust engine.

## Runtime configuration and installation

`config.toml` in the XDG config directory's `feibai` subdirectory selects the
Wayland theme. Theme changes span `Theme` in the UI crate and name parsing/display
in `main.rs`. Use `log_info!`, `log_error!`, and `log_debug!` from `feibai-core`;
stderr is redirected to the XDG state directory's `feibai/feibai.log`.
`--debug`, `FEIBAI_DEBUG=1`, or `~/.config/feibai/.debug` enables debug logs;
debug builds enable them automatically.

`install.sh --from-source` builds and installs the binary, dictionaries, icons,
and IBus component, and can restart IBus/change GNOME input sources. Its default
dictionary update merges missing word/pinyin pairs; `--force-dicts` overwrites
installed dictionaries. IBus bus name, engine name, and launch command must stay
consistent between `ibus.rs`, `data/feibai.xml`, and the installer.
